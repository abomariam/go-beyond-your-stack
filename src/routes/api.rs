use laravel::{
    db,
    http::{StatusCode, middleware::Timeout},
    prelude::*,
    time::ToSpan,
};
use serde_json::json;
use std::time::Duration;

use crate::http::{handlers::plans, middleware::no_store};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/readyz", readiness);
    route.middleware(no_store).group(|route| {
        route.get("/plans", plans::index);
        route.post("/plans", plans::store);
        route.get("/plans/{plan_id}", plans::current);
        route
            .post("/plans/{plan_id}/chat", plans::submit_chat)
            .middleware(Timeout::after(90.seconds()));
        route.put("/plans/{plan_id}/path/progress", plans::save_progress);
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
