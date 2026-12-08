use std::{sync::LazyLock, time::Duration};

use app::plans::create_plan;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    sync::mpsc,
};

const CORRECTION: &str = "I actually have five years of Python experience.";

static PROVIDER: LazyLock<std::net::TcpListener> =
    LazyLock::new(|| std::net::TcpListener::bind("127.0.0.1:0").expect("bind synthetic Responses fixture"));

fn fixture_app() -> Application {
    let address = format!("http://{}/v1", PROVIDER.local_addr().unwrap());
    app::testing::configure()
        .with_envs([("OPENAI_API_KEY", "fixture-key"), ("OPENAI_BASE_URL", address.as_str())])
        .create()
}

#[derive(Debug, PartialEq, Eq)]
enum Request {
    Tool(&'static str),
    Planner,
    SlowPlanner,
    ToolResult,
    RecoveredResult,
}

fn response(output: Value) -> Value {
    json!({"id":"resp_fixture","object":"response","created_at":1,"status":"completed",
        "model":"gpt-6.2-sol","error":null,"incomplete_details":null,"output":[output]})
}

fn text(value: &str) -> Value {
    response(
        json!({"type":"message","id":"msg_fixture","status":"completed","role":"assistant",
        "content":[{"type":"output_text","text":value,"annotations":[]}]}),
    )
}

fn call(name: &str, args: Value) -> Value {
    response(
        json!({"type":"function_call","id":"fc_fixture","call_id":"call_fixture","status":"completed",
        "name":name,"arguments":args.to_string()}),
    )
}

fn first_profile() -> Value {
    json!({"goal":"Build an API in Python","experience":"Two years building APIs",
        "noPriorSkills":true,"skills":[{"name":"Python","level":"beginner"}]})
}

fn task(key: &str, title: &str, prerequisites: &[&str], retained: Option<&str>) -> Value {
    json!({"key":key,"skill":"Python","title":title,
        "description": if retained.is_some() { "" } else { "Build the exercise and add a focused test that verifies the result." },
        "estimatedMinutes":15,"prerequisiteKeys":prerequisites,"retainedTaskId":retained})
}

fn draft(requirements: bool, exercises: Vec<Value>) -> Value {
    let requirements = requirements.then(|| {
        vec![json!({
            "catalogId":75,"skill":"Python","targetLevel":"intermediate","transferSkills":null,
            "experienceQuote":null,"rationale":"Build and test an API.","remainingOutcome":"Build a tested route."
        })]
    });
    text(&json!({"requirements":requirements,"paceMinutes":15,"exercises":exercises}).to_string())
}

async fn synthetic_responses() -> (mpsc::Sender<(Request, u16, Value)>, tokio::task::JoinHandle<()>) {
    let listener = PROVIDER.try_clone().unwrap();
    listener.set_nonblocking(true).unwrap();
    let listener = TcpListener::from_std(listener).unwrap();
    let (send, mut receive) = mpsc::channel::<(Request, u16, Value)>(4);
    let server = tokio::spawn(async move {
        while let Some((expected, status, reply)) = receive.recv().await {
            let (socket, _) = listener.accept().await.unwrap();
            let mut socket = BufReader::new(socket);
            let mut line = String::new();
            socket.read_line(&mut line).await.unwrap();
            assert!(line.starts_with("POST /v1/responses "));
            let mut length = None;
            loop {
                line.clear();
                socket.read_line(&mut line).await.unwrap();
                if line == "\r\n" {
                    break;
                }
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = Some(value.trim().parse::<usize>().unwrap());
                }
            }
            let mut bytes = vec![0; length.expect("provider request body")];
            socket.read_exact(&mut bytes).await.unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(body["store"], false);
            match expected {
                Request::Tool(name) => {
                    assert_eq!(body["tools"][0]["name"], name);
                    assert_eq!(body["tools"][0]["strict"], true);
                }
                Request::Planner | Request::SlowPlanner => {
                    assert_eq!(body["text"]["format"]["type"], "json_schema");
                    if expected == Request::SlowPlanner {
                        // Exercise a reply that would have exceeded the old 28-second cutoff.
                        tokio::time::sleep(Duration::from_secs(29)).await;
                    }
                }
                Request::ToolResult => {
                    assert!(
                        body["input"].as_array().unwrap().iter().any(|item| {
                            item["type"] == "function_call_output" && item["call_id"] == "call_fixture"
                        })
                    )
                }
                Request::RecoveredResult => {
                    assert!(body["tools"].as_array().is_none_or(Vec::is_empty));
                    assert!(
                        body["instructions"]
                            .as_str()
                            .unwrap()
                            .contains("This turn already saved")
                    );
                }
            }
            let bytes = reply.to_string();
            let response = format!(
                "HTTP/1.1 {status} Fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{bytes}",
                bytes.len()
            );
            socket.get_mut().write_all(response.as_bytes()).await.unwrap();
        }
    });
    (send, server)
}

