use app::{
    plans::{create_plan, resolve_plan_id},
    testing::with_openai_fixture,
};
use laravel::{db, http::client, testing::prelude::*};
use serde_json::Value;

const CURRENT: &str = "/api/plans/current";
const RETRY: &str = "/api/plans/current/path/retry";
const RESPONSES: &str = "api.openai.com/v1/responses";

fn output(exercises: Vec<Value>) -> client::FakeResponse {
    let text = json!({"exercises": exercises}).to_string();
    client::response().json(json!({
        "status": "completed",
        "output": [{"type": "message", "content": [{"type": "output_text", "text": text}]}]
    }))
}

fn exercise(key: &str, gap: &str, action: &str, minutes: i32, prerequisites: &[&str]) -> Value {
    json!({
        "key": key, "gapId": gap, "action": action, "estimatedMinutes": minutes,
        "finishCondition": format!("{action} passes its focused test."),
        "prerequisiteKeys": prerequisites
    })
}

async fn seed(app: &Application, goal: &str) -> laravel::Result<String> {
    let token = create_plan(goal).await?;
    let auth = format!("Bearer {token}");
    app.put("/api/plans/current/profile")
        .header("Authorization", &auth)
        .json(json!({
            "expectedVersion": null, "goal": goal, "experience": null, "noPriorSkills": true, "skills": []
        }))
        .await
        .assert_ok();
    let plan_id = resolve_plan_id(&token).await?.expect("seeded plan");
    let result = json!({"goal": goal, "requirements": [
        {"id": "catalog:75", "skill": "Python", "catalogId":75, "targetLevel":"beginner",
            "status":"missing", "evidence":[], "experienceQuote":null, "rationale":"The API uses Python.",
            "remainingOutcome":"Write a function that returns a book response."},
        {"id": "catalog:430", "skill": "FastAPI", "catalogId":430, "targetLevel":"beginner",
            "status":"missing", "evidence":[], "experienceQuote":null, "rationale":"The goal calls for FastAPI.",
            "remainingOutcome":"Expose a book route and validate its parameters."}
    ]})
    .to_string();
    db::query!(
        "INSERT INTO plan_gap_analyses (plan_id, profile_version, result)
         VALUES ({plan_id}, 1, CAST({result} AS text)::jsonb)"
    )
    .insert()
    .await?;
    Ok(auth)
}

