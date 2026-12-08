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

    let summary = app
        .get("/api/plans/current/summary")
        .header("Authorization", &plan.auth)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .json();
    assert_eq!(summary["goal"]["title"], "Build a small book API");
    assert_eq!(summary["path"]["progress"], practiced["path"]["progress"]);
    assert_eq!(summary["path"]["nextTask"], practiced["path"]["tasks"][2]["action"]);
    assert_eq!(
        summary["path"]["remainingMinutes"],
        practiced["path"]["tasks"][2]["estimatedMinutes"]
    );
    assert!(summary.get("messages").is_none());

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

const REVISIONS: &str = "/api/plans/current/path/revision";
const CHAT: &str = "/api/plans/current/chat";
const RESPONSES: &str = "api.openai.com/v1/responses";

fn openai_output(value: Value) -> client::FakeResponse {
    client::response().json(json!({
        "status": "completed",
        "output": [{"type": "message", "content": [{"type": "output_text", "text": value.to_string()}]}]
    }))
}

fn retained(key: &str, id: &str, minutes: i32, prerequisites: &[&str]) -> Value {
    json!({
        "key": key, "gapId": "catalog:75", "retainedTaskId": id, "action": "",
        "finishCondition": "", "estimatedMinutes": minutes, "prerequisiteKeys": prerequisites
    })
}

fn added(key: &str, action: &str, finish: &str, prerequisites: &[&str]) -> Value {
    json!({
        "key": key, "gapId": "catalog:75", "retainedTaskId": null, "action": action,
        "finishCondition": finish, "estimatedMinutes": 15, "prerequisiteKeys": prerequisites
    })
}

fn coach_revision() -> client::FakeResponse {
    openai_output(
        json!({"message": "I'll prepare a preview.", "revisePath": true, "changes": null, "requirements": null}),
    )
}

async fn send(app: &Application, plan: &Fixture, turn: i32, message: &str) -> Value {
    app.post(CHAT)
        .header("Authorization", &plan.auth)
        .json(json!({"action": "message", "turn": turn, "message": message}))
        .await
        .assert_ok()
        .json()
}

async fn decide(app: &Application, plan: &Fixture, proposal: &Value, action: &str, status: u16) -> Value {
    app.post(REVISIONS)
        .header("Authorization", &plan.auth)
        .json(json!({"proposalId": proposal, "action": action}))
        .await
        .assert_status(status)
        .assert_header("cache-control", "no-store")
        .json()
}

async fn set_b_estimate(plan: &Fixture) -> laravel::Result<()> {
    let id = plan.ids[1].parse::<i64>().expect("exercise ID");
    db::query!("UPDATE plan_learning_tasks SET estimated_minutes = 30 WHERE id = {id}")
        .update()
        .await?;
    Ok(())
}

fn split_revision(plan: &Fixture) -> client::FakeResponse {
    openai_output(json!({"paceMinutes": 15, "exercises": [
        retained("C", &plan.ids[2], 15, &["B2"]),
        added("B2", "Attach the book response to the route", "GET /books returns the expected payload.", &["B1"]),
        added("B1", "Create a book route", "The route responds to a GET request.", &["A"]),
        retained("A", &plan.ids[0], 15, &[])
    ]}))
}

#[laravel::test(app = app::testing::with_openai_fixture)]
async fn a_split_keeps_completed_work_and_reconnects_prerequisites(app: Application) -> laravel::Result<()> {
    let plan = seed(&app, "Build a Python book API").await?;
    set_b_estimate(&plan).await?;
    let before = update(&app, &plan.auth, &plan.ids[0], "completed", 200).await;
    let http = client::fake()
        .with(
            RESPONSES,
            client::sequence().push(coach_revision()).push(split_revision(&plan)),
        )
        .prevent_stray_requests();
    let proposed = send(&app, &plan, 0, "I have 15 minutes per session. Can you split B?").await;
    assert_eq!(proposed["path"], before["path"]);
    assert_eq!(proposed["revision"]["status"], "ready");
    assert_eq!(proposed["revision"]["preview"]["paceMinutes"], 15);
    assert_eq!(
        proposed["revision"]["preview"]["progress"],
        json!({"completed": 1, "alreadyKnown": 0, "remaining": 3})
    );
    let proposal_id = &proposed["revision"]["id"];
    let accepted = decide(&app, &plan, proposal_id, "accept", 200).await;
    assert_eq!(accepted["revision"]["status"], "accepted");
    assert_eq!(accepted["path"]["revision"], 2);
    assert_eq!(accepted["path"]["paceMinutes"], 15);
    assert_eq!(
        accepted["path"]["progress"],
        proposed["revision"]["preview"]["progress"]
    );
    let path = &accepted["path"];
    let tasks = path["tasks"].as_array().expect("four exercises");
    assert_eq!(tasks.len(), 4);
    assert_eq!(tasks[0]["id"], plan.ids[0]);
    assert_eq!(tasks[0]["status"], "completed");
    assert_ne!(tasks[1]["id"], plan.ids[1]);
    assert_eq!(tasks[3]["id"], plan.ids[2]);
    assert_eq!(tasks[3]["prerequisiteIds"], json!([tasks[2]["id"]]));
    assert_eq!(path["nextTaskId"], tasks[1]["id"]);
    assert_eq!(accepted["pathHistory"][0]["readOnly"], true);
    assert_eq!(accepted["pathHistory"][0]["tasks"], before["path"]["tasks"]);
    assert!(accepted.get("carriedCompleted").is_none());
    assert_eq!(accepted, read(&app, &plan.auth).await);
    assert_eq!(accepted, decide(&app, &plan, proposal_id, "accept", 200).await);
    update(&app, &plan.auth, &plan.ids[1], "completed", 404).await;
    http.assert_sent_count(2);
    Ok(())
}

