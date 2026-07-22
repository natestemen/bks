use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
struct SendEmailRequest<'a> {
    from: &'a str,
    to: [&'a str; 1],
    subject: &'a str,
    text: &'a str,
}

/// Sends a notification email via Resend if it's configured and `to` looks
/// like an email address (the requester's contact field also allows a phone
/// number, in which case there's nothing to email). Failures are logged,
/// not surfaced to the caller -- a borrow request/approval should still
/// succeed even if the notification email fails to send.
pub async fn notify(state: &AppState, to: &str, subject: &str, text: &str) {
    let Some(email) = &state.email else {
        tracing::debug!("email not configured, skipping notification");
        return;
    };

    if !looks_like_email(to) {
        tracing::debug!(contact = to, "contact doesn't look like an email, skipping notification");
        return;
    }

    let body = SendEmailRequest {
        from: &email.from,
        to: [to],
        subject,
        text,
    };

    let result = state
        .http_client
        .post("https://api.resend.com/emails")
        .bearer_auth(&email.api_key)
        .json(&body)
        .send()
        .await;

    match result {
        Ok(response) if !response.status().is_success() => {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            tracing::error!(%status, %body, "resend API returned an error");
        }
        Err(err) => tracing::error!(?err, "failed to call resend API"),
        Ok(_) => {}
    }
}

/// Cheap sanity check, not full RFC 5322 validation -- good enough to decide
/// whether to attempt sending versus silently skipping.
fn looks_like_email(s: &str) -> bool {
    let s = s.trim();
    match s.split_once('@') {
        Some((user, domain)) => {
            !user.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::looks_like_email;

    #[test]
    fn accepts_email_shape() {
        assert!(looks_like_email("alex@example.com"));
    }

    #[test]
    fn rejects_phone_number() {
        assert!(!looks_like_email("555-123-4567"));
    }

    #[test]
    fn rejects_malformed() {
        assert!(!looks_like_email("alex@"));
        assert!(!looks_like_email("@example.com"));
        assert!(!looks_like_email("not an email"));
    }
}
