use sqlx::SqlitePool;

use super::models::Comment;

pub struct NewComment {
    pub book_id: i64,
    pub author_name: String,
    pub body: String,
}

pub async fn list_for_book(pool: &SqlitePool, book_id: i64) -> Result<Vec<Comment>, sqlx::Error> {
    sqlx::query_as::<_, Comment>("SELECT * FROM comments WHERE book_id = ? ORDER BY created_at")
        .bind(book_id)
        .fetch_all(pool)
        .await
}

pub async fn create(pool: &SqlitePool, new: NewComment) -> Result<Comment, sqlx::Error> {
    sqlx::query_as::<_, Comment>(
        "INSERT INTO comments (book_id, author_name, body) VALUES (?, ?, ?) RETURNING *",
    )
    .bind(new.book_id)
    .bind(new.author_name)
    .bind(new.body)
    .fetch_one(pool)
    .await
}

pub async fn delete(pool: &SqlitePool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM comments WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
