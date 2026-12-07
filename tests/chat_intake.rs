use laravel::{db, http::client, testing::prelude::*};
use serde_json::Value;

const CURRENT: &str = "/api/plans/current";
const INTAKE: &str = "/api/plans/current/intake";
const PROFILE: &str = "/api/plans/current/profile";
const RESPONSES: &str = "api.openai.com/v1/responses";

fn with_openai_fixture() -> Application {
    app::testing::configure()
        .with_envs([("OPENAI_API_KEY", "fixture-key"), ("OPENAI_MODEL", "gpt-6.2-sol")])
        .create()
}

async fn open_chat(app: &Application, opening: &str) -> String {
    let response = app
        .post("/api/plans")
        .json(json!({ "openingMessage": opening, "startIntake": true }))
        .await;
    assert_eq!(response.status().as_u16(), 201);
    let body = response.json();
    let token = body["planUrl"]
        .as_str()
        .and_then(|url| url.strip_prefix("/plans/view#"))
        .expect("saved plan link");
    format!("Bearer {token}")
}

fn completion(text: &str) -> client::FakeResponse {
    client::response().json(json!({
        "status": "completed",
        "output": [
            {"type": "reasoning", "summary": []},
            {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": text}]}
        ]
    }))
}

fn profile_draft(goal: &str, experience: Option<&str>, proceeds: bool, skills: Value) -> String {
    json!({
        "kind": "draft",
        "question": null,
        "draft": {
            "goal": goal,
            "experience": experience,
            "proceedsWithUnknowns": proceeds,
            "noPriorSkills": false,
            "skills": skills
        }
    })
    .to_string()
}

#[laravel::test(app = with_openai_fixture)]
async fn saved_chat_asks_then_retries_without_duplicating_the_learner_turn(app: Application) {
    let opening = "I want to get better at backend development.";
    let answer = "I want a FastAPI book API. I've built Laravel REST APIs for three years, intermediate in both. I'm new to Python.";
    let question = "What would you like to build?";
    let draft = profile_draft(
        "Build a FastAPI book API",
        Some("Three years building REST APIs with Laravel"),
        false,
        json!([
            {"name": "rest api", "level": "intermediate", "source": "stated"},
            {"name": "Laravel", "level": "intermediate", "source": "stated"},
            {"name": "Python", "level": "beginner", "source": "stated"},
        ]),
    );
    let replies = client::sequence()
        .push(completion(
            &json!({"kind": "question", "question": question, "draft": null}).to_string(),
        ))
        .push(completion("{invalid"))
        .push(completion(&draft));
    let http = client::fake().with(RESPONSES, replies).prevent_stray_requests();
    let auth = open_chat(&app, opening).await;
    let independent = open_chat(&app, "I want to build a Gleam CLI").await;
    let plan = app.get(CURRENT).header("Authorization", &auth).await.assert_ok().json();
    assert_eq!(plan["intake"], json!({"status": "ready", "turn": 1, "draft": null}));

    let first = app
        .post(INTAKE)
        .header("Authorization", &auth)
        .json(json!({"action": "start", "turn": 1}))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .json();
    assert_eq!(first["intake"]["status"], "question");
    assert_eq!(first["messages"][1], json!({"role": "assistant", "body": question}));
    app.post(INTAKE)
        .header("Authorization", &auth)
        .json(json!({"action": "start", "turn": 1}))
        .await
        .assert_status(409);

    let reply = json!({"action": "answer", "turn": 1, "message": answer});
    let failed = app
        .post(INTAKE)
        .header("Authorization", &auth)
        .json(&reply)
        .await
        .assert_ok()
        .json();
    assert_eq!(failed["intake"], json!({"status": "failed", "turn": 2, "draft": null}));
    assert_eq!(failed["messages"].as_array().unwrap().len(), 3);
    assert_eq!(failed["messages"][2], json!({"role": "learner", "body": answer}));
    assert_eq!(failed["profile"], Value::Null);
    app.post(INTAKE)
        .header("Authorization", &auth)
        .json(reply)
        .await
        .assert_status(409);

    let retry = json!({"action": "retry", "turn": 2});
    let recovered = app
        .post(INTAKE)
        .header("Authorization", &auth)
        .json(&retry)
        .await
        .assert_ok()
        .json();
    app.post(INTAKE)
        .header("Authorization", &auth)
        .json(retry)
        .await
        .assert_status(409);
    assert_eq!(recovered["intake"]["status"], "draft");
    assert_eq!(recovered["intake"]["draft"]["goal"], "Build a FastAPI book API");
    assert_eq!(
        recovered["intake"]["draft"]["skills"][0],
        json!({
            "catalogId": 377, "name": "REST API", "level": "intermediate", "source": "stated"
        })
    );
    assert_eq!(recovered["messages"].as_array().unwrap().len(), 4);
    app.get(CURRENT)
        .header("Authorization", &auth)
        .await
        .assert_ok()
        .assert_exact_json(&recovered);
    let untouched = app
        .get(CURRENT)
        .header("Authorization", &independent)
        .await
        .assert_ok()
        .json();
    assert_eq!(
        untouched["messages"],
        json!([{"role": "learner", "body": "I want to build a Gleam CLI"}])
    );

    http.assert_sent_count(3);
    let sent = http.sent();
    assert_eq!(sent[0].data()["model"], "gpt-6.2-sol");
    assert_eq!(sent[0].data()["store"], false);
    assert_eq!(sent[0].data()["text"]["format"]["strict"], true);
    assert_eq!(sent[0].data()["input"], json!([{"role": "user", "content": opening}]));
    assert_eq!(
        sent[1].data()["input"],
        json!([
            {"role": "user", "content": opening}, {"role": "assistant", "content": question}, {"role": "user", "content": answer}
        ])
    );
    assert_eq!(sent[1].data()["input"], sent[2].data()["input"]);

    let mut edits = recovered["intake"]["draft"].clone();
    edits["goal"] = json!("Build a FastAPI API for a library");
    edits["expectedVersion"] = Value::Null;
    let saved = app
        .put(PROFILE)
        .header("Authorization", &auth)
        .json(&edits)
        .await
        .assert_ok()
        .json();
    let confirmed = app.get(CURRENT).header("Authorization", &auth).await.assert_ok().json();
    assert_eq!(confirmed["profile"], saved["profile"]);
    assert_eq!(confirmed["profile"]["goal"], edits["goal"]);
    assert_eq!(confirmed["messages"], recovered["messages"]);
    assert!(confirmed.get("intake").is_none());
}

#[laravel::test(app = with_openai_fixture)]
async fn opt_out_keeps_unknowns_and_distinguishes_assumed_levels(app: Application) {
    let invalid = profile_draft("Build a Gleam CLI", None, false, json!([]));
    let unknown = profile_draft("Build a Gleam CLI", None, true, json!([]));
    let assumed = profile_draft(
        "Build a Gleam CLI",
        None,
        true,
        json!([
            {"name": "Gleam", "level": "beginner", "source": "assumed"}
        ]),
    );
    let http = client::fake()
        .with(
            RESPONSES,
            client::sequence()
                .push(completion(&invalid))
                .push(completion(&unknown))
                .push(completion(&assumed)),
        )
        .prevent_stray_requests();
    let auth = open_chat(
        &app,
        "Build a Gleam CLI. Continue without my experience or current skills.",
    )
    .await;
    let failed = app
        .post(INTAKE)
        .header("Authorization", &auth)
        .json(json!({"action": "start", "turn": 1}))
        .await
        .assert_ok()
        .json();
    assert_eq!(failed["intake"]["status"], "failed");
    let result = app
        .post(INTAKE)
        .header("Authorization", &auth)
        .json(json!({"action": "retry", "turn": 1}))
        .await
        .assert_ok()
        .json();
    let mut draft = result["intake"]["draft"].clone();
    assert_eq!(draft["experience"], Value::Null);
    assert_eq!(draft["priorSkillsUnknown"], true);
    assert_eq!(draft["noPriorSkills"], false);
    draft["expectedVersion"] = Value::Null;
    app.put(PROFILE)
        .header("Authorization", &auth)
        .json(draft)
        .await
        .assert_ok();
    let saved = app.get(CURRENT).header("Authorization", &auth).await.assert_ok().json();
    assert_eq!(saved["profile"]["priorSkillsUnknown"], true);
    assert_eq!(saved["profile"]["noPriorSkills"], false);

    let auth = open_chat(
        &app,
        "Build a Gleam CLI. I've used Gleam but prefer to skip the details.",
    )
    .await;
    let result = app
        .post(INTAKE)
        .header("Authorization", &auth)
        .json(json!({"action": "start", "turn": 1}))
        .await
        .assert_ok()
        .json();
    assert_eq!(
        result["intake"]["draft"]["skills"][0],
        json!({
            "catalogId": null, "name": "Gleam", "level": "beginner", "source": "assumed"
        })
    );
    http.assert_sent_count(3);
}

#[laravel::test(app = with_openai_fixture)]
async fn an_interrupted_turn_can_be_retried_after_its_claim_expires(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(RESPONSES, client::failed_connection())
        .prevent_stray_requests();
    let auth = open_chat(&app, "Build a Gleam CLI").await;
    let retry = json!({"action": "retry", "turn": 1});
    app.post(INTAKE).json(&retry).await.assert_status(404);
    db::query!("UPDATE plan_intakes SET status = 'working', attempt = 1, claimed_until = clock_timestamp() + INTERVAL '1 minute'")
        .statement().await?;
    app.post(INTAKE)
        .header("Authorization", &auth)
        .json(&retry)
        .await
        .assert_status(409);
    http.assert_nothing_sent();
    db::query!("UPDATE plan_intakes SET claimed_until = clock_timestamp() - INTERVAL '1 minute'")
        .statement()
        .await?;
    let expired = app.get(CURRENT).header("Authorization", &auth).await.assert_ok().json();
    assert_eq!(expired["intake"]["status"], "failed");
    let failed = app
        .post(INTAKE)
        .header("Authorization", &auth)
        .json(&retry)
        .await
        .assert_ok()
        .json();
    assert_eq!(failed["intake"]["status"], "failed");
    assert_eq!(failed["messages"], expired["messages"]);
    http.assert_sent_count(1);
    Ok(())
}
