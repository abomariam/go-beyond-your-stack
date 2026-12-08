use app::plans::{create_plan, resolve_plan_id};
use laravel::{db, http::client, testing::prelude::*};
use serde_json::Value;

const CURRENT: &str = "/api/plans/current";
const PROGRESS: &str = "/api/plans/current/path/progress";

struct Fixture {
    plan_id: i64,
    auth: String,
    ids: Vec<String>,
}

async fn seed(app: &Application, goal: &str) -> laravel::Result<Fixture> {
    let token = create_plan(goal).await?;
    let auth = format!("Bearer {token}");
    let plan_id = resolve_plan_id(&token).await?.expect("saved plan");
    app.put("/api/plans/current/profile")
        .header("Authorization", &auth)
        .json(json!({
            "expectedVersion": null, "goal": goal, "experience": null, "noPriorSkills": true, "skills": []
        }))
        .await
        .assert_ok();
    let result = json!({"goal": goal, "requirements": [{
        "id": "catalog:75", "catalogId": 75, "skill": "Python", "targetLevel": "beginner",
        "status": "missing", "evidence": [], "experienceQuote": null, "rationale": "The API uses Python.",
        "remainingOutcome": "Write a book response."
    }]})
    .to_string();
    db::query!(
        "INSERT INTO plan_gap_analyses (plan_id, profile_version, result)
         VALUES ({plan_id}, 1, CAST({result} AS text)::jsonb)"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO plan_learning_paths (plan_id, analysis_revision, profile_version, goal, status, attempt)
         VALUES ({plan_id}, 1, 1, {goal}, 'ready', 1)"
    )
    .insert()
    .await?;
    let mut previous: Option<i64> = None;
    let mut ids = Vec::new();
    for (position, action) in [
        (0_i32, "Write a response"),
        (1, "Expose a route"),
        (2, "Validate a parameter"),
    ] {
        let id = db::query!(
            "INSERT INTO plan_learning_tasks (plan_id, position, gap_id, gap_skill, action, finish_condition, estimated_minutes)
             VALUES ({plan_id}, {position}, 'catalog:75', 'Python', {action}, 'A focused test passes.', 15)
             RETURNING id"
        ).insert_returning_id().await?.expect("saved task");
        if let Some(prerequisite) = previous {
            db::query!(
                "INSERT INTO plan_learning_prerequisites (plan_id, task_id, prerequisite_id)
                 VALUES ({plan_id}, {id}, {prerequisite})"
            )
            .insert()
            .await?;
        }
        previous = Some(id);
        ids.push(id.to_string());
    }
    Ok(Fixture { plan_id, auth, ids })
}

async fn update(app: &Application, auth: &str, task: &str, outcome: &str, expected_status: u16) -> Value {
    app.put(PROGRESS)
        .header("Authorization", auth)
        .json(json!({"taskId": task, "outcome": outcome}))
        .await
        .assert_status(expected_status)
        .assert_header("cache-control", "no-store")
        .json()
}

async fn read(app: &Application, auth: &str) -> Value {
    app.get(CURRENT).header("Authorization", auth).await.assert_ok().json()
}

