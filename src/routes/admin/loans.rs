use askama::Template;
use axum::extract::{Form, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect};
use serde::Deserialize;

use crate::db::{self, models::Book};
use crate::state::AppState;
use crate::template::HtmlTemplate;

#[derive(Template)]
#[template(path = "admin/loans_list.html")]
struct LoansListTemplate {
    loans: Vec<db::loans::ActiveLoan>,
    available_books: Vec<Book>,
}

pub async fn list(State(state): State<AppState>) -> impl IntoResponse {
    let loans = match db::loans::list_active(&state.pool).await {
        Ok(loans) => loans,
        Err(err) => {
            tracing::error!(?err, "failed to list active loans");
            return (StatusCode::INTERNAL_SERVER_ERROR, "failed to load loans").into_response();
        }
    };
    let available_books = match db::books::list_available(&state.pool, None).await {
        Ok(books) => books,
        Err(err) => {
            tracing::error!(?err, "failed to list available books");
            return (StatusCode::INTERNAL_SERVER_ERROR, "failed to load loans").into_response();
        }
    };

    HtmlTemplate(LoansListTemplate {
        loans,
        available_books,
    })
    .into_response()
}

#[derive(Deserialize)]
pub struct NewLoanForm {
    book_id: i64,
    borrower_name: String,
    borrower_contact: String,
}

pub async fn create(
    State(state): State<AppState>,
    Form(form): Form<NewLoanForm>,
) -> impl IntoResponse {
    let result = db::loans::create(
        &state.pool,
        db::loans::NewLoan {
            book_id: form.book_id,
            borrower_name: form.borrower_name,
            borrower_contact: form.borrower_contact,
            due_at: None,
        },
    )
    .await;

    match result {
        Ok(_) => Redirect::to("/admin/loans").into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to create loan");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to log loan").into_response()
        }
    }
}

pub async fn mark_returned(State(state): State<AppState>, Path(id): Path<i64>) -> impl IntoResponse {
    match db::loans::mark_returned(&state.pool, id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to mark loan returned");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to mark returned").into_response()
        }
    }
}
