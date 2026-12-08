use app::{plans::create_plan, testing::with_openai_fixture};
use laravel::{http::client, testing::prelude::*};
use serde_json::Value;
use sha2::{Digest, Sha256};

const CURRENT: &str = "/api/plans/current";
const CHAT: &str = "/api/plans/current/chat";
const PROFILE: &str = "/api/plans/current/profile";
const RESPONSES: &str = "api.openai.com/v1/responses";

fn completion(message: &str, requirements: Value, changes: Value) -> client::FakeResponse {
    output(json!({ "message": message, "requirements": requirements, "changes": changes }))
}

fn output(result: Value) -> client::FakeResponse {
    client::response().json(json!({
        "status": "completed",
        "output": [{"type": "message", "content": [{"type": "output_text", "text": result.to_string()}]}]
    }))
}

fn exercise(key: &str, gap: &str, action: &str, prerequisites: &[&str]) -> Value {
    json!({
        "key": key, "gapId": gap, "action": action, "estimatedMinutes": 20,
        "finishCondition": "A focused test demonstrates the result.", "prerequisiteKeys": prerequisites
    })
}

fn requirement(id: Option<i64>, name: &str, target: &str, transfer: Value, rationale: &str, outcome: &str) -> Value {
    json!({
        "catalogId": id,
        "skill": name,
        "targetLevel": target,
        "transferSkills": transfer,
        "experienceQuote": null,
        "rationale": rationale,
        "remainingOutcome": outcome
    })
}

async fn plan(app: &Application, goal: &str, experience: Option<&str>, skills: Value) -> laravel::Result<String> {
    let auth = format!("Bearer {}", create_plan(goal).await?);
    app.put(PROFILE)
        .header("Authorization", &auth)
        .json(json!({
            "expectedVersion": null,
            "goal": goal,
            "experience": experience,
            "skills": skills,
            "noPriorSkills": false
        }))
        .await
        .assert_ok();
    Ok(auth)
}

async fn message(app: &Application, auth: &str, turn: i32, text: &str) -> Value {
    app.post(CHAT)
        .header("Authorization", auth)
        .json(json!({"action": "message", "turn": turn, "message": text}))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .json()
}

async fn read(app: &Application, auth: &str) -> Value {
    app.get(CURRENT).header("Authorization", auth).await.assert_ok().json()
}

