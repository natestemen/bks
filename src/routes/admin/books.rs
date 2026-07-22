use askama::Template;
use axum::extract::{Form, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect};
use serde::Deserialize;

use crate::db::{self, books::NewBook, models::Book};
use crate::state::AppState;
use crate::template::HtmlTemplate;

#[derive(Template)]
#[template(path = "admin/books_list.html")]
struct BooksListTemplate {
    books: Vec<Book>,
}

pub async fn list(State(state): State<AppState>) -> impl IntoResponse {
    match db::books::list(&state.pool).await {
        Ok(books) => HtmlTemplate(BooksListTemplate { books }).into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to list books");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load books").into_response()
        }
    }
}

#[derive(Template, Default)]
#[template(path = "admin/book_form.html")]
struct BookFormTemplate {
    editing: bool,
    book_id: i64,
    isbn: String,
    title: String,
    authors: String,
    cover_image_url: String,
    publisher: String,
    description: String,
    page_count: String,
    published_year: String,
    condition_notes: String,
    location_notes: String,
    has_read: bool,
}

impl BookFormTemplate {
    fn from_book(book: &Book) -> Self {
        Self {
            editing: true,
            book_id: book.id,
            isbn: book.isbn.clone().unwrap_or_default(),
            title: book.title.clone(),
            authors: book.authors.clone(),
            cover_image_url: book.cover_image_url.clone().unwrap_or_default(),
            publisher: book.publisher.clone().unwrap_or_default(),
            description: book.description.clone().unwrap_or_default(),
            page_count: book.page_count.map(|n| n.to_string()).unwrap_or_default(),
            published_year: book
                .published_year
                .map(|n| n.to_string())
                .unwrap_or_default(),
            condition_notes: book.condition_notes.clone().unwrap_or_default(),
            location_notes: book.location_notes.clone().unwrap_or_default(),
            has_read: book.has_read,
        }
    }
}

pub async fn new_form() -> impl IntoResponse {
    HtmlTemplate(BookFormTemplate::default())
}

#[derive(Template, Default)]
#[template(path = "partials/book_form_fields.html")]
struct BookFormFieldsTemplate {
    title: String,
    authors: String,
    cover_image_url: String,
    publisher: String,
    description: String,
    page_count: String,
    published_year: String,
}

impl From<crate::isbn::BookMetadata> for BookFormFieldsTemplate {
    fn from(meta: crate::isbn::BookMetadata) -> Self {
        Self {
            title: meta.title.unwrap_or_default(),
            authors: meta.authors.unwrap_or_default(),
            cover_image_url: meta.cover_image_url.unwrap_or_default(),
            publisher: meta.publisher.unwrap_or_default(),
            description: meta.description.unwrap_or_default(),
            page_count: meta.page_count.map(|n| n.to_string()).unwrap_or_default(),
            published_year: meta
                .published_year
                .map(|n| n.to_string())
                .unwrap_or_default(),
        }
    }
}

#[derive(Deserialize)]
pub struct LookupForm {
    isbn: String,
}

pub async fn lookup(State(state): State<AppState>, Form(form): Form<LookupForm>) -> impl IntoResponse {
    let raw = form.isbn.trim();
    if raw.is_empty() {
        return HtmlTemplate(BookFormFieldsTemplate::default()).into_response();
    }
    // Normalize so lookups work the same whether the ISBN was typed with
    // hyphens/spaces or not; fall back to the raw input if it doesn't look
    // like a real ISBN, in case the APIs can still make sense of it.
    let isbn = crate::isbn::normalize(raw).unwrap_or_else(|| raw.to_string());

    let fields = match crate::isbn::lookup(&state.http_client, &isbn).await {
        Some(meta) => meta.into(),
        None => BookFormFieldsTemplate::default(),
    };

    HtmlTemplate(fields).into_response()
}

#[derive(Deserialize)]
pub struct BookForm {
    isbn: String,
    title: String,
    authors: String,
    cover_image_url: String,
    publisher: String,
    description: String,
    page_count: String,
    published_year: String,
    condition_notes: String,
    location_notes: String,
    has_read: Option<String>,
}

fn empty_to_none(s: String) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn parse_optional_i64(s: &str) -> Option<i64> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        trimmed.parse().ok()
    }
}

/// Normalizes to a canonical ISBN-13 when the input is shaped like an ISBN;
/// otherwise keeps whatever was typed rather than rejecting the save, since
/// this field isn't required to be a real ISBN.
fn normalize_isbn(s: String) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(crate::isbn::normalize(trimmed).unwrap_or_else(|| trimmed.to_string()))
}

impl From<BookForm> for NewBook {
    fn from(form: BookForm) -> Self {
        NewBook {
            isbn: normalize_isbn(form.isbn),
            title: form.title.trim().to_string(),
            authors: form.authors.trim().to_string(),
            cover_image_url: empty_to_none(form.cover_image_url),
            publisher: empty_to_none(form.publisher),
            description: empty_to_none(form.description),
            page_count: parse_optional_i64(&form.page_count),
            published_year: parse_optional_i64(&form.published_year),
            condition_notes: empty_to_none(form.condition_notes),
            location_notes: empty_to_none(form.location_notes),
            has_read: form.has_read.is_some(),
        }
    }
}

pub async fn create(State(state): State<AppState>, Form(form): Form<BookForm>) -> impl IntoResponse {
    match db::books::create(&state.pool, form.into()).await {
        Ok(_) => Redirect::to("/admin/books").into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to create book");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to save book").into_response()
        }
    }
}

pub async fn edit_form(State(state): State<AppState>, Path(id): Path<i64>) -> impl IntoResponse {
    match db::books::get(&state.pool, id).await {
        Ok(Some(book)) => HtmlTemplate(BookFormTemplate::from_book(&book)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "book not found").into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to load book");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load book").into_response()
        }
    }
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<BookForm>,
) -> impl IntoResponse {
    match db::books::update(&state.pool, id, form.into()).await {
        Ok(_) => Redirect::to("/admin/books").into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to update book");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to save book").into_response()
        }
    }
}

pub async fn delete(State(state): State<AppState>, Path(id): Path<i64>) -> impl IntoResponse {
    match db::books::delete(&state.pool, id).await {
        Ok(_) => Redirect::to("/admin/books").into_response(),
        Err(err) => {
            tracing::error!(?err, "failed to delete book");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete book").into_response()
        }
    }
}
