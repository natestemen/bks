use axum::extract::{Form, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect};
use serde::Deserialize;

use crate::db;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct DeleteCommentForm {
    book_id: i64,
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<DeleteCommentForm>,
) -> impl IntoResponse {
    match db::comments::delete(&state.pool, id).await {
        Ok(_) => Redirect::to(&format!("/books/{}", form.book_id)).into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to delete comment");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete comment").into_response()
        }
    }
}