#[laravel::test(app = app::testing::with_openai_fixture)]
async fn decline_preserves_the_path_and_stale_acceptance_requires_a_fresh_preview(
    app: Application,
) -> laravel::Result<()> {
    let plan = seed(&app, "Build another Python API").await?;
    set_b_estimate(&plan).await?;
    let before = update(&app, &plan.auth, &plan.ids[0], "completed", 200).await;
    let refreshed = openai_output(json!({"paceMinutes": 15, "exercises": [
        retained("A", &plan.ids[0], 15, &[]),
        retained("B", &plan.ids[1], 30, &["A"]),
        retained("C", &plan.ids[2], 15, &["B"])
    ]}));
    let http = client::fake()
        .with(
            RESPONSES,
            client::sequence()
                .push(coach_revision())
                .push(split_revision(&plan))
                .push(coach_revision())
                .push(split_revision(&plan))
                .push(refreshed),
        )
        .prevent_stray_requests();

    let first = send(&app, &plan, 0, "Split the second exercise for 15-minute sessions.").await;
    let declined = decide(&app, &plan, &first["revision"]["id"], "decline", 200).await;
    assert_eq!(declined["path"], before["path"]);
    assert_eq!(declined["revision"]["status"], "declined");
    assert_eq!(
        declined["messages"].as_array().unwrap().last().unwrap()["body"],
        "Revision declined. The saved exercises are still available."
    );
    assert!(declined.get("pathHistory").is_none());

    let second = send(&app, &plan, 1, "Now prepare that same split.").await;
    let done = update(&app, &plan.auth, &plan.ids[1], "completed", 200).await;
    assert_eq!(done["revision"]["status"], "stale");
    let rejected = decide(&app, &plan, &second["revision"]["id"], "accept", 409).await;
    assert_eq!(rejected["path"], done["path"]);
    let new_preview = decide(&app, &plan, &second["revision"]["id"], "retry", 200).await;
    assert_eq!(new_preview["revision"]["status"], "ready");
    assert_ne!(new_preview["revision"]["id"], second["revision"]["id"]);
    let accepted = decide(&app, &plan, &new_preview["revision"]["id"], "accept", 200).await;
    assert_eq!(accepted["path"]["tasks"][1]["id"], plan.ids[1]);
    assert_eq!(accepted["path"]["tasks"][1]["status"], "completed");
    assert_eq!(accepted["path"]["nextTaskId"], plan.ids[2]);
    http.assert_sent_count(5);
    Ok(())
}

#[laravel::test(app = app::testing::with_openai_fixture)]
async fn a_goal_change_saves_analysis_immediately_and_lists_obsolete_completions_separately(
    app: Application,
) -> laravel::Result<()> {
    let plan = seed(&app, "Build a Python API").await?;
    update(&app, &plan.auth, &plan.ids[0], "completed", 200).await;
    update(&app, &plan.auth, &plan.ids[1], "already_known", 200).await;
    let alternate = "Build a Python CLI";
    let change = openai_output(json!({
        "message": "I updated your goal and am preparing a path preview.", "revisePath": true,
        "changes": {"goal": alternate, "evidenceQuote": alternate, "experience": null, "skills": []},
        "requirements": [{
            "catalogId": 75, "skill": "Python", "targetLevel": "beginner", "transferSkills": null,
            "experienceQuote": null, "rationale": "The CLI uses Python.",
            "remainingOutcome": "Accept a file path and print its line count."
        }]
    }));
    let exercises = openai_output(json!({"paceMinutes": null, "exercises": [
        retained("transferable", &plan.ids[1], 15, &[]),
        added("count", "Print a file's line count", "The CLI prints 3 for a three-line fixture.", &["transferable"])
    ]}));
    let http = client::fake()
        .with(RESPONSES, client::sequence().push(change).push(exercises))
        .prevent_stray_requests();
    let proposed = send(&app, &plan, 0, alternate).await;
    assert_eq!(proposed["profile"]["goal"], alternate);
    assert_eq!(proposed["analysis"]["goal"], alternate);
    assert_eq!(proposed["path"]["goal"], "Build a Python API");
    assert_eq!(proposed["path"]["readOnly"], true);
    assert_eq!(proposed["path"]["tasks"][0]["status"], "completed");
    let saved = decide(&app, &plan, &proposed["revision"]["id"], "accept", 200).await;
    assert_eq!(saved["path"]["goal"], alternate);
    assert_eq!(
        saved["path"]["progress"],
        json!({"completed": 0, "alreadyKnown": 1, "remaining": 1})
    );
    assert_eq!(saved["path"]["tasks"][0]["id"], plan.ids[1]);
    assert_eq!(
        saved["carriedCompleted"],
        json!([{
            "id": plan.ids[0], "action": "Write a response", "finishCondition": "A focused test passes."
        }])
    );
    assert_eq!(saved["pathHistory"][0]["tasks"][0]["status"], "completed");
    assert_eq!(saved, read(&app, &plan.auth).await);
    http.assert_sent_count(2);
    Ok(())
}

