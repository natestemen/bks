mod auth;
mod config;
mod db;
mod email;
mod isbn;
mod routes;
mod state;
mod template;

use time::Duration;
use tokio::net::TcpListener;
use tower_sessions::{Expiry, MemoryStore, SessionManagerLayer};

use state::{AppState, EmailConfig};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let config = config::Config::from_env();
    let pool = db::init_pool(&config.database_url)
        .await
        .expect("failed to initialize database");

    let http_client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .user_agent("personal-library-app")
        .build()
        .expect("failed to build http client");

    let email = match (config.resend_api_key, config.email_from) {
        (Some(api_key), Some(from)) => Some(EmailConfig { api_key, from }),
        _ => {
            tracing::info!("RESEND_API_KEY/EMAIL_FROM not set, email notifications disabled");
            None
        }
    };

    let state = AppState {
        pool,
        admin_username: config.admin_username,
        admin_password_hash: config.admin_password_hash,
        http_client,
        email,
    };

    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(config.session_secure)
        .with_expiry(Expiry::OnInactivity(Duration::hours(12)));

    let app = routes::app_router(state).layer(session_layer);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = TcpListener::bind(&addr).await.unwrap();
    tracing::info!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