#[laravel::test(app = with_openai_fixture)]
async fn chat_reuses_the_profile_answers_questions_and_saves_a_validated_refresh(
    app: Application,
) -> laravel::Result<()> {
    let rest = requirement(
        Some(377),
        "REST API",
        "beginner",
        json!([]),
        "Your REST skill covers the basic API design.",
        "Design resource endpoints.",
    );
    let python = requirement(
        Some(75),
        "Python",
        "intermediate",
        json!([]),
        "Typed functions and models support the book API.",
        "Write typed functions for book responses.",
    );
    let fastapi = requirement(
        Some(430),
        "FastAPI",
        "beginner",
        json!([0]),
        "REST API experience helps choose resources. FastAPI still requires framework-specific routing.",
        "Expose and validate a book endpoint.",
    );
    let requirements = json!([rest, python, fastapi, rest]);
    let correction = "I'm already advanced in Python. Please rerun the analysis.";
    let invalid = requirement(
        Some(430),
        "FastAPI",
        "beginner",
        json!([55]),
        "An invalid profile reference cannot become evidence.",
        "Expose a book endpoint.",
    );
    let replies = client::sequence()
        .push(completion(
            "Here is what you still need to learn.",
            requirements.clone(),
            Value::Null,
        ))
        .push(output(json!({"exercises": [
            exercise("route", "catalog:430", "Add a FastAPI books route", &["python"]),
            exercise("python", "catalog:75", "Write a typed Python book response", &[])
        ]})))
        .push(completion(
            "FastAPI's router still needs practice.",
            Value::Null,
            Value::Null,
        ))
        .push(completion(
            "I updated your Python level and refreshed the gaps.",
            requirements.clone(),
            json!({
                "evidenceQuote": "advanced in Python",
                "goal": null,
                "experience": null,
                "skills": [{"name": "Python", "level": "advanced"}]
            }),
        ))
        .push(client::failed_connection())
        .push(completion("Updated the old analysis.", json!([invalid]), Value::Null))
        .push(completion(
            "The analysis has been refreshed.",
            requirements,
            Value::Null,
        ));
    let http = client::fake().with(RESPONSES, replies).prevent_stray_requests();
    let auth = plan(
        &app,
        "Build a FastAPI book API",
        Some("Built REST APIs with Laravel for three years."),
        json!([
            {"name": "REST API", "level": "intermediate"},
            {"name": "Laravel", "level": "intermediate"},
            {"name": "Python", "level": "beginner"}
        ]),
    )
    .await?;

    assert!(read(&app, &auth).await.get("analysis").is_none());
    http.assert_nothing_sent();
    let first = message(&app, &auth, 0, "What should I learn for this goal?").await;
    let analysis = &first["analysis"];
    assert_eq!(analysis["profileVersion"], 1);
    assert_eq!(analysis["requirements"].as_array().unwrap().len(), 3);
    assert_eq!(analysis["requirements"][0]["status"], "met");
    assert_eq!(analysis["requirements"][0]["remainingOutcome"], Value::Null);
    assert_eq!(analysis["requirements"][1]["status"], "partial");
    assert_eq!(analysis["requirements"][2]["status"], "partial");
    assert_eq!(analysis["requirements"][2]["evidence"][0]["name"], "REST API");
    assert_eq!(analysis["requirements"][2]["id"], "catalog:430");
    assert_eq!(first["path"]["status"], "ready");
    assert_eq!(first["path"]["tasks"][0]["gapId"], "catalog:75");
    assert_eq!(first["path"]["nextTaskId"], first["path"]["tasks"][0]["id"]);

    let sent = http.sent();
    let context: Value = serde_json::from_str(sent[0].data()["input"][0]["content"].as_str().unwrap()).unwrap();
    assert!(context["relevantCatalog"].as_array().unwrap().contains(&json!({
        "id": 430, "name": "FastAPI", "parentId": 75
    })));
    let explained = message(&app, &auth, 1, "Why do I still need FastAPI routing?").await;
    assert_eq!(explained["analysis"], *analysis);
    assert_eq!(
        explained["messages"][4]["body"],
        "FastAPI's router still needs practice."
    );
    let changed = message(&app, &auth, 2, correction).await;
    assert_eq!(changed["profile"]["skills"][2]["level"], "advanced");
    assert_eq!(changed["profile"]["version"], 2);
    assert_eq!(changed["analysis"]["profileVersion"], 2);
    assert_eq!(changed["analysis"]["requirements"][1]["status"], "met");
    assert_eq!(changed["analysis"]["requirements"][1]["remainingOutcome"], Value::Null);
    assert_eq!(changed["path"]["tasks"], first["path"]["tasks"]);
    assert_eq!(changed["path"]["readOnly"], true);
    assert_eq!(changed["path"]["nextTaskId"], Value::Null);
    assert_eq!(changed["analysis"]["revision"], 2);
    assert_eq!(changed["path"]["analysisRevision"], 1);
    assert_eq!(changed["revision"]["status"], "failed");

    let request = "Rerun the analysis with my saved profile.";
    let failed = message(&app, &auth, 3, request).await;
    assert_eq!(failed["chat"]["status"], "failed");
    assert_eq!(failed["analysis"], changed["analysis"]);
    app.post(CHAT)
        .header("Authorization", &auth)
        .json(json!({"action": "message", "turn": 3, "message": request}))
        .await
        .assert_status(409);
    let retry = json!({"action": "retry", "turn": 4});
    let recovered = app
        .post(CHAT)
        .header("Authorization", &auth)
        .json(&retry)
        .await
        .assert_ok()
        .json();
    app.post(CHAT)
        .header("Authorization", &auth)
        .json(&retry)
        .await
        .assert_status(409);
    assert_eq!(recovered["chat"]["status"], "idle");
    assert_eq!(recovered["analysis"], changed["analysis"]);
    let messages = recovered["messages"].as_array().unwrap();
    assert_eq!(messages.iter().filter(|entry| entry["body"] == request).count(), 1);
    assert_eq!(recovered, read(&app, &auth).await);
    http.assert_sent_count(7);
    Ok(())
}