async fn chat(app: &Application, plan_id: i64, action: Value) -> Value {
    app.post(format!("/api/plans/{plan_id}/chat"))
        .json(action)
        .await
        .assert_ok()
        .json()
}

#[laravel::test(app = fixture_app)]
async fn coaching_applies_changes_and_recovers_after_a_committed_tool(app: Application) -> laravel::Result<()> {
    let (provider, server) = synthetic_responses().await;
    let plan_id = create_plan("I want to build an API in Python.").await?;

    provider
        .send((
            Request::Tool("generate_learning_path"),
            200,
            text("What programming experience do you have?"),
        ))
        .await
        .unwrap();
    let question = chat(&app, plan_id, json!({"action":"start","turn":1})).await;
    assert_eq!(question["chat"]["status"], "idle");
    assert!(question["profile"].is_null());

    for (request, reply) in [
        (
            Request::Tool("generate_learning_path"),
            call("generate_learning_path", first_profile()),
        ),
        (
            Request::Planner,
            draft(
                true,
                vec![
                    task("routes", "Write a route", &["setup"], None),
                    task("setup", "Create a small app", &[], None),
                ],
            ),
        ),
        (Request::ToolResult, text("Your path is ready. Happy learning!")),
    ] {
        provider.send((request, 200, reply)).await.unwrap();
    }
    let first = chat(
        &app,
        plan_id,
        json!({"action":"message","turn":1,
        "message":"I have two years building APIs and I am a beginner at Python."}),
    )
    .await;
    assert_eq!(first["profile"]["version"], 1);
    assert_eq!(first["profile"]["noPriorSkills"], false);
    assert_eq!(first["profile"]["skills"][0]["name"], "Python");
    assert!(first.get("analysis").is_none());
    assert_eq!(first["path"]["revision"], 1);
    assert_eq!(first["path"]["tasks"][0]["title"], "Create a small app");
    assert_eq!(
        first["path"]["tasks"][0]["description"],
        "Build the exercise and add a focused test that verifies the result."
    );
    let first_id = first["path"]["tasks"][0]["id"].as_str().unwrap();
    app.put(format!("/api/plans/{plan_id}/path/progress"))
        .json(json!({"taskId":first_id}))
        .await
        .assert_ok();

    provider
        .send((
            Request::Tool("update_learning_path"),
            200,
            text("The first task covers setting up your API."),
        ))
        .await
        .unwrap();
    let explanation = chat(
        &app,
        plan_id,
        json!({"action":"message","turn":2,"message":"Why did you choose the first exercise?"}),
    )
    .await;
    assert_eq!(explanation["path"]["revision"], 1);

    let failure = json!({"error":{"message":"Synthetic authentication failure","type":"invalid_request_error"}});
    let change = json!({"changes":{"goal":null,"experience":"Five years of Python experience.",
        "skills":[],"evidenceQuote":CORRECTION},"reassessRequirements":false});
    for (request, status, reply) in [
        (
            Request::Tool("update_learning_path"),
            200,
            call("update_learning_path", change),
        ),
        (
            Request::SlowPlanner,
            200,
            draft(
                true,
                vec![
                    task("setup", "", &[], Some(first_id)),
                    task("test", "Test the route", &["setup"], None),
                ],
            ),
        ),
        (Request::ToolResult, 401, failure.clone()),
    ] {
        provider.send((request, status, reply)).await.unwrap();
    }
    let committed = chat(&app, plan_id, json!({"action":"message","turn":3,"message":CORRECTION})).await;
    assert_eq!(committed["chat"]["status"], "failed");
    assert_eq!(committed["profile"]["version"], 2);
    assert!(committed.get("analysis").is_none());
    let analysis_version = db::query!("SELECT profile_version FROM plan_gap_analyses WHERE plan_id = {plan_id}")
        .scalar::<i32>()
        .await?;
    assert_eq!(analysis_version, Some(2));
    assert_eq!(committed["path"]["revision"], 2);
    assert_eq!(committed["path"]["tasks"][0]["id"], first_id);
    assert_eq!(committed["path"]["tasks"][0]["status"], "completed");

    provider
        .send((Request::RecoveredResult, 200, text("All set! Your changes are saved.")))
        .await
        .unwrap();
    let recovered = chat(&app, plan_id, json!({"action":"retry","turn":4})).await;
    assert_eq!(recovered["chat"]["status"], "idle");
    assert_eq!(recovered["path"], committed["path"]);
    app.assert_database_count("plan_learning_tasks", 2).await;

    for (request, reply) in [
        (
            Request::Tool("update_learning_path"),
            call(
                "update_learning_path",
                json!({"changes":null,"reassessRequirements":false}),
            ),
        ),
        (
            Request::Planner,
            draft(false, vec![task("cycle", "Create a cycle", &["cycle"], None)]),
        ),
    ] {
        provider.send((request, 200, reply)).await.unwrap();
    }
    let failed = chat(
        &app,
        plan_id,
        json!({"action":"message","turn":4,"message":"Change my pace to ten minutes."}),
    )
    .await;
    assert_eq!(failed["chat"]["status"], "failed");
    assert_eq!(failed["profile"], recovered["profile"]);
    assert_eq!(failed["path"], recovered["path"]);

    provider
        .send((Request::Tool("update_learning_path"), 401, failure))
        .await
        .unwrap();
    let unavailable = chat(&app, plan_id, json!({"action":"retry","turn":5})).await;
    assert_eq!(unavailable["chat"]["status"], "failed");
    assert_eq!(unavailable["path"], recovered["path"]);

    let plan_id = create_plan("I already build Python APIs at an advanced level. Assess that as my goal.").await?;
    let covered_requirement = json!({"catalogId":75,"skill":"Python","targetLevel":"intermediate",
        "transferSkills":null,"experienceQuote":null,"rationale":"Requires existing Python API skills.",
        "remainingOutcome":"Build a tested route."});
    let covered_proposal = json!({"requirements":[covered_requirement],"paceMinutes":null,"exercises":[]});
    for (request, reply) in [
        (
            Request::Tool("generate_learning_path"),
            call(
                "generate_learning_path",
                json!({
                    "goal":"Assess basic Python API skills","experience":"Already builds Python APIs",
                    "noPriorSkills":false,"skills":[{"name":"Python","level":"advanced"}]
                }),
            ),
        ),
        (Request::Planner, text(&covered_proposal.to_string())),
        (Request::ToolResult, text("Your current skills cover the goal.")),
    ] {
        provider.send((request, 200, reply)).await.unwrap();
    }
    let covered = chat(&app, plan_id, json!({"action":"start","turn":1})).await;
    assert_eq!(covered["chat"]["status"], "idle");
    assert!(covered.get("analysis").is_none());
    assert_eq!(covered["path"]["tasks"], json!([]));
    assert_eq!(covered["path"]["nextTaskId"], Value::Null);
    drop(provider);
    tokio::time::timeout(std::time::Duration::from_secs(2), server)
        .await
        .expect("all scripted provider requests were used")
        .unwrap();
    Ok(())
}
