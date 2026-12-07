use laravel::http::{HeaderMap, Json, StatusCode, header};
use laravel::inertia::{self, Page, props};
use serde_json::{Value, json};

use crate::plans::{create_plan, load_plan_messages, resolve_plan_id};
use crate::profiles::load_profile;
use crate::skill_catalog;

pub(super) type PlanResponse = (StatusCode, Json<Value>);

pub async fn new_plan() -> Page {
    inertia::render("NewPlan", props! {})
}

pub async fn view() -> Page {
    inertia::render("SavedPlan", props! { skillCatalog => skill_catalog::skills() })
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

pub async fn current(headers: HeaderMap) -> PlanResponse {
    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let Ok(messages) = load_plan_messages(plan_id).await else {
        return storage_error();
    };
    let Ok(profile) = load_profile(plan_id).await else {
        return storage_error();
    };
    (
        StatusCode::OK,
        Json(json!({ "messages": messages, "profile": profile })),
    )
}

pub(super) async fn current_plan_id(headers: &HeaderMap) -> Result<i64, PlanResponse> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, token)| token.trim_start());
    match resolve_plan_id(token.unwrap_or_default()).await {
        Ok(Some(plan_id)) => Ok(plan_id),
        Ok(None) => Err((StatusCode::NOT_FOUND, Json(json!({ "message": "Plan not found." })))),
        Err(_) => Err(storage_error()),
    }
}

pub(super) fn storage_error() -> PlanResponse {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "message": "Plan storage is unavailable." })),
    )
}
