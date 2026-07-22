use chrono::NaiveDateTime;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Book {
    pub id: i64,
    pub isbn: Option<String>,
    pub title: String,
    pub authors: String,
    pub cover_image_url: Option<String>,
    pub publisher: Option<String>,
    pub description: Option<String>,
    pub page_count: Option<i64>,
    pub published_year: Option<i64>,
    pub condition_notes: Option<String>,
    pub location_notes: Option<String>,
    pub has_read: bool,
    pub added_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[sqlx(rename_all = "lowercase")]
pub enum LoanRequestStatus {
    Pending,
    Approved,
    Denied,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LoanRequest {
    pub id: i64,
    pub book_id: i64,
    pub requester_name: String,
    pub requester_contact: String,
    pub message: Option<String>,
    pub status: LoanRequestStatus,
    pub requested_at: NaiveDateTime,
    pub decided_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[sqlx(rename_all = "lowercase")]
pub enum LoanStatus {
    Active,
    Returned,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Loan {
    pub id: i64,
    pub book_id: i64,
    pub source_request_id: Option<i64>,
    pub borrower_name: String,
    pub borrower_contact: String,
    pub loaned_at: NaiveDateTime,
    pub due_at: Option<NaiveDateTime>,
    pub returned_at: Option<NaiveDateTime>,
    pub status: LoanStatus,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Comment {
    pub id: i64,
    pub book_id: i64,
    pub author_name: String,
    pub body: String,
    pub created_at: NaiveDateTime,
}
