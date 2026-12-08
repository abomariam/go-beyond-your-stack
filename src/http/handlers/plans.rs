use laravel::http::{HeaderMap, Json, StatusCode, header};
use laravel::inertia::{self, Page, props};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    coaching, learning_paths,
    plans::{create_plan, load_goal_details, lock_plan, resolve_plan_id},
};
use laravel::db;

pub(super) type PlanResponse = (StatusCode, Json<Value>);

pub async fn new_plan() -> Page {
    inertia::render("NewPlan", props! {})
}

pub async fn view() -> Page {
    inertia::render("SavedPlan", props! {})
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Opening {
    opening_message: String,
}

pub async fn store(Json(input): Json<Value>) -> PlanResponse {
    let input = serde_json::from_value::<Opening>(input).ok();
    let opening = input.as_ref().map(|input| input.opening_message.trim());
    let Some(opening_message) = opening.filter(|message| !message.is_empty() && !message.contains('\0')) else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "errors": { "openingMessage": "Enter a goal to start your plan." } })),
        );
    };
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
    current_data(plan_id, StatusCode::OK).await
}

pub async fn summary(headers: HeaderMap) -> PlanResponse {
    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let data = db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let goal = load_goal_details(tx, plan_id).await?;
        let path = learning_paths::load(tx, plan_id).await?.map(|path| path.into_summary());
        Ok(json!({ "goal": goal, "path": path }))
    })
    .await;
    match data {
        Ok(data) => (StatusCode::OK, Json(data)),
        Err(_) => storage_error(),
    }
}

pub async fn submit_chat(headers: HeaderMap, Json(input): Json<Value>) -> PlanResponse {
    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let Some(action) = serde_json::from_value::<coaching::Action>(input)
        .ok()
        .filter(coaching::Action::valid)
    else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": "Enter a valid message or retry the last message." })),
        );
    };
    let status = match coaching::submit(plan_id, action).await {
        Ok(true) => StatusCode::OK,
        Ok(false) => StatusCode::CONFLICT,
        Err(_) => return storage_error(),
    };
    current_data(plan_id, status).await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProgressInput {
    task_id: String,
}

pub async fn save_progress(headers: HeaderMap, Json(input): Json<Value>) -> PlanResponse {
    use learning_paths::CompletionResult;

    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let input = serde_json::from_value::<ProgressInput>(input).ok();
    let Some(task_id) = input.and_then(|input| positive_id(&input.task_id)) else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": "Choose a saved exercise." })),
        );
    };
    let reason = match learning_paths::complete(plan_id, task_id).await {
        Ok(CompletionResult::Saved) => return current_data(plan_id, StatusCode::OK).await,
        Ok(CompletionResult::Missing) => {
            return (StatusCode::NOT_FOUND, Json(json!({"message": "Exercise not found."})));
        }
        Ok(CompletionResult::Blocked) => "Finish the prerequisite exercises first.",
        Err(_) => return storage_error(),
    };
    let (status, Json(mut data)) = current_data(plan_id, StatusCode::CONFLICT).await;
    if status == StatusCode::CONFLICT {
        data["progressError"] = json!(reason);
    }
    (status, Json(data))
}

fn positive_id(value: &str) -> Option<i64> {
    value
        .parse::<i64>()
        .ok()
        .filter(|id| *id > 0 && value.bytes().all(|byte| byte.is_ascii_digit()))
}

async fn current_data(plan_id: i64, status: StatusCode) -> PlanResponse {
    match coaching::workspace(plan_id).await {
        Ok(data) => (status, Json(json!(data))),
        Err(_) => storage_error(),
    }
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