#[laravel::test(app = with_openai_fixture)]
async fn chat_clarifies_and_can_evaluate_custom_skills_or_show_a_covered_goal(app: Application) -> laravel::Result<()> {
    let gleam = requirement(
        None,
        "Gleam",
        "beginner",
        Value::Null,
        "A Gleam CLI needs basic Gleam functions and pattern matching.",
        "Read a path from the command line.",
    );
    let sql = requirement(
        Some(92),
        "SQL",
        "beginner",
        Value::Null,
        "Your existing SQL level covers the aggregation goal.",
        "Group rows and count members.",
    );
    let gleam_gap = format!("local:{}", hex::encode(Sha256::digest(b"gleam")));
    let http = client::fake()
        .with(
            RESPONSES,
            client::sequence()
                .push(completion(
                    "Have you built a command-line tool before?",
                    Value::Null,
                    Value::Null,
                ))
                .push(completion("Gleam is a gap for this CLI.", json!([gleam]), Value::Null))
                .push(output(json!({"exercises": [
                    exercise("read", &gleam_gap, "Read a fixture file from a Gleam CLI", &[])
                ]})))
                .push(completion(
                    "You already meet the requirement.",
                    json!([sql]),
                    Value::Null,
                )),
        )
        .prevent_stray_requests();
    let gleam_auth = plan(
        &app,
        "Build a Gleam CLI that counts lines in a file",
        None,
        json!([
            {"name": "SQL", "level": "intermediate"}
        ]),
    )
    .await?;
    let sql_auth = plan(
        &app,
        "Group and count rows with SQL",
        Some("I write aggregate queries weekly."),
        json!([
            {"name": "SQL", "level": "advanced"}
        ]),
    )
    .await?;
    let clarification = message(&app, &gleam_auth, 0, "What am I missing?").await;
    assert!(clarification.get("analysis").is_none());
    assert_eq!(
        clarification["messages"][2]["body"],
        "Have you built a command-line tool before?"
    );
    let evaluated = message(
        &app,
        &gleam_auth,
        1,
        "I'd rather not share that. Please run the analysis anyway.",
    )
    .await;
    let gap = &evaluated["analysis"]["requirements"][0];
    assert_eq!(gap["skill"], "Gleam");
    assert_eq!(gap["status"], "missing");
    assert_eq!(gap["evidence"], json!([]));
    assert!(gap["id"].as_str().unwrap().starts_with("local:"));
    assert_eq!(evaluated["path"]["tasks"][0]["gapSkill"], "Gleam");
    assert!(read(&app, &sql_auth).await.get("analysis").is_none());
    let covered = message(&app, &sql_auth, 0, "Evaluate my skills against the SQL goal.").await;
    assert_eq!(covered["analysis"]["requirements"][0]["status"], "met");
    assert_eq!(covered["path"]["status"], "ready");
    assert_eq!(covered["path"]["nextTaskId"], Value::Null);
    assert_eq!(covered["path"]["tasks"], json!([]));
    assert_eq!(read(&app, &gleam_auth).await["analysis"], evaluated["analysis"]);
    http.assert_sent_count(4);
    Ok(())
}

#[laravel::test(app = with_openai_fixture)]
async fn a_timed_out_initial_path_can_retry_from_saved_analysis(app: Application) -> laravel::Result<()> {
    const RETRY: &str = "/api/plans/current/path/retry";
    let fastapi = requirement(
        Some(430),
        "FastAPI",
        "beginner",
        Value::Null,
        "The goal needs FastAPI routing.",
        "Expose a book response through GET /books.",
    );
    let http = client::fake()
        .with(
            RESPONSES,
            client::sequence()
                .push(completion("FastAPI routing is the gap.", json!([fastapi]), Value::Null))
                .push(client::response().status(504))
                .push(output(json!({"exercises": [
                    exercise("route", "catalog:430", "Expose GET /books", &[])
                ]}))),
        )
        .prevent_stray_requests();
    let auth = plan(
        &app,
        "Build a book API",
        Some("I can already write Python scripts."),
        json!([
            {"name": "Python", "level": "intermediate"}
        ]),
    )
    .await?;
    let request = "What do I need to practice for the book API?";
    let failed = message(&app, &auth, 0, request).await;
    assert_eq!(failed["chat"]["status"], "idle");
    assert_eq!(failed["path"]["status"], "failed");
    assert_eq!(failed["path"]["tasks"], json!([]));
    assert_eq!(failed["profile"]["goal"], "Build a book API");
    assert_eq!(failed["analysis"]["requirements"][0]["skill"], "FastAPI");
    assert_eq!(read(&app, &auth).await, failed);

    let recovered = app.post(RETRY).header("Authorization", &auth).await.assert_ok().json();
    assert_eq!(recovered["path"]["status"], "ready");
    assert_eq!(recovered["path"]["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(recovered["analysis"], failed["analysis"]);
    assert_eq!(recovered["messages"], failed["messages"]);
    assert_eq!(
        recovered["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|message| message["body"] == request)
            .count(),
        1
    );
    app.post(RETRY)
        .header("Authorization", &auth)
        .await
        .assert_status(409)
        .assert_exact_json(&recovered);
    assert_eq!(read(&app, &auth).await, recovered);
    let sent = http.sent();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[1].data()["input"], sent[2].data()["input"]);
    Ok(())
}
