use serde_json::json;

use crate::config::Config;

pub async fn send_portal_magic_link(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    token: &str,
) -> Result<bool, anyhow::Error> {
    let Some(api_key) = &config.resend_api_key else {
        tracing::info!(
            to = to_email,
            "RESEND_API_KEY not configured; skipping outbound email dispatch"
        );
        return Ok(false);
    };

    let portal_url = format!("{}/portal/?token={token}", config.better_auth_url.trim_end_matches('/'));
    let mut body = json!({
        "from": config.mail_from,
        "to": [to_email],
        "subject": "Tautan Masuk Customer Portal Tertaut",
        "html": format!(
            "<p>Gunakan token berikut untuk mengakses Customer Portal Tertaut:</p><p><code>{token}</code></p><p>Atau buka: <a href=\"{portal_url}\">{portal_url}</a></p><p>Berlaku selama 30 menit.</p>"
        )
    });

    if let Some(reply_to) = &config.email_reply_to {
        body["reply_to"] = json!(reply_to);
    }

    let resp = http
        .post("https://api.resend.com/emails")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        tracing::warn!(%status, %text, "Resend email dispatch failed");
        return Ok(false);
    }

    Ok(true)
}
