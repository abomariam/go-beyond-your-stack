use app::plans::create_plan;
use laravel::{db, testing::prelude::*};
use serde_json::Value;

const CURRENT: &str = "/api/plans/current";
const PROFILE: &str = "/api/plans/current/profile";

fn empty_profile() -> Value {
    json!({
        "expectedVersion": null,
        "goal": "Build a Gleam CLI",
        "experience": "  ",
        "noPriorSkills": true,
        "skills": []
    })
}

#[laravel::test]
async fn bearer_clients_confirm_normalized_profiles_and_protect_newer_edits(app: Application) -> laravel::Result<()> {
    let api = format!("Bearer {}", create_plan("Learn FastAPI").await?);
    let cli = format!("Bearer {}", create_plan("Build a CLI").await?);
    let api_messages = json!([{"role": "learner", "body": "Learn FastAPI"}]);
    app.get(CURRENT)
        .header("Authorization", &api)
        .await
        .assert_ok()
        .assert_exact_json(json!({"messages": api_messages, "profile": null}));

    let mut input = json!({
        "expectedVersion": null,
        "goal": "  Build a FastAPI API.\n  Start with books. ",
        "experience": " Three years building APIs. ",
        "noPriorSkills": false,
        "skills": [
            {"name": "rest api", "level": "intermediate"},
            {"catalogId": 4, "name": "Laravel", "level": "intermediate"},
            {"name": "SQL", "level": "intermediate"},
            {"name": "PostgreSQL", "level": "advanced"},
            {"name": "  Gleam  ", "level": "beginner"}
        ]
    });
    let mut profile = json!({
        "version": 1,
        "goal": "Build a FastAPI API.\n  Start with books.",
        "experience": "Three years building APIs.",
        "noPriorSkills": false,
        "skills": [
            {"catalogId": 377, "name": "REST API", "level": "intermediate"},
            {"catalogId": 4, "name": "Laravel", "level": "intermediate"},
            {"catalogId": 92, "name": "SQL", "level": "intermediate"},
            {"catalogId": 14, "name": "PostgreSQL", "level": "advanced"},
            {"catalogId": null, "name": "Gleam", "level": "beginner"}
        ]
    });
    app.put(PROFILE)
        .header("Authorization", &api)
        .json(&input)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_exact_json(json!({ "profile": profile }));
    app.get(CURRENT)
        .header("Authorization", &api)
        .await
        .assert_ok()
        .assert_exact_json(json!({ "messages": api_messages, "profile": profile }));
    app.put(PROFILE)
        .header("Authorization", &api)
        .json(&input)
        .await
        .assert_status(409)
        .assert_header("cache-control", "no-store");

    let cli_profile = json!({
        "version": 1, "goal": "Build a Gleam CLI", "experience": null, "noPriorSkills": true, "skills": []
    });
    app.put(PROFILE)
        .header("Authorization", &cli)
        .json(empty_profile())
        .await
        .assert_ok()
        .assert_exact_json(json!({ "profile": cli_profile }));

    input["expectedVersion"] = json!(1);
    input["skills"][0]["level"] = json!("advanced");
    profile["version"] = json!(2);
    profile["skills"][0]["level"] = json!("advanced");
    app.put(PROFILE)
        .header("Authorization", &api)
        .json(&input)
        .await
        .assert_ok()
        .assert_exact_json(json!({ "profile": profile }));
    input["goal"] = json!("Stale edit");
    app.put(PROFILE)
        .header("Authorization", &api)
        .json(&input)
        .await
        .assert_status(409);
    app.get(CURRENT)
        .header("Authorization", &api)
        .await
        .assert_ok()
        .assert_exact_json(json!({ "messages": api_messages, "profile": profile }));
    app.get(CURRENT)
        .header("Authorization", &cli)
        .await
        .assert_ok()
        .assert_exact_json(json!({ "messages": [{"role": "learner", "body": "Build a CLI"}], "profile": cli_profile }));
    Ok(())
}

