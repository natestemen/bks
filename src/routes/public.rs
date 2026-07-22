use askama::Template;
use axum::extract::{Form, Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::Deserialize;

use crate::db::{self, models::Book};
use crate::state::AppState;
use crate::template::HtmlTemplate;

#[derive(Template)]
#[template(path = "catalog.html")]
struct CatalogTemplate {
    books: Vec<Book>,
    query: String,
}

#[derive(Deserialize)]
pub struct CatalogQuery {
    q: Option<String>,
}

pub async fn catalog(
    State(state): State<AppState>,
    Query(params): Query<CatalogQuery>,
) -> impl IntoResponse {
    let search = params.q.as_deref().map(str::trim).filter(|s| !s.is_empty());

    match db::books::list_available(&state.pool, search).await {
        Ok(books) => HtmlTemplate(CatalogTemplate {
            books,
            query: params.q.unwrap_or_default(),
        })
        .into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to list books");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load catalog").into_response()
        }
    }
}

#[derive(Template)]
#[template(path = "book_detail.html")]
struct BookDetailTemplate {
    book: Book,
    book_id: i64,
    available: bool,
    submitted: bool,
}

pub async fn book_detail(State(state): State<AppState>, Path(id): Path<i64>) -> impl IntoResponse {
    let book = match db::books::get(&state.pool, id).await {
        Ok(Some(book)) => book,
        Ok(None) => return (StatusCode::NOT_FOUND, "book not found").into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to load book");
            return (StatusCode::INTERNAL_SERVER_ERROR, "failed to load book").into_response();
        }
    };

    let available = match db::books::is_available(&state.pool, id).await {
        Ok(available) => available,
        Err(err) => {
            tracing::error!(?err, "failed to check availability");
            return (StatusCode::INTERNAL_SERVER_ERROR, "failed to load book").into_response();
        }
    };

    HtmlTemplate(BookDetailTemplate {
        book,
        book_id: id,
        available,
        submitted: false,
    })
    .into_response()
}

#[derive(Template)]
#[template(path = "partials/request_status.html")]
struct RequestStatusTemplate {
    book_id: i64,
    available: bool,
    submitted: bool,
}

#[derive(Deserialize)]
pub struct RequestForm {
    requester_name: String,
    requester_contact: String,
    message: Option<String>,
}

pub async fn submit_request(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<RequestForm>,
) -> impl IntoResponse {
    let message = form.message.filter(|m| !m.trim().is_empty());

    let result = db::loan_requests::create(
        &state.pool,
        db::loan_requests::NewLoanRequest {
            book_id: id,
            requester_name: form.requester_name,
            requester_contact: form.requester_contact,
            message,
        },
    )
    .await;

    match result {
        Ok(_) => HtmlTemplate(RequestStatusTemplate {
            book_id: id,
            available: false,
            submitted: true,
        })
        .into_response(),
        Err(db::loan_requests::CreateError::BookUnavailable) => HtmlTemplate(RequestStatusTemplate {
            book_id: id,
            available: false,
            submitted: false,
        })
        .into_response(),
        Err(db::loan_requests::CreateError::Db(err)) => {
            tracing::error!(?err, "failed to create loan request");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to submit request").into_response()
        }
    }
}
