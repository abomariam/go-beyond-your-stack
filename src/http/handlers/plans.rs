use laravel::http::{Json, Request, StatusCode};
use laravel::inertia::{self, Page, props};
use serde_json::{Value, json};

use crate::plans::{create_plan, load_messages};

pub async fn new_plan() -> Page {
    inertia::render("NewPlan", props! {})
}

pub async fn view() -> Page {
    inertia::render("SavedPlan", props! {})
}

pub async fn store(Json(input): Json<Value>) -> (StatusCode, Json<Value>) {
    let opening_message = input.get("openingMessage").and_then(Value::as_str).unwrap_or("").trim();
    if opening_message.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "errors": { "openingMessage": "Enter a goal to start your plan." } })),
        );
    }

    match create_plan(opening_message).await {
        Ok(token) => (
            StatusCode::CREATED,
            Json(json!({ "planUrl": format!("/plans/view#{token}") })),
        ),
        Err(_) => storage_error(),
    }
}

pub async fn current(request: Request) -> (StatusCode, Json<Value>) {
    let token = request.bearer_token().unwrap_or_default();
    match load_messages(token).await {
        Ok(Some(messages)) => (StatusCode::OK, Json(json!({ "messages": messages }))),
        Ok(None) => (StatusCode::NOT_FOUND, Json(json!({ "message": "Plan not found." }))),
        Err(_) => storage_error(),
    }
}

fn storage_error() -> (StatusCode, Json<Value>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "message": "Plan storage is unavailable." })),
    )
}