#[laravel::test(app = with_openai_fixture)]
async fn retry_rejects_incomplete_invalid_and_cyclic_proposals_then_saves_the_ordered_path(
    app: Application,
) -> laravel::Result<()> {
    let a = exercise("A", "catalog:75", "Write a Python book response", 20, &[]);
    let b = exercise("B", "catalog:430", "Expose the book response as a route", 30, &["A"]);
    let c = exercise("C", "catalog:430", "Validate a book route parameter", 15, &["B"]);
    let cycle = exercise("A", "catalog:75", "Write a Python book response", 20, &["B"]);
    let unknown = exercise("B", "catalog:430", "Expose a route", 30, &["missing"]);
    let zero = exercise("A", "catalog:75", "Write a response", 0, &[]);
    let independent = exercise("D", "catalog:75", "Write a separate Python test fixture", 10, &[]);
    let replies = client::sequence()
        .push(output(vec![b.clone(), cycle]))
        .push(output(vec![unknown, a.clone()]))
        .push(output(vec![b.clone(), zero]))
        .push(output(vec![a.clone()]))
        .push(output(vec![c, b, a, independent]));
    let http = client::fake().with(RESPONSES, replies).prevent_stray_requests();
    let auth = seed(&app, "Build a FastAPI book API").await?;
    let other = seed(&app, "Build a different API").await?;
    let original = app.get(CURRENT).header("Authorization", &auth).await.assert_ok().json();
    assert!(original.get("path").is_none());
    http.assert_nothing_sent();
    app.post(RETRY).await.assert_status(404);
    for _ in 0..4 {
        let failed = app.post(RETRY).header("Authorization", &auth).await.assert_ok().json();
        assert_eq!(failed["path"]["status"], "failed");
        assert_eq!(failed["path"]["tasks"], json!([]));
        assert_eq!(failed["profile"], original["profile"]);
        assert_eq!(failed["analysis"], original["analysis"]);
    }
    let generated = app
        .post(RETRY)
        .header("Authorization", &auth)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .json();
    let path = &generated["path"];
    assert_eq!(path["status"], "ready");
    let tasks = path["tasks"].as_array().expect("ordered tasks");
    assert_eq!(tasks.len(), 4);
    assert_eq!(tasks[0]["action"], "Write a Python book response");
    assert_eq!(tasks[1]["action"], "Expose the book response as a route");
    assert_eq!(tasks[2]["action"], "Validate a book route parameter");
    assert_eq!(tasks[3]["action"], "Write a separate Python test fixture");
    assert_eq!(path["nextTaskId"], tasks[0]["id"]);
    assert_eq!(tasks[1]["prerequisiteIds"], json!([tasks[0]["id"]]));
    assert_eq!(tasks[2]["prerequisiteIds"], json!([tasks[1]["id"]]));
    assert_eq!(tasks[3]["prerequisiteIds"], json!([]));
    assert_eq!(tasks[2]["estimatedMinutes"], 15);
    assert_eq!(tasks[2]["gapSkill"], "FastAPI");
    assert!(tasks[2]["finishCondition"].as_str().unwrap().contains("focused test"));
    app.get(CURRENT)
        .header("Authorization", &auth)
        .await
        .assert_ok()
        .assert_exact_json(&generated);
    app.post(RETRY)
        .header("Authorization", &auth)
        .await
        .assert_status(409)
        .assert_exact_json(&generated);
    let untouched = app
        .get(CURRENT)
        .header("Authorization", &other)
        .await
        .assert_ok()
        .json();
    assert!(untouched.get("path").is_none());
    http.assert_sent_count(5);
    let sent = http.sent();
    let input: Value = serde_json::from_str(sent[0].data()["input"][0]["content"].as_str().unwrap()).unwrap();
    assert_eq!(input["goal"], "Build a FastAPI book API");
    assert_eq!(input["gaps"][1]["id"], "catalog:430");
    Ok(())
}

#[laravel::test(app = with_openai_fixture)]
async fn a_live_generation_claim_blocks_retry_until_it_expires(app: Application) -> laravel::Result<()> {
    let auth = seed(&app, "Build an API with two basic skills").await?;
    let token = auth.strip_prefix("Bearer ").expect("plan authorization");
    let plan_id = resolve_plan_id(token).await?.expect("seeded plan");
    db::query!(
        "INSERT INTO plan_learning_paths
            (plan_id, analysis_revision, profile_version, goal, status, attempt, claimed_until)
         VALUES ({plan_id}, 1, 1, 'Build an API with two basic skills', 'working', 1,
                 clock_timestamp() + INTERVAL '5 minutes')"
    )
    .insert()
    .await?;
    let http = client::fake()
        .with(
            RESPONSES,
            output(vec![
                exercise("python", "catalog:75", "Write a Python function", 10, &[]),
                exercise("route", "catalog:430", "Build a FastAPI route", 20, &["python"]),
            ]),
        )
        .prevent_stray_requests();
    let working = app
        .post(RETRY)
        .header("Authorization", &auth)
        .await
        .assert_status(409)
        .json();
    assert_eq!(working["path"]["status"], "working");
    http.assert_nothing_sent();
    db::query!(
        "UPDATE plan_learning_paths SET claimed_until = clock_timestamp() - INTERVAL '1 minute' WHERE plan_id = {plan_id}"
    )
    .update()
    .await?;
    let expired = app.get(CURRENT).header("Authorization", &auth).await.assert_ok().json();
    assert_eq!(expired["path"]["status"], "failed");
    let recovered = app.post(RETRY).header("Authorization", &auth).await.assert_ok().json();
    assert_eq!(recovered["path"]["status"], "ready");
    assert_eq!(recovered["path"]["tasks"].as_array().unwrap().len(), 2);
    http.assert_sent_count(1);
    Ok(())
}
