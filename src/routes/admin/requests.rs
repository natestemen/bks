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
        Ok(loan) => {
            if let Ok(Some(book)) = db::books::get(&state.pool, loan.book_id).await {
                let subject = format!("Your request for \"{}\" was approved", book.title);
                let text = format!(
                    "Hi {},\n\nYour request to borrow \"{}\" has been approved. The owner will be in touch to arrange pickup.\n",
                    loan.borrower_name, book.title
                );
                crate::email::notify(&state, &loan.borrower_contact, &subject, &text).await;
            }
            StatusCode::OK.into_response()
        }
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
    // Fetch the request before denying it so we still have the requester's
    // contact info and book to notify with afterward.
    let request = db::loan_requests::get(&state.pool, id).await.ok().flatten();

    match db::loan_requests::deny(&state.pool, id).await {
        Ok(_) => {
            if let Some(request) = request {
                if let Ok(Some(book)) = db::books::get(&state.pool, request.book_id).await {
                    let subject = format!("Your request for \"{}\" was declined", book.title);
                    let text = format!(
                        "Hi {},\n\nSorry, your request to borrow \"{}\" was declined.\n",
                        request.requester_name, book.title
                    );
                    crate::email::notify(&state, &request.requester_contact, &subject, &text).await;
                }
            }
            StatusCode::OK.into_response()
        }
        Err(err) => {
            tracing::error!(?err, "failed to deny request");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to deny request").into_response()
        }
    }
}
