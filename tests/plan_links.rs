use laravel::db;
use laravel::testing::prelude::*;

const CURRENT: &str = "/api/plans/current";

#[laravel::test]
async fn plan_pages_open_without_credentials(app: Application) {
    for (path, component) in [("/plans/new", "NewPlan"), ("/plans/view", "SavedPlan")] {
        let page = app
            .get(path)
            .header("X-Inertia", "true")
            .await
            .assert_ok()
            .assert_inertia();
        page.component(component);
        if component == "SavedPlan" {
            let catalog = page
                .prop("skillCatalog")
                .and_then(serde_json::Value::as_array)
                .expect("skill catalog");
            assert!(catalog.contains(&json!({ "id": 377, "name": "REST API" })));
            assert!(page.prop("profile").is_none());
        }
    }
}

async fn issue_token(app: &Application, opening_message: &str) -> String {
    let response = app
        .post("/api/plans")
        .json(json!({ "openingMessage": opening_message }))
        .await;
    // Keep the credential out of assertion diagnostics, even if the response shape changes.
    assert_eq!(response.status().as_u16(), 201);
    assert_eq!(response.header("cache-control"), Some("no-store"));
    let body: serde_json::Value = serde_json::from_str(&response.text()).expect("JSON create response");
    assert_eq!(body.as_object().expect("response object").len(), 1);
    let token = body["planUrl"]
        .as_str()
        .and_then(|url| url.strip_prefix("/plans/view#"))
        .expect("relative plan link");
    assert_eq!(token.len(), 43);
    assert!(token.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    token.to_owned()
}

#[laravel::test]
async fn bearer_links_reopen_independent_conversations_without_a_session(app: Application) {
    let fastapi = issue_token(&app, "  Learn FastAPI\n  with Python  ").await;
    let cli = issue_token(&app, "Build a CLI").await;
    assert!(fastapi != cli);

    for (token, body) in [
        (&fastapi, "Learn FastAPI\n  with Python"),
        (&cli, "Build a CLI"),
        (&fastapi, "Learn FastAPI\n  with Python"),
    ] {
        app.get(CURRENT)
            .header("Authorization", format!("Bearer {token}"))
            .await
            .assert_ok()
            .assert_header("cache-control", "no-store")
            .assert_exact_json(json!({ "messages": [{ "role": "learner", "body": body }], "profile": null }));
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
async fn goal_summary_returns_the_saved_creation_time_to_the_bearer(app: Application) -> laravel::Result<()> {
    let token = issue_token(&app, "Build a CLI").await;
    db::query!("UPDATE plans SET created_at = '2026-01-01 00:00:00'")
        .statement()
        .await?;
    let endpoint = "/api/plans/current/summary";
    app.get(endpoint)
        .await
        .assert_status(404)
        .assert_header("cache-control", "no-store");
    app.get(endpoint)
        .header("Authorization", format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_exact_json(json!({
            "goal": { "title": "Build a CLI", "createdAt": 1767225600000_i64, "hasProfile": false },
            "path": null
        }));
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
async fn missing_malformed_and_unissued_credentials_share_one_response(app: Application) {
    let issued = issue_token(&app, "Build a CLI").await;
    for credential in [
        None,
        Some(format!("Basic {issued}")),
        Some("Bearer incomplete".to_owned()),
        Some(format!("Bearer {}", laravel::str::random(43))),
    ] {
        let mut request = app.get(CURRENT);
        if let Some(header) = credential {
            request = request.header("Authorization", header);
        }
        request
            .await
            .assert_status(404)
            .assert_header("cache-control", "no-store")
            .assert_exact_json(json!({ "message": "Plan not found." }));
    }
    app.assert_database_count("plans", 1).await;
    app.assert_database_count("plan_messages", 1).await;
}

#[laravel::test]
async fn failed_storage_operations_return_generic_errors(app: Application) -> laravel::Result<()> {
    let token = issue_token(&app, "Learn FastAPI").await;
    let expected = json!({ "message": "Plan storage is unavailable." });
    app.post("/api/plans")
        .json(json!({ "openingMessage": "Invalid\0message" }))
        .await
        .assert_status(500)
        .assert_header("cache-control", "no-store")
        .assert_exact_json(&expected);
    app.assert_database_count("plans", 1).await;
    app.assert_database_count("plan_messages", 1).await;

    // The harness rolls back this rename in its isolated PostgreSQL test database.
    db::query!("ALTER TABLE plan_messages RENAME TO offline_messages")
        .statement()
        .await?;
    app.get(CURRENT)
        .header("Authorization", format!("Bearer {token}"))
        .await
        .assert_status(500)
        .assert_header("cache-control", "no-store")
        .assert_exact_json(&expected);
    Ok(())
}
