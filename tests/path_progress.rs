use app::plans::create_plan;
use laravel::{db, testing::prelude::*};
use serde_json::Value;

struct Fixture {
    plan_id: i64,
    ids: Vec<String>,
}

async fn seed(goal: &str) -> laravel::Result<Fixture> {
    let plan_id = create_plan(goal).await?;
    db::query!(
        "INSERT INTO plan_profiles (plan_id, goal, version, prior_skills_unknown)
        VALUES ({plan_id}, {goal}, 1, false)"
    )
    .insert()
    .await?;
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
        "INSERT INTO plan_learning_paths (plan_id, analysis_revision, profile_version, goal)
         VALUES ({plan_id}, 1, 1, {goal})"
    )
    .insert()
    .await?;
    let mut previous: Option<i64> = None;
    let mut ids = Vec::new();
    for (position, title) in [
        (0_i32, "Write a response"),
        (1, "Expose a route"),
        (2, "Validate a parameter"),
    ] {
        let id = db::query!(
            "INSERT INTO plan_learning_tasks (plan_id, position, gap_id, gap_skill, title, description, estimated_minutes)
             VALUES ({plan_id}, {position}, 'catalog:75', 'Python', {title}, 'A focused test passes.', 15)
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
    Ok(Fixture { plan_id, ids })
}

async fn update(app: &Application, plan_id: i64, task: &str, expected_status: u16) -> Value {
    app.put(format!("/api/plans/{plan_id}/path/progress"))
        .json(json!({"taskId": task}))
        .await
        .assert_status(expected_status)
        .assert_header("cache-control", "no-store")
        .json()
}

async fn read(app: &Application, plan_id: i64) -> Value {
    app.get(format!("/api/plans/{plan_id}")).await.assert_ok().json()
}

#[laravel::test]
async fn completing_exercises_unlocks_prerequisites_and_restores_the_next_task(
    app: Application,
) -> laravel::Result<()> {
    let plan = seed("Build a small book API").await?;
    let other = seed("Build a separate API").await?;
    let [a, b, c] = plan.ids.as_slice() else {
        panic!("expected each exercise");
    };
    let baseline = read(&app, plan.plan_id).await;
    let other_baseline = read(&app, other.plan_id).await;
    let path = &baseline["path"];
    assert_eq!(path["progress"], json!({"completed": 0, "remaining": 3}));
    assert_eq!(path["nextTaskId"], *a);
    assert_eq!(path["tasks"][2]["unmetPrerequisiteIds"], json!([b]));

    app.put("/api/plans/0/path/progress")
        .json(json!({"taskId": a}))
        .await
        .assert_status(404);
    assert_eq!(
        update(&app, plan.plan_id, &other.ids[0], 404).await,
        json!({"message": "Exercise not found."})
    );
    update(&app, plan.plan_id, "invalid", 422).await;
    app.put(format!("/api/plans/{}/path/progress", plan.plan_id))
        .json(json!({"taskId": a, "unexpected": true}))
        .await
        .assert_status(422);
    let blocked = update(&app, plan.plan_id, c, 409).await;
    assert_eq!(blocked["path"], *path);
    assert_eq!(blocked["progressError"], "Finish the prerequisite exercises first.");

    let completed = update(&app, plan.plan_id, a, 200).await;
    assert_eq!(completed["path"]["tasks"][0]["status"], "completed");
    assert_eq!(completed["path"]["tasks"][1]["unmetPrerequisiteIds"], json!([]));
    assert!(completed["path"]["tasks"][1].get("prerequisiteIds").is_none());
    assert_eq!(completed["path"]["progress"], json!({"completed": 1, "remaining": 2}));
    assert_eq!(completed["path"]["nextTaskId"], *b);
    assert_eq!(update(&app, plan.plan_id, a, 200).await, completed);

    let practiced = update(&app, plan.plan_id, b, 200).await;
    assert_eq!(practiced["path"]["progress"], json!({"completed": 2, "remaining": 1}));
    assert_eq!(practiced["path"]["nextTaskId"], *c);
    assert_eq!(practiced, read(&app, plan.plan_id).await);

    let index: Value = app
        .get("/api/plans")
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .json();
    let plans = index["plans"].as_array().expect("saved plans");
    let summary = plans
        .iter()
        .find(|row| row["id"] == plan.plan_id.to_string())
        .expect("plan summary");
    assert_eq!(summary["goal"]["title"], "Build a small book API");
    assert_eq!(summary["path"]["progress"], practiced["path"]["progress"]);
    assert_eq!(summary["path"]["nextTask"], practiced["path"]["tasks"][2]["title"]);
    assert_eq!(
        summary["path"]["remainingMinutes"],
        practiced["path"]["tasks"][2]["estimatedMinutes"]
    );
    assert!(summary.get("messages").is_none());

    let finished = update(&app, plan.plan_id, c, 200).await;
    assert_eq!(finished["path"]["progress"], json!({"completed": 3, "remaining": 0}));
    assert_eq!(finished["path"]["nextTaskId"], Value::Null);
    assert_eq!(finished, read(&app, plan.plan_id).await);
    assert_eq!(other_baseline, read(&app, other.plan_id).await);
    Ok(())
}
