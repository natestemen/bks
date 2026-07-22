use chrono::NaiveDateTime;
use sqlx::{SqliteConnection, SqlitePool};

use super::models::{Loan, LoanRequest, LoanRequestStatus};

pub struct NewLoan {
    pub book_id: i64,
    pub borrower_name: String,
    pub borrower_contact: String,
    pub due_at: Option<NaiveDateTime>,
}

#[derive(Debug)]
pub enum LoanError {
    BookUnavailable,
    RequestNotPending,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for LoanError {
    fn from(e: sqlx::Error) -> Self {
        LoanError::Db(e)
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct ActiveLoan {
    pub id: i64,
    pub book_id: i64,
    pub book_title: String,
    pub borrower_name: String,
    pub borrower_contact: String,
    pub loaned_at: NaiveDateTime,
    pub due_at: Option<NaiveDateTime>,
}

pub async fn list_active(pool: &SqlitePool) -> Result<Vec<ActiveLoan>, sqlx::Error> {
    sqlx::query_as::<_, ActiveLoan>(
        r#"
        SELECT l.id, l.book_id, b.title AS book_title, l.borrower_name,
               l.borrower_contact, l.loaned_at, l.due_at
        FROM loans l
        JOIN books b ON b.id = l.book_id
        WHERE l.returned_at IS NULL
        ORDER BY l.loaned_at
        "#,
    )
    .fetch_all(pool)
    .await
}

pub async fn count_active(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM loans WHERE returned_at IS NULL")
        .fetch_one(pool)
        .await
}

/// Ad-hoc loan created directly by the admin, with no originating request.
pub async fn create(pool: &SqlitePool, new: NewLoan) -> Result<Loan, LoanError> {
    let mut tx = pool.begin().await?;
    ensure_available(&mut tx, new.book_id).await?;

    let loan = sqlx::query_as::<_, Loan>(
        r#"
        INSERT INTO loans (book_id, borrower_name, borrower_contact, due_at)
        VALUES (?, ?, ?, ?)
        RETURNING *
        "#,
    )
    .bind(new.book_id)
    .bind(new.borrower_name)
    .bind(new.borrower_contact)
    .bind(new.due_at)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(loan)
}

/// Approves a pending loan request and creates the linked Loan record in one transaction.
pub async fn approve_request(pool: &SqlitePool, request_id: i64) -> Result<Loan, LoanError> {
    let mut tx = pool.begin().await?;

    let request = sqlx::query_as::<_, LoanRequest>("SELECT * FROM loan_requests WHERE id = ?")
        .bind(request_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(LoanError::RequestNotPending)?;

    if request.status != LoanRequestStatus::Pending {
        return Err(LoanError::RequestNotPending);
    }

    ensure_available(&mut tx, request.book_id).await?;

    sqlx::query(
        "UPDATE loan_requests SET status = 'approved', decided_at = datetime('now') WHERE id = ?",
    )
    .bind(request_id)
    .execute(&mut *tx)
    .await?;

    let loan = sqlx::query_as::<_, Loan>(
        r#"
        INSERT INTO loans (book_id, source_request_id, borrower_name, borrower_contact)
        VALUES (?, ?, ?, ?)
        RETURNING *
        "#,
    )
    .bind(request.book_id)
    .bind(request.id)
    .bind(request.requester_name)
    .bind(request.requester_contact)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(loan)
}

pub async fn mark_returned(pool: &SqlitePool, loan_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE loans SET status = 'returned', returned_at = datetime('now') WHERE id = ?")
        .bind(loan_id)
        .execute(pool)
        .await?;
    Ok(())
}

async fn ensure_available(tx: &mut SqliteConnection, book_id: i64) -> Result<(), LoanError> {
    let active_loan: Option<i64> =
        sqlx::query_scalar("SELECT id FROM loans WHERE book_id = ? AND returned_at IS NULL")
            .bind(book_id)
            .fetch_optional(&mut *tx)
            .await?;
    if active_loan.is_some() {
        return Err(LoanError::BookUnavailable);
    }
    Ok(())
}