#[laravel::test]
async fn final_outcomes_unlock_prerequisites_and_restore_the_next_task(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let plan = seed(&app, "Build a small book API").await?;
    let other = seed(&app, "Build a separate API").await?;
    let [a, b, c] = plan.ids.as_slice() else {
        panic!("expected each exercise");
    };
    let baseline = read(&app, &plan.auth).await;
    let other_baseline = read(&app, &other.auth).await;
    let path = &baseline["path"];
    assert_eq!(
        path["progress"],
        json!({"completed": 0, "alreadyKnown": 0, "remaining": 3})
    );
    assert_eq!(path["nextTaskId"], *a);
    assert_eq!(path["tasks"][2]["unmetPrerequisiteIds"], json!([b]));
    assert_eq!(path["readOnly"], false);

    app.put(PROGRESS)
        .json(json!({"taskId": a, "outcome": "completed"}))
        .await
        .assert_status(404);
    assert_eq!(
        update(&app, &plan.auth, &other.ids[0], "completed", 404).await,
        json!({"message": "Exercise not found."})
    );
    update(&app, &plan.auth, "invalid", "completed", 422).await;
    update(&app, &plan.auth, a, "remaining", 422).await;
    let blocked = update(&app, &plan.auth, c, "completed", 409).await;
    assert_eq!(blocked["path"], *path);
    assert_eq!(blocked["progressError"], "Finish the prerequisite exercises first.");

    let known = update(&app, &plan.auth, a, "already_known", 200).await;
    assert_eq!(known["path"]["tasks"][0]["status"], "already_known");
    assert_eq!(known["path"]["tasks"][1]["unmetPrerequisiteIds"], json!([]));
    assert_eq!(
        known["path"]["progress"],
        json!({"completed": 0, "alreadyKnown": 1, "remaining": 2})
    );
    assert_eq!(known["path"]["nextTaskId"], *b);
    assert_eq!(update(&app, &plan.auth, a, "already_known", 200).await, known);
    let opposing = update(&app, &plan.auth, a, "completed", 409).await;
    assert_eq!(opposing["path"], known["path"]);

    let practiced = update(&app, &plan.auth, b, "completed", 200).await;
    assert_eq!(
        practiced["path"]["progress"],
        json!({"completed": 1, "alreadyKnown": 1, "remaining": 1})
    );
    assert_eq!(practiced["path"]["nextTaskId"], *c);
    assert_eq!(practiced, read(&app, &plan.auth).await);

    let finished = update(&app, &plan.auth, c, "completed", 200).await;
    assert_eq!(
        finished["path"]["progress"],
        json!({"completed": 2, "alreadyKnown": 1, "remaining": 0})
    );
    assert_eq!(finished["path"]["nextTaskId"], Value::Null);
    assert_eq!(finished, read(&app, &plan.auth).await);
    assert_eq!(other_baseline, read(&app, &other.auth).await);
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn outdated_paths_keep_their_counts_but_reject_further_progress(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let analysis_changed = seed(&app, "Build an API for books").await?;
    let profile_changed = seed(&app, "Build an API for games").await?;
    for plan in [&analysis_changed, &profile_changed] {
        update(&app, &plan.auth, &plan.ids[0], "completed", 200).await;
    }
    let plan_id = analysis_changed.plan_id;
    db::query!("UPDATE plan_gap_analyses SET revision = revision + 1 WHERE plan_id = {plan_id}")
        .update()
        .await?;
    app.put("/api/plans/current/profile")
        .header("Authorization", &profile_changed.auth)
        .json(json!({
            "expectedVersion": 1, "goal": "Build an API for board games", "experience": null,
            "noPriorSkills": true, "skills": []
        }))
        .await
        .assert_ok();
    for plan in [&analysis_changed, &profile_changed] {
        let snapshot = read(&app, &plan.auth).await;
        let path = &snapshot["path"];
        assert_eq!(path["readOnly"], true);
        assert_eq!(
            path["progress"],
            json!({"completed": 1, "alreadyKnown": 0, "remaining": 2})
        );
        assert_eq!(path["nextTaskId"], Value::Null);
        assert_eq!(path["tasks"][0]["status"], "completed");
        assert_eq!(path["tasks"][1]["unmetPrerequisiteIds"], json!([]));
        let rejected = update(&app, &plan.auth, &plan.ids[1], "already_known", 409).await;
        assert_eq!(rejected["path"], *path);
        assert!(rejected["progressError"].as_str().unwrap().contains("read-only"));
        assert_eq!(snapshot, read(&app, &plan.auth).await);
    }
    http.assert_nothing_sent();
    Ok(())
}
