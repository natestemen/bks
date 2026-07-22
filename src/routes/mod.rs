use axum::{
    routing::{get, post},
    Router,
};

use crate::state::AppState;

mod admin;
mod public;

pub fn app_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(public::catalog))
        .route("/books/{id}", get(public::book_detail))
        .route("/books/{id}/request", post(public::submit_request))
        .route("/books/{id}/comments", post(public::submit_comment))
        .nest("/admin", admin::admin_router())
        .with_state(state)
}
