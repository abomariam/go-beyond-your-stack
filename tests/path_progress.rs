use app::plans::{create_plan, resolve_plan_id};
use laravel::{db, testing::prelude::*};
use serde_json::Value;

const CURRENT: &str = "/api/plans/current";
const PROGRESS: &str = "/api/plans/current/path/progress";

struct Fixture {
    auth: String,
    ids: Vec<String>,
}

async fn seed(goal: &str) -> laravel::Result<Fixture> {
    let token = create_plan(goal).await?;
    let auth = format!("Bearer {token}");
    let plan_id = resolve_plan_id(&token).await?.expect("saved plan");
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
    Ok(Fixture { auth, ids })
}

async fn update(app: &Application, auth: &str, task: &str, expected_status: u16) -> Value {
    app.put(PROGRESS)
        .header("Authorization", auth)
        .json(json!({"taskId": task}))
        .await
        .assert_status(expected_status)
        .assert_header("cache-control", "no-store")
        .json()
}

async fn read(app: &Application, auth: &str) -> Value {
    app.get(CURRENT).header("Authorization", auth).await.assert_ok().json()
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
    let baseline = read(&app, &plan.auth).await;
    let other_baseline = read(&app, &other.auth).await;
    let path = &baseline["path"];
    assert_eq!(path["progress"], json!({"completed": 0, "remaining": 3}));
    assert_eq!(path["nextTaskId"], *a);
    assert_eq!(path["tasks"][2]["unmetPrerequisiteIds"], json!([b]));

    app.put(PROGRESS).json(json!({"taskId": a})).await.assert_status(404);
    assert_eq!(
        update(&app, &plan.auth, &other.ids[0], 404).await,
        json!({"message": "Exercise not found."})
    );
    update(&app, &plan.auth, "invalid", 422).await;
    app.put(PROGRESS)
        .header("Authorization", &plan.auth)
        .json(json!({"taskId": a, "unexpected": true}))
        .await
        .assert_status(422);
    let blocked = update(&app, &plan.auth, c, 409).await;
    assert_eq!(blocked["path"], *path);
    assert_eq!(blocked["progressError"], "Finish the prerequisite exercises first.");

    let completed = update(&app, &plan.auth, a, 200).await;
    assert_eq!(completed["path"]["tasks"][0]["status"], "completed");
    assert_eq!(completed["path"]["tasks"][1]["unmetPrerequisiteIds"], json!([]));
    assert!(completed["path"]["tasks"][1].get("prerequisiteIds").is_none());
    assert_eq!(completed["path"]["progress"], json!({"completed": 1, "remaining": 2}));
    assert_eq!(completed["path"]["nextTaskId"], *b);
    assert_eq!(update(&app, &plan.auth, a, 200).await, completed);

    let practiced = update(&app, &plan.auth, b, 200).await;
    assert_eq!(practiced["path"]["progress"], json!({"completed": 2, "remaining": 1}));
    assert_eq!(practiced["path"]["nextTaskId"], *c);
    assert_eq!(practiced, read(&app, &plan.auth).await);

    let summary = app
        .get("/api/plans/current/summary")
        .header("Authorization", &plan.auth)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .json();
    assert_eq!(summary["goal"]["title"], "Build a small book API");
    assert_eq!(summary["path"]["progress"], practiced["path"]["progress"]);
    assert_eq!(summary["path"]["nextTask"], practiced["path"]["tasks"][2]["title"]);
    assert_eq!(
        summary["path"]["remainingMinutes"],
        practiced["path"]["tasks"][2]["estimatedMinutes"]
    );
    assert!(summary.get("messages").is_none());

    let finished = update(&app, &plan.auth, c, 200).await;
    assert_eq!(finished["path"]["progress"], json!({"completed": 3, "remaining": 0}));
    assert_eq!(finished["path"]["nextTaskId"], Value::Null);
    assert_eq!(finished, read(&app, &plan.auth).await);
    assert_eq!(other_baseline, read(&app, &other.auth).await);
    Ok(())
}
