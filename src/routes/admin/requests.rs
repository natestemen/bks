use askama::Template;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::db;
use crate::state::AppState;
use crate::template::HtmlTemplate;

#[derive(Template)]
#[template(path = "admin/requests_list.html")]
struct RequestsListTemplate {
    requests: Vec<db::loan_requests::PendingRequest>,
}

pub async fn list(State(state): State<AppState>) -> impl IntoResponse {
    match db::loan_requests::list_pending(&state.pool).await {
        Ok(requests) => HtmlTemplate(RequestsListTemplate { requests }).into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to list pending requests");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load requests").into_response()
        }
    }
}

pub async fn approve(State(state): State<AppState>, Path(id): Path<i64>) -> impl IntoResponse {
    match db::loans::approve_request(&state.pool, id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(db::loans::LoanError::BookUnavailable) => {
            (StatusCode::CONFLICT, "book is no longer available").into_response()
        }
        Err(db::loans::LoanError::RequestNotPending) => {
            (StatusCode::CONFLICT, "request is no longer pending").into_response()
        }
        Err(db::loans::LoanError::Db(err)) => {
            tracing::error!(?err, "failed to approve request");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to approve request").into_response()
        }
    }
}

pub async fn deny(State(state): State<AppState>, Path(id): Path<i64>) -> impl IntoResponse {
    match db::loan_requests::deny(&state.pool, id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to deny request");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to deny request").into_response()
        }
    }
}