#[laravel::test(app = app::testing::with_openai_fixture)]
async fn retrying_a_malformed_revision_keeps_progress_recorded_during_the_outage(
    app: Application,
) -> laravel::Result<()> {
    let plan = seed(&app, "Build an API during the recovery test").await?;
    update(&app, &plan.auth, &plan.ids[0], "already_known", 200).await;
    let before = read(&app, &plan.auth).await;
    let refreshed = openai_output(json!({"paceMinutes": 15, "exercises": [
        retained("A", &plan.ids[0], 15, &[]),
        retained("B", &plan.ids[1], 15, &["A"]),
        retained("C", &plan.ids[2], 15, &["B"])
    ]}));
    let malformed = client::response().json(json!({
        "status": "completed",
        "output": [{"type": "message", "content": [{"type": "output_text", "text": "{malformed"}]}]
    }));
    let http = client::fake()
        .with(
            RESPONSES,
            client::sequence()
                .push(coach_revision())
                .push(malformed)
                .push(refreshed),
        )
        .prevent_stray_requests();
    let request = "Use 15-minute practice sessions for my remaining work.";
    let failed = send(&app, &plan, 0, request).await;
    assert_eq!(failed["revision"]["status"], "failed");
    assert_eq!(failed["revision"]["request"], request);
    assert_eq!(failed["path"], before["path"]);
    assert_eq!(read(&app, &plan.auth).await, failed);

    update(&app, &plan.auth, &plan.ids[1], "completed", 200).await;
    let proposed = decide(&app, &plan, &failed["revision"]["id"], "retry", 200).await;
    assert_eq!(proposed["revision"]["status"], "ready");
    assert_eq!(proposed["revision"]["request"], request);
    assert_eq!(
        proposed["revision"]["preview"]["previous"]["tasks"][1]["status"],
        "completed"
    );
    assert_eq!(
        proposed["revision"]["preview"]["progress"],
        json!({"completed": 1, "alreadyKnown": 1, "remaining": 1})
    );
    decide(&app, &plan, &failed["revision"]["id"], "retry", 409).await;
    let accepted = decide(&app, &plan, &proposed["revision"]["id"], "accept", 200).await;
    assert_eq!(accepted["path"]["tasks"][1]["id"], plan.ids[1]);
    assert_eq!(accepted["path"]["tasks"][1]["status"], "completed");
    assert_eq!(accepted["path"]["nextTaskId"], plan.ids[2]);
    assert_eq!(
        accepted["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|message| message["body"] == request)
            .count(),
        1
    );
    let requests = http.sent();
    assert_eq!(requests.len(), 3);
    let retried = requests[2].data();
    let context: Value = serde_json::from_str(retried["input"][0]["content"].as_str().unwrap()).unwrap();
    assert_eq!(context["request"], request);
    assert_eq!(context["savedPath"]["tasks"][1]["status"], "completed");
    Ok(())
}

#[laravel::test(app = app::testing::with_openai_fixture)]
async fn invalid_provider_credentials_keep_the_saved_path_usable(app: Application) -> laravel::Result<()> {
    let plan = seed(&app, "Build an API with a temporarily unavailable assistant").await?;
    let before = read(&app, &plan.auth).await;
    let diagnostic = "synthetic provider authentication diagnostic";
    let http = client::fake()
        .with(
            RESPONSES,
            client::sequence()
                .push(
                    client::response()
                        .status(401)
                        .json(json!({"error": {"message": diagnostic}})),
                )
                .push(openai_output(
                    json!({"message": "Start with the next available exercise.", "revisePath": false,
            "changes": null, "requirements": null}),
                )),
        )
        .prevent_stray_requests();
    let request = "Can you explain what I should do next?";
    let failed = send(&app, &plan, 0, request).await;
    assert_eq!(failed["chat"]["status"], "failed");
    assert_eq!(failed["path"], before["path"]);
    assert!(!failed.to_string().contains(diagnostic));
    assert_eq!(read(&app, &plan.auth).await, failed);
    update(&app, &plan.auth, &plan.ids[0], "completed", 200).await;
    let recovered = app
        .post(CHAT)
        .header("Authorization", &plan.auth)
        .json(json!({"action": "retry", "turn": 1}))
        .await
        .assert_ok()
        .json();
    assert_eq!(recovered["chat"]["status"], "idle");
    assert_eq!(recovered["path"]["tasks"][0]["status"], "completed");
    assert_eq!(
        recovered["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|message| message["body"] == request)
            .count(),
        1
    );
    http.assert_sent_count(2);
    Ok(())
}
