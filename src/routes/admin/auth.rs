use askama::Template;
use axum::extract::{Form, State};
use axum::response::{IntoResponse, Redirect};
use serde::Deserialize;
use tower_sessions::Session;

use crate::auth::{verify_password, ADMIN_SESSION_KEY};
use crate::state::AppState;
use crate::template::HtmlTemplate;

#[derive(Template)]
#[template(path = "admin/login.html")]
struct LoginTemplate {
    error: Option<String>,
}

pub async fn login_form() -> impl IntoResponse {
    HtmlTemplate(LoginTemplate { error: None })
}

#[derive(Deserialize)]
pub struct LoginForm {
    username: String,
    password: String,
}

pub async fn login_submit(
    State(state): State<AppState>,
    session: Session,
    Form(form): Form<LoginForm>,
) -> impl IntoResponse {
    let valid = form.username == state.admin_username
        && verify_password(&form.password, &state.admin_password_hash);

    if !valid {
        return HtmlTemplate(LoginTemplate {
            error: Some("Invalid username or password.".to_string()),
        })
        .into_response();
    }

    if let Err(err) = session.insert(ADMIN_SESSION_KEY, true).await {
        tracing::error!(?err, "failed to persist admin session");
        return HtmlTemplate(LoginTemplate {
            error: Some("Something went wrong logging you in. Try again.".to_string()),
        })
        .into_response();
    }

    Redirect::to("/admin").into_response()
}

pub async fn logout(session: Session) -> impl IntoResponse {
    session.flush().await.ok();
    Redirect::to("/admin/login")
}
