use sqlx::SqlitePool;

use super::models::Book;

#[derive(Debug, Default)]
pub struct NewBook {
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
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Book>, sqlx::Error> {
    sqlx::query_as::<_, Book>("SELECT * FROM books ORDER BY title")
        .fetch_all(pool)
        .await
}

pub async fn count(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM books")
        .fetch_one(pool)
        .await
}

/// Books with no active loan (no loans row with returned_at IS NULL),
/// optionally filtered by a case-insensitive title/author substring match.
pub async fn list_available(pool: &SqlitePool, search: Option<&str>) -> Result<Vec<Book>, sqlx::Error> {
    match search {
        Some(q) => {
            let pattern = format!("%{q}%");
            sqlx::query_as::<_, Book>(
                r#"
                SELECT b.* FROM books b
                WHERE NOT EXISTS (
                    SELECT 1 FROM loans l WHERE l.book_id = b.id AND l.returned_at IS NULL
                )
                AND (b.title LIKE ? COLLATE NOCASE OR b.authors LIKE ? COLLATE NOCASE)
                ORDER BY b.title
                "#,
            )
            .bind(pattern.clone())
            .bind(pattern)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, Book>(
                r#"
                SELECT b.* FROM books b
                WHERE NOT EXISTS (
                    SELECT 1 FROM loans l WHERE l.book_id = b.id AND l.returned_at IS NULL
                )
                ORDER BY b.title
                "#,
            )
            .fetch_all(pool)
            .await
        }
    }
}

pub async fn get(pool: &SqlitePool, id: i64) -> Result<Option<Book>, sqlx::Error> {
    sqlx::query_as::<_, Book>("SELECT * FROM books WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// A book is available iff it has no loan row with returned_at IS NULL.
pub async fn is_available(pool: &SqlitePool, book_id: i64) -> Result<bool, sqlx::Error> {
    let active_loan: Option<i64> =
        sqlx::query_scalar("SELECT id FROM loans WHERE book_id = ? AND returned_at IS NULL")
            .bind(book_id)
            .fetch_optional(pool)
            .await?;
    Ok(active_loan.is_none())
}

pub async fn create(pool: &SqlitePool, new: NewBook) -> Result<Book, sqlx::Error> {
    sqlx::query_as::<_, Book>(
        r#"
        INSERT INTO books (isbn, title, authors, cover_image_url, publisher, description, page_count, published_year, condition_notes, location_notes, has_read)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        RETURNING *
        "#,
    )
    .bind(new.isbn)
    .bind(new.title)
    .bind(new.authors)
    .bind(new.cover_image_url)
    .bind(new.publisher)
    .bind(new.description)
    .bind(new.page_count)
    .bind(new.published_year)
    .bind(new.condition_notes)
    .bind(new.location_notes)
    .bind(new.has_read)
    .fetch_one(pool)
    .await
}

pub async fn update(pool: &SqlitePool, id: i64, new: NewBook) -> Result<Book, sqlx::Error> {
    sqlx::query_as::<_, Book>(
        r#"
        UPDATE books
        SET isbn = ?, title = ?, authors = ?, cover_image_url = ?, publisher = ?,
            description = ?, page_count = ?, published_year = ?, condition_notes = ?,
            location_notes = ?, has_read = ?, updated_at = datetime('now')
        WHERE id = ?
        RETURNING *
        "#,
    )
    .bind(new.isbn)
    .bind(new.title)
    .bind(new.authors)
    .bind(new.cover_image_url)
    .bind(new.publisher)
    .bind(new.description)
    .bind(new.page_count)
    .bind(new.published_year)
    .bind(new.condition_notes)
    .bind(new.location_notes)
    .bind(new.has_read)
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn delete(pool: &SqlitePool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM books WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
