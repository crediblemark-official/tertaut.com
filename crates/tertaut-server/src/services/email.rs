use serde_json::json;

use crate::{config::Config, security::escape_html};

async fn send_resend_email(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    subject: &str,
    html: String,
    text: String,
) -> Result<bool, anyhow::Error> {
    let Some(api_key) = &config.resend_api_key else {
        if config.sandbox_mode {
            tracing::warn!(
                to = to_email,
                subject,
                "RESEND_API_KEY not configured (sandbox mode); skipping outbound email dispatch"
            );
            return Ok(false);
        }
        tracing::error!(
            to = to_email,
            subject,
            "RESEND_API_KEY not configured in production; outbound email could not be delivered"
        );
        return Err(anyhow::anyhow!(
            "RESEND_API_KEY not configured in production"
        ));
    };

    let mut body = json!({
        "from": config.mail_from,
        "to": [to_email],
        "subject": subject,
        "html": html,
        "text": text,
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
        let body_text = resp.text().await.unwrap_or_default();
        tracing::error!(%status, %body_text, to = to_email, subject, "Resend email dispatch failed");
        return Err(anyhow::anyhow!(
            "Resend email dispatch failed with status {status}: {body_text}"
        ));
    }

    Ok(true)
}

pub async fn send_portal_magic_link(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    token: &str,
) -> Result<bool, anyhow::Error> {
    let portal_url = format!(
        "{}/portal/?token={token}",
        config.better_auth_url.trim_end_matches('/')
    );
    let safe_token = escape_html(token);
    let safe_url = escape_html(&portal_url);
    let html = format!(
        "<p>Gunakan token berikut untuk mengakses Customer Portal Tertaut:</p><p><code>{safe_token}</code></p><p>Atau buka: <a href=\"{safe_url}\">{safe_url}</a></p><p>Berlaku selama 30 menit.</p>"
    );
    let text = format!(
        "Gunakan token berikut untuk mengakses Customer Portal Tertaut:\n{token}\n\nAtau buka: {portal_url}\nBerlaku selama 30 menit."
    );
    send_resend_email(
        http,
        config,
        to_email,
        "Tautan Masuk Customer Portal Tertaut",
        html,
        text,
    )
    .await
}

pub async fn send_license_delivery_email(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    app_id: &str,
    license_key: &str,
) -> Result<bool, anyhow::Error> {
    let portal_url = format!("{}/portal/", config.better_auth_url.trim_end_matches('/'));
    let safe_app = escape_html(app_id);
    let safe_key = escape_html(license_key);
    let safe_url = escape_html(&portal_url);
    let html = format!(
        "<p>Terima kasih telah membeli lisensi untuk <strong>{safe_app}</strong>.</p><p>License Key Anda:</p><p style=\"font-size:18px;font-family:monospace;\"><strong>{safe_key}</strong></p><p>Anda dapat mengelola perangkat aktif kapan saja melalui <a href=\"{safe_url}\">Customer Portal Tertaut</a>.</p>"
    );
    let text = format!(
        "Terima kasih telah membeli lisensi untuk {app_id}.\nLicense Key Anda: {license_key}\nKelola perangkat aktif di: {portal_url}"
    );
    send_resend_email(
        http,
        config,
        to_email,
        &format!("License Key Anda untuk {app_id}"),
        html,
        text,
    )
    .await
}

pub async fn send_vendor_reset_password_email(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    reset_url: &str,
) -> Result<bool, anyhow::Error> {
    let safe_url = escape_html(reset_url);
    let html = format!(
        "<p>Kami menerima permintaan reset password untuk akun Tertaut Console Anda.</p><p><a href=\"{safe_url}\">Klik di sini untuk mengatur password baru</a></p><p>Jika Anda tidak meminta reset password, abaikan email ini.</p>"
    );
    let text = format!(
        "Kami menerima permintaan reset password untuk akun Tertaut Console Anda.\nBuka tautan berikut: {reset_url}\nJika Anda tidak meminta reset password, abaikan email ini."
    );
    send_resend_email(
        http,
        config,
        to_email,
        "Reset Password Akun Tertaut",
        html,
        text,
    )
    .await
}

pub async fn send_vendor_verification_email(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    verify_url: &str,
) -> Result<bool, anyhow::Error> {
    let safe_url = escape_html(verify_url);
    let html = format!(
        "<p>Selamat datang di Tertaut Console! Verifikasi alamat email Anda dengan mengklik tautan berikut:</p><p><a href=\"{safe_url}\">Verifikasi Email Saya</a></p>"
    );
    let text = format!(
        "Selamat datang di Tertaut Console! Verifikasi alamat email Anda dengan membuka: {verify_url}"
    );
    send_resend_email(
        http,
        config,
        to_email,
        "Verifikasi Email Akun Tertaut",
        html,
        text,
    )
    .await
}
