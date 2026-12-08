use laravel::{
    db,
    http::{StatusCode, middleware::Timeout},
    prelude::*,
    time::ToSpan,
};
use serde_json::json;
use std::time::Duration;

use crate::http::{
    handlers::{plans, profiles},
    middleware::no_store,
};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/readyz", readiness);
    route.middleware(no_store).group(|route| {
        route.post("/plans", plans::store);
        route.get("/plans/current", plans::current);
        route.get("/plans/current/summary", plans::summary);
        route.post("/plans/current/intake", plans::submit_intake);
        // Coaching can call the provider again to generate a path or revision.
        route
            .post("/plans/current/chat", plans::submit_chat)
            .middleware(Timeout::after(60.seconds()));
        route.post("/plans/current/path/retry", plans::retry_path);
        route.put("/plans/current/path/progress", plans::save_progress);
        route.post("/plans/current/path/revision", plans::update_revision);
        route.put("/plans/current/profile", profiles::save);
    });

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
