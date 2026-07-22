use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub admin_username: String,
    pub admin_password_hash: String,
    pub http_client: reqwest::Client,
}
