use sqlx::SqlitePool;

use super::models::LoanRequest;

pub struct NewLoanRequest {
    pub book_id: i64,
    pub requester_name: String,
    pub requester_contact: String,
    pub message: Option<String>,
}

#[derive(Debug)]
pub enum CreateError {
    BookUnavailable,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for CreateError {
    fn from(e: sqlx::Error) -> Self {
        CreateError::Db(e)
    }
}

/// Creates a request after checking availability, all inside one transaction
/// so two concurrent requests for the same book can't both succeed.
pub async fn create(pool: &SqlitePool, new: NewLoanRequest) -> Result<LoanRequest, CreateError> {
    let mut tx = pool.begin().await?;

    let active_loan: Option<i64> =
        sqlx::query_scalar("SELECT id FROM loans WHERE book_id = ? AND returned_at IS NULL")
            .bind(new.book_id)
            .fetch_optional(&mut *tx)
            .await?;
    if active_loan.is_some() {
        return Err(CreateError::BookUnavailable);
    }

    let request = sqlx::query_as::<_, LoanRequest>(
        r#"
        INSERT INTO loan_requests (book_id, requester_name, requester_contact, message)
        VALUES (?, ?, ?, ?)
        RETURNING *
        "#,
    )
    .bind(new.book_id)
    .bind(new.requester_name)
    .bind(new.requester_contact)
    .bind(new.message)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(request)
}

#[derive(Debug, sqlx::FromRow)]
pub struct PendingRequest {
    pub id: i64,
    pub book_id: i64,
    pub book_title: String,
    pub requester_name: String,
    pub requester_contact: String,
    pub message: Option<String>,
    pub requested_at: chrono::NaiveDateTime,
}

pub async fn list_pending(pool: &SqlitePool) -> Result<Vec<PendingRequest>, sqlx::Error> {
    sqlx::query_as::<_, PendingRequest>(
        r#"
        SELECT lr.id, lr.book_id, b.title AS book_title, lr.requester_name,
               lr.requester_contact, lr.message, lr.requested_at
        FROM loan_requests lr
        JOIN books b ON b.id = lr.book_id
        WHERE lr.status = 'pending'
        ORDER BY lr.requested_at
        "#,
    )
    .fetch_all(pool)
    .await
}

pub async fn count_pending(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM loan_requests WHERE status = 'pending'")
        .fetch_one(pool)
        .await
}

pub async fn get(pool: &SqlitePool, id: i64) -> Result<Option<LoanRequest>, sqlx::Error> {
    sqlx::query_as::<_, LoanRequest>("SELECT * FROM loan_requests WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn deny(pool: &SqlitePool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE loan_requests SET status = 'denied', decided_at = datetime('now') WHERE id = ? AND status = 'pending'",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}
