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

pub async fn send_team_invite_email(
    http: &reqwest::Client,
    config: &Config,
    to_email: &str,
    workspace_name: &str,
    role: &str,
    token: &str,
) -> Result<bool, anyhow::Error> {
    let invite_url = format!(
        "{}/dashboard?team_invite={token}",
        config.better_auth_url.trim_end_matches('/')
    );
    let safe_ws = escape_html(workspace_name);
    let safe_role = escape_html(role);
    let safe_url = escape_html(&invite_url);
    let html = format!(
        "<p>Anda diundang bergabung ke workspace <strong>{safe_ws}</strong> di Tertaut sebagai peran <strong>{safe_role}</strong>.</p><p><a href=\"{safe_url}\">Terima Undangan Workspace</a></p><p>Masuk dengan email <code>{}</code> untuk mengaktifkan akses. Tautan berlaku 7 hari.</p>",
        escape_html(to_email)
    );
    let text = format!(
        "Anda diundang ke workspace {workspace_name} di Tertaut sebagai {role}.\nTerima undangan di: {invite_url}\nMasuk dengan email {to_email} (berlaku 7 hari)."
    );
    send_resend_email(
        http,
        config,
        to_email,
        &format!("Undangan Tim Workspace Tertaut: {workspace_name}"),
        html,
        text,
    )
    .await
}

async fn send_resend_email_from_env(
    http: &reqwest::Client,
    to_email: &str,
    subject: &str,
    html: String,
    text: String,
) -> Result<bool, anyhow::Error> {
    let api_key = std::env::var("RESEND_API_KEY")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let Some(api_key) = api_key else {
        tracing::debug!(
            to = to_email,
            subject,
            "RESEND_API_KEY unset; skipping background notification email"
        );
        return Ok(false);
    };
    let mail_from = std::env::var("MAIL_FROM")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Tertaut <noreply@tertaut.com>".to_string());
    let reply_to = std::env::var("EMAIL_REPLY_TO")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut body = json!({
        "from": mail_from,
        "to": [to_email],
        "subject": subject,
        "html": html,
        "text": text,
    });
    if let Some(rt) = reply_to {
        body["reply_to"] = json!(rt);
    }

    let resp = http
        .post("https://api.resend.com/emails")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await?;
    if !resp.status().is_success() {
        let st = resp.status();
        let txt = resp.text().await.unwrap_or_default();
        return Err(anyhow::anyhow!("Resend email failed {st}: {txt}"));
    }
    Ok(true)
}

pub struct VendorSaleEmailParams<'a> {
    pub to_email: &'a str,
    pub app_id: &'a str,
    pub buyer_email: &'a str,
    pub amount_cents: i64,
    pub currency: &'a str,
    pub license_key: &'a str,
}

pub async fn send_vendor_sale_notification_email(
    http: &reqwest::Client,
    config: &Config,
    params: VendorSaleEmailParams<'_>,
) -> Result<bool, anyhow::Error> {
    let VendorSaleEmailParams {
        to_email,
        app_id,
        buyer_email,
        amount_cents,
        currency,
        license_key,
    } = params;
    let safe_app = escape_html(app_id);
    let safe_buyer = escape_html(buyer_email);
    let safe_cur = escape_html(currency);
    let safe_key = escape_html(license_key);
    let html = format!(
        "<p>Penjualan baru tercatat untuk produk <strong>{safe_app}</strong>.</p><ul><li>Pembeli: {safe_buyer}</li><li>Nominal: {amount_cents} {safe_cur}</li><li>Lisensi: <code>{safe_key}</code></li></ul>"
    );
    let text = format!(
        "Penjualan baru untuk {app_id}\nPembeli: {buyer_email}\nNominal: {amount_cents} {currency}\nLisensi: {license_key}"
    );
    send_resend_email(
        http,
        config,
        to_email,
        &format!("[Tertaut] Penjualan Baru: {app_id}"),
        html,
        text,
    )
    .await
}

pub async fn send_vendor_webhook_fail_email(
    http: &reqwest::Client,
    to_email: &str,
    app_id: &str,
    target_url: &str,
    event_type: &str,
    error_msg: &str,
) -> Result<bool, anyhow::Error> {
    let safe_app = escape_html(app_id);
    let safe_url = escape_html(target_url);
    let safe_evt = escape_html(event_type);
    let safe_err = escape_html(error_msg);
    let html = format!(
        "<p>Pengiriman webhook outbound gagal untuk produk <strong>{safe_app}</strong>.</p><ul><li>Event: <code>{safe_evt}</code></li><li>URL: <code>{safe_url}</code></li><li>Error: {safe_err}</li></ul><p>Tertaut akan mencoba ulang secara berkala. Periksa tab Outbound Webhooks di Dashboard.</p>"
    );
    let text = format!(
        "Pengiriman webhook outbound gagal untuk {app_id}.\nEvent: {event_type}\nURL: {target_url}\nError: {error_msg}"
    );
    send_resend_email_from_env(
        http,
        to_email,
        &format!("[Tertaut] Peringatan Webhook Gagal: {app_id}"),
        html,
        text,
    )
    .await
}
