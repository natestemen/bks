use askama::Template;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::db;
use crate::state::AppState;
use crate::template::HtmlTemplate;

#[derive(Template)]
#[template(path = "admin/dashboard.html")]
struct DashboardTemplate {
    pending_count: i64,
    active_loan_count: i64,
    book_count: i64,
}

pub async fn index(State(state): State<AppState>) -> impl IntoResponse {
    let pending_count = db::loan_requests::count_pending(&state.pool).await;
    let active_loan_count = db::loans::count_active(&state.pool).await;
    let book_count = db::books::count(&state.pool).await;

    match (pending_count, active_loan_count, book_count) {
        (Ok(pending_count), Ok(active_loan_count), Ok(book_count)) => HtmlTemplate(
            DashboardTemplate {
                pending_count,
                active_loan_count,
                book_count,
            },
        )
        .into_response(),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "failed to load dashboard").into_response(),
    }
}