#[laravel::test]
async fn invalid_edits_return_field_errors_and_preserve_the_confirmed_profile(app: Application) -> laravel::Result<()> {
    let bearer = format!("Bearer {}", create_plan("Build a CLI").await?);
    app.put(PROFILE)
        .header("Authorization", &bearer)
        .json(empty_profile())
        .await
        .assert_ok();
    let expected = json!({
        "messages": [{"role": "learner", "body": "Build a CLI"}],
        "profile": {"version": 1, "goal": "Build a Gleam CLI", "experience": null, "noPriorSkills": true, "skills": []}
    });
    let row = json!({"name": "SQL", "level": "intermediate"});

    for (field, value, error_key) in [
        ("goal", Value::Null, "goal"),
        ("goal", json!(" \n "), "goal"),
        ("experience", json!("Invalid\0text"), "experience"),
        ("expectedVersion", json!(0), "expectedVersion"),
        ("expectedVersion", json!(2_147_483_648_i64), "expectedVersion"),
        ("noPriorSkills", json!(false), "skills"),
        ("skills", json!([row]), "skills"),
    ] {
        let mut invalid = empty_profile();
        invalid["expectedVersion"] = json!(1);
        invalid[field] = value;
        let response = app.put(PROFILE).header("Authorization", &bearer).json(invalid).await;
        response.assert_status(422).assert_header("cache-control", "no-store");
        let body: Value = serde_json::from_str(&response.text()).expect("validation response");
        assert!(body["errors"][error_key].is_string());
        app.get(CURRENT)
            .header("Authorization", &bearer)
            .await
            .assert_exact_json(&expected);
    }

    for (rows, error_key) in [
        (
            json!([{"catalogId": 4, "name": "SQL", "level": "intermediate"}]),
            "skills.0.catalogId",
        ),
        (
            json!([{"catalogId": 99999, "name": "SQL", "level": "intermediate"}]),
            "skills.0.catalogId",
        ),
        (json!([{"name": "SQL", "level": "expert"}]), "skills.0.level"),
        (
            json!([row, {"catalogId": 92, "name": "sql", "level": "advanced"}]),
            "skills.1.name",
        ),
        (
            json!([{"name": "Gleam", "level": "beginner"}, {"name": " gleam ", "level": "beginner"}]),
            "skills.1.name",
        ),
    ] {
        let mut invalid = empty_profile();
        invalid["expectedVersion"] = json!(1);
        invalid["noPriorSkills"] = json!(false);
        invalid["skills"] = rows;
        let response = app.put(PROFILE).header("Authorization", &bearer).json(invalid).await;
        response.assert_status(422).assert_header("cache-control", "no-store");
        let body: Value = serde_json::from_str(&response.text()).expect("validation response");
        assert!(body["errors"][error_key].is_string());
        app.get(CURRENT)
            .header("Authorization", &bearer)
            .await
            .assert_exact_json(&expected);
    }

    for field in ["goal", "expectedVersion"] {
        let mut invalid = empty_profile();
        invalid["expectedVersion"] = json!(1);
        invalid.as_object_mut().unwrap().remove(field);
        app.put(PROFILE)
            .header("Authorization", &bearer)
            .json(invalid)
            .await
            .assert_status(422);
        app.get(CURRENT)
            .header("Authorization", &bearer)
            .await
            .assert_exact_json(&expected);
    }
    Ok(())
}

#[laravel::test]
async fn profile_api_keeps_credentials_and_storage_failures_generic(app: Application) -> laravel::Result<()> {
    let valid = format!("Bearer {}", create_plan("Learn FastAPI").await?);
    let unknown = format!("Bearer {}", laravel::str::random(43));
    for header in [
        None,
        Some("Basic invalid"),
        Some("Bearer short"),
        Some(unknown.as_str()),
    ] {
        let mut request = app.put(PROFILE);
        if let Some(header) = header {
            request = request.header("Authorization", header);
        }
        request
            .json(empty_profile())
            .await
            .assert_status(404)
            .assert_header("cache-control", "no-store")
            .assert_exact_json(json!({ "message": "Plan not found." }));
    }
    for (content_type, status) in [("application/json", 400), ("text/plain", 415)] {
        app.put(PROFILE)
            .header("Authorization", &valid)
            .header("Accept", "application/json")
            .header("Content-Type", content_type)
            .body("{")
            .await
            .assert_status(status)
            .assert_header("cache-control", "no-store");
    }

    db::query!("ALTER TABLE plan_profiles RENAME TO offline_profiles")
        .statement()
        .await?;
    let body = json!({ "message": "Plan storage is unavailable." });
    app.get(CURRENT)
        .header("Authorization", &valid)
        .await
        .assert_status(500)
        .assert_header("cache-control", "no-store")
        .assert_exact_json(&body);
    app.put(PROFILE)
        .header("Authorization", &valid)
        .json(empty_profile())
        .await
        .assert_status(500)
        .assert_header("cache-control", "no-store")
        .assert_exact_json(&body);
    Ok(())
}
