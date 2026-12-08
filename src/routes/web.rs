use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{plans, welcome, workspace};

pub fn routes(route: &mut Router) {
    route.get("/", workspace::show);
    route.get("/setup", welcome::show);
    route.get("/plans/new", plans::new_plan);
    route.get("/plans/{plan_id}", plans::view);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
