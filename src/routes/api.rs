use laravel::{db, http::StatusCode, prelude::*};
use serde_json::json;
use std::time::Duration;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/readyz", readiness);

    route.fallback(async || laravel::abort(404));
}

async fn readiness() -> (StatusCode, Json<serde_json::Value>) {
    let query = db::query!("SELECT COUNT(*) FROM users").scalar::<i64>();
    let result = tokio::time::timeout(Duration::from_secs(3), query).await;

    match result {
        Ok(Ok(_)) => (StatusCode::OK, Json(json!({ "status": "ready" }))),
        _ => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "unavailable" })),
        ),
    }
}
