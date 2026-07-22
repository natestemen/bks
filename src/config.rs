use std::env;

pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub admin_username: String,
    pub admin_password_hash: String,
    pub session_secure: bool,
    pub resend_api_key: Option<String>,
    pub email_from: Option<String>,
}

impl Config {
    pub fn from_env() -> Self {
        let database_url =
            env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://dev.db".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(3000);
        let admin_username = env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
        let admin_password_hash = env::var("ADMIN_PASSWORD_HASH").expect(
            "ADMIN_PASSWORD_HASH must be set (generate one with `cargo run --bin hash_password -- <password>`)",
        );
        // Caddy/Fly terminate TLS in front of the app in production; set
        // SESSION_SECURE=true there. Left false so local `cargo run` over
        // plain http still sets the session cookie.
        let session_secure = env::var("SESSION_SECURE")
            .map(|v| v == "true")
            .unwrap_or(false);
        // Both optional: email notifications are disabled unless both are
        // set, so the app runs fine without Resend configured at all.
        let resend_api_key = env::var("RESEND_API_KEY").ok().filter(|s| !s.is_empty());
        let email_from = env::var("EMAIL_FROM").ok().filter(|s| !s.is_empty());

        Self {
            database_url,
            port,
            admin_username,
            admin_password_hash,
            session_secure,
            resend_api_key,
            email_from,
        }
    }
}
