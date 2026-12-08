use laravel::http::{HeaderMap, Json, StatusCode, header};
use laravel::inertia::{self, Page, props};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::profiles::load_profile;
use crate::skill_catalog;
use crate::{
    gaps, intake, learning_paths,
    plans::{create_plan_with_intake, load_goal_details, load_plan_messages, resolve_plan_id},
};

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

    let start_intake = input.get("startIntake").and_then(Value::as_bool).unwrap_or(false);
    match create_plan_with_intake(opening_message, start_intake).await {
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
    let Ok(goal) = load_goal_details(plan_id).await else {
        return storage_error();
    };
    match learning_paths::load(plan_id).await {
        Ok(path) => (
            StatusCode::OK,
            Json(json!({ "goal": goal, "path": path.map(|path| path.into_summary()) })),
        ),
        Err(_) => storage_error(),
    }
}

pub async fn submit_intake(headers: HeaderMap, Json(input): Json<Value>) -> PlanResponse {
    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let action = serde_json::from_value::<intake::Action>(input)
        .ok()
        .filter(intake::Action::valid);
    let Some(action) = action else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": "Enter a valid reply or retry the latest message." })),
        );
    };
    let status = match intake::submit(plan_id, action).await {
        Ok(true) => StatusCode::OK,
        Ok(false) => StatusCode::CONFLICT,
        Err(_) => return storage_error(),
    };
    current_data(plan_id, status).await
}

pub async fn submit_chat(headers: HeaderMap, Json(input): Json<Value>) -> PlanResponse {
    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let Some(action) = serde_json::from_value::<gaps::Action>(input)
        .ok()
        .filter(gaps::Action::valid)
    else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": "Enter a valid message or retry the last message." })),
        );
    };
    let status = match gaps::submit(plan_id, action).await {
        Ok(true) => StatusCode::OK,
        Ok(false) => StatusCode::CONFLICT,
        Err(_) => return storage_error(),
    };
    current_data(plan_id, status).await
}

pub async fn retry_path(headers: HeaderMap) -> PlanResponse {
    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let status = match learning_paths::generate(plan_id, learning_paths::Trigger::Retry).await {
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
    outcome: learning_paths::Outcome,
}

pub async fn save_progress(headers: HeaderMap, Json(input): Json<Value>) -> PlanResponse {
    use learning_paths::OutcomeResult;

    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let input = serde_json::from_value::<ProgressInput>(input).ok();
    let progress = input.and_then(|input| positive_id(&input.task_id).map(|id| (id, input.outcome)));
    let Some((task_id, outcome)) = progress else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": "Choose a saved exercise and a valid outcome." })),
        );
    };
    let reason = match learning_paths::record_outcome(plan_id, task_id, outcome).await {
        Ok(OutcomeResult::Saved) => return current_data(plan_id, StatusCode::OK).await,
        Ok(OutcomeResult::Missing) => return (StatusCode::NOT_FOUND, Json(json!({"message": "Exercise not found."}))),
        Ok(OutcomeResult::ReadOnly) => "This path uses an earlier analysis or profile and is read-only.",
        Ok(OutcomeResult::Blocked) => "Finish the prerequisite exercises first.",
        Ok(OutcomeResult::AlreadyRecorded) => "This exercise already has a recorded outcome.",
        Err(_) => return storage_error(),
    };
    let (status, Json(mut data)) = current_data(plan_id, StatusCode::CONFLICT).await;
    if status == StatusCode::CONFLICT {
        data["progressError"] = json!(reason);
    }
    (status, Json(data))
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum RevisionAction {
    Accept,
    Decline,
    Retry,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RevisionInput {
    proposal_id: String,
    action: RevisionAction,
}

pub async fn update_revision(headers: HeaderMap, Json(input): Json<Value>) -> PlanResponse {
    use learning_paths::revision::{self, Decision, DecisionResult};

    let plan_id = match current_plan_id(&headers).await {
        Ok(plan_id) => plan_id,
        Err(response) => return response,
    };
    let action = serde_json::from_value::<RevisionInput>(input)
        .ok()
        .and_then(|input| positive_id(&input.proposal_id).map(|id| (id, input.action)));
    let Some((id, action)) = action else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"message": "Choose a revision and a valid action."})),
        );
    };
    let result = match action {
        RevisionAction::Accept => revision::decide(plan_id, id, Decision::Accept).await,
        RevisionAction::Decline => revision::decide(plan_id, id, Decision::Decline).await,
        RevisionAction::Retry => revision::retry(plan_id, id).await.map(|started| {
            if started {
                DecisionResult::Saved
            } else {
                DecisionResult::Conflict
            }
        }),
    };
    match result {
        Ok(DecisionResult::Saved) => current_data(plan_id, StatusCode::OK).await,
        Ok(DecisionResult::Missing | DecisionResult::Conflict) => current_data(plan_id, StatusCode::CONFLICT).await,
        Err(_) => storage_error(),
    }
}

fn positive_id(value: &str) -> Option<i64> {
    value
        .parse::<i64>()
        .ok()
        .filter(|id| *id > 0 && value.bytes().all(|byte| byte.is_ascii_digit()))
}

async fn current_data(plan_id: i64, status: StatusCode) -> PlanResponse {
    let Ok(profile) = load_profile(plan_id).await else {
        return storage_error();
    };
    if let Some(mut profile) = profile {
        let Ok(workspace) = gaps::load_workspace(plan_id).await else {
            return storage_error();
        };
        if workspace.profile_version != profile.version {
            let Ok(Some(latest)) = load_profile(plan_id).await else {
                return storage_error();
            };
            profile = latest;
        }
        let mut data = json!({ "messages": workspace.messages, "profile": profile });
        if let Some(chat) = workspace.chat {
            data["chat"] = json!(chat);
        }
        if let Some(analysis) = workspace.analysis {
            data["analysis"] = json!(analysis);
        }
        let path = match learning_paths::load(plan_id).await {
            Ok(path) => path,
            Err(_) => return storage_error(),
        };
        if let Some(path) = path {
            use learning_paths::revision;
            data["path"] = json!(path);
            match revision::load(plan_id).await {
                Ok(Some(proposal)) => data["revision"] = json!(proposal),
                Ok(None) => {}
                Err(_) => return storage_error(),
            }
            let (Ok(history), Ok(completed)) = (
                revision::history(plan_id).await,
                revision::carried_completed(plan_id).await,
            ) else {
                return storage_error();
            };
            if !history.is_empty() {
                data["pathHistory"] = json!(history);
            }
            if !completed.is_empty() {
                data["carriedCompleted"] = json!(completed);
            }
        }
        return (status, Json(data));
    }
    let Ok(intake) = intake::load(plan_id).await else {
        return storage_error();
    };
    let Ok(messages) = load_plan_messages(plan_id).await else {
        return storage_error();
    };
    let mut data = json!({ "messages": messages, "profile": profile });
    if let Some(intake) = intake {
        data["intake"] = json!(intake);
    }
    (status, Json(data))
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
