use serde_json::json;

use crate::config::Config;

async fn send_resend_email(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    subject: &str,
    html: String,
) -> Result<bool, anyhow::Error> {
    let Some(api_key) = &config.resend_api_key else {
        tracing::info!(
            to = to_email,
            subject,
            "RESEND_API_KEY not configured; skipping outbound email dispatch"
        );
        return Ok(false);
    };

    let mut body = json!({
        "from": config.mail_from,
        "to": [to_email],
        "subject": subject,
        "html": html,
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

pub async fn send_portal_magic_link(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    token: &str,
) -> Result<bool, anyhow::Error> {
    let portal_url = format!("{}/portal/?token={token}", config.better_auth_url.trim_end_matches('/'));
    let html = format!(
        "<p>Gunakan token berikut untuk mengakses Customer Portal Tertaut:</p><p><code>{token}</code></p><p>Atau buka: <a href=\"{portal_url}\">{portal_url}</a></p><p>Berlaku selama 30 menit.</p>"
    );
    send_resend_email(http, config, to_email, "Tautan Masuk Customer Portal Tertaut", html).await
}

pub async fn send_license_delivery_email(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    app_id: &str,
    license_key: &str,
) -> Result<bool, anyhow::Error> {
    let portal_url = format!("{}/portal/", config.better_auth_url.trim_end_matches('/'));
    let html = format!(
        "<p>Terima kasih telah membeli lisensi untuk <strong>{app_id}</strong>.</p><p>License Key Anda:</p><p style=\"font-size:18px;font-family:monospace;\"><strong>{license_key}</strong></p><p>Anda dapat mengelola perangkat aktif kapan saja melalui <a href=\"{portal_url}\">Customer Portal Tertaut</a>.</p>"
    );
    send_resend_email(
        http,
        config,
        to_email,
        &format!("License Key Anda untuk {app_id}"),
        html,
    )
    .await
}
