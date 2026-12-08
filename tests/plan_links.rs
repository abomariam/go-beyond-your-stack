use laravel::db;
use laravel::testing::prelude::*;

const INDEX: &str = "/api/plans";

#[laravel::test]
async fn plan_pages_open_without_credentials(app: Application) {
    for (path, component) in [("/plans/new", "NewPlan"), ("/plans/1", "SavedPlan")] {
        let page = app.get(path).await.assert_ok().assert_inertia();
        page.component(component);
    }
}

async fn create_plan_link(app: &Application, opening_message: &str) -> String {
    let response = app
        .post("/api/plans")
        .json(json!({ "openingMessage": opening_message }))
        .await;
    response.assert_status(201).assert_header("cache-control", "no-store");
    let body: serde_json::Value = response.json();
    let url = body["planUrl"].as_str().expect("relative plan link");
    let id = url.strip_prefix("/plans/").expect("plan route");
    assert!(id.parse::<i64>().is_ok_and(|id| id > 0));
    url.to_owned()
}

#[laravel::test]
async fn plan_links_reopen_independent_conversations_without_a_session(app: Application) {
    let fastapi = create_plan_link(&app, "  Learn FastAPI\n  with Python  ").await;
    let cli = create_plan_link(&app, "Build a CLI").await;
    assert!(fastapi != cli);

    for (url, body) in [
        (&fastapi, "Learn FastAPI\n  with Python"),
        (&cli, "Build a CLI"),
        (&fastapi, "Learn FastAPI\n  with Python"),
    ] {
        app.get(format!("/api{url}"))
            .await
            .assert_ok()
            .assert_header("cache-control", "no-store")
            .assert_exact_json(json!({
                "version": "0", "messages": [{ "role": "learner", "body": body }], "profile": null,
                "path": null, "chat": { "turn": 1, "status": "ready" }
            }));
    }
    app.assert_database_count("plans", 2).await;
    app.assert_database_count("plan_messages", 2).await;
}

#[laravel::test]
async fn invalid_opening_fields_share_one_error_and_write_nothing(app: Application) {
    for input in [
        json!({}),
        json!({ "openingMessage": null }),
        json!({ "openingMessage": 42 }),
        json!({ "openingMessage": ["Learn FastAPI"] }),
        json!({ "openingMessage": "" }),
        json!({ "openingMessage": " \t\n " }),
    ] {
        app.post("/api/plans")
            .json(input)
            .await
            .assert_status(422)
            .assert_header("cache-control", "no-store")
            .assert_exact_json(json!({ "errors": { "openingMessage": "Enter a goal to start your plan." } }));
    }
    app.assert_database_empty("plans").await;
    app.assert_database_empty("plan_messages").await;
}

#[laravel::test]
async fn index_lists_all_plans_in_order_with_or_without_a_profile(app: Application) -> laravel::Result<()> {
    app.get(INDEX)
        .await
        .assert_ok()
        .assert_exact_json(json!({ "plans": [] }));
    let first = create_plan_link(&app, "Learn FastAPI").await;
    let second = create_plan_link(&app, "Build a CLI").await;
    let first_id = first.trim_start_matches("/plans/").parse::<i64>().unwrap();
    let second_id = second.trim_start_matches("/plans/");
    db::query!("UPDATE plans SET created_at = '2026-01-01 00:00:00'")
        .statement()
        .await?;
    db::query!(
        "INSERT INTO plan_profiles (plan_id, goal, version, prior_skills_unknown)
         VALUES ({first_id}, 'Build a Python API', 1, true)"
    )
    .insert()
    .await?;
    app.get(INDEX)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_exact_json(json!({ "plans": [
            { "id": second_id, "planUrl": second, "goal": { "title": "Build a CLI", "createdAt": 1767225600000_i64 }, "path": null },
            { "id": first_id.to_string(), "planUrl": first, "goal": { "title": "Build a Python API", "createdAt": 1767225600000_i64 }, "path": null }
        ] }));
    Ok(())
}

#[laravel::test]
async fn rejected_json_requests_cannot_be_cached(app: Application) {
    for (content_type, body, status) in [
        ("application/json", r#"{"openingMessage":"unfinished"#, 400),
        ("text/plain", "Learn FastAPI", 415),
    ] {
        app.post("/api/plans")
            .header("accept", "application/json")
            .header("content-type", content_type)
            .body(body)
            .await
            .assert_status(status)
            .assert_header("cache-control", "no-store");
    }
    app.assert_database_empty("plans").await;
    app.assert_database_empty("plan_messages").await;
}

#[laravel::test]
async fn malformed_and_unknown_plan_ids_return_not_found(app: Application) {
    for id in ["invalid", "0", "9223372036854775807"] {
        app.get(format!("/api/plans/{id}"))
            .await
            .assert_status(404)
            .assert_header("cache-control", "no-store")
            .assert_exact_json(json!({ "message": "Plan not found." }));
    }
}

#[laravel::test]
async fn failed_storage_operations_return_generic_errors(app: Application) -> laravel::Result<()> {
    let url = create_plan_link(&app, "Learn FastAPI").await;
    let expected = json!({ "message": "Plan storage is unavailable." });
    // The harness rolls back this rename in its isolated PostgreSQL test database.
    db::query!("ALTER TABLE plan_messages RENAME TO offline_messages")
        .statement()
        .await?;
    app.post("/api/plans")
        .json(json!({ "openingMessage": "A new plan" }))
        .await
        .assert_status(500)
        .assert_header("cache-control", "no-store")
        .assert_exact_json(&expected);
    app.assert_database_count("plans", 1).await;
    app.get(format!("/api{url}"))
        .await
        .assert_status(500)
        .assert_header("cache-control", "no-store")
        .assert_exact_json(&expected);
    Ok(())
}
