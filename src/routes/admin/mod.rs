use axum::middleware;
use axum::routing::{get, post};
use axum::Router;

use crate::auth::require_admin;
use crate::state::AppState;

mod auth;
mod books;
mod comments;
mod dashboard;
mod loans;
mod requests;

pub fn admin_router() -> Router<AppState> {
    let protected = Router::new()
        .route("/", get(dashboard::index))
        .route("/requests", get(requests::list))
        .route("/requests/{id}/approve", post(requests::approve))
        .route("/requests/{id}/deny", post(requests::deny))
        .route("/loans", get(loans::list).post(loans::create))
        .route("/loans/{id}/return", post(loans::mark_returned))
        .route("/comments/{id}/delete", post(comments::delete))
        .route("/books", get(books::list))
        .route("/books/lookup", post(books::lookup))
        .route("/books/new", get(books::new_form).post(books::create))
        .route(
            "/books/{id}/edit",
            get(books::edit_form).post(books::update),
        )
        .route("/books/{id}/delete", post(books::delete))
        .route_layer(middleware::from_fn(require_admin));

    Router::new()
        .route("/login", get(auth::login_form).post(auth::login_submit))
        .route("/logout", post(auth::logout))
        .merge(protected)
}
