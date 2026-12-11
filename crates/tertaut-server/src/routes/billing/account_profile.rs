use axum::{
    Json,
    extract::{Path, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{resolve_builder_id, resolve_workspace_access},
    services::email::send_team_invite_email,
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountProfileReq {
    pub name: Option<String>,
    pub business_name: Option<String>,
    pub support_email: Option<String>,
    pub website_url: Option<String>,
    pub invoice_footer: Option<String>,
    pub billing_address: Option<String>,
    pub tax_id: Option<String>,
    pub logo_url: Option<String>,
    pub brand_color: Option<String>,
    pub checkout_success_url: Option<String>,
    pub notify_on_sale: Option<bool>,
    pub notify_on_webhook_fail: Option<bool>,
}

fn sanitize_optional_http_url(raw: Option<&str>, field: &str) -> Result<Option<String>, AppError> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Ok(Some(String::new()));
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(AppError::BadRequest(format!(
            "{field} harus diawali https:// atau http://"
        )));
    }
    Ok(Some(trimmed.to_string()))
}

fn sanitize_optional_hex_color(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Ok(Some(String::new()));
    }
    let valid = trimmed.len() == 7
        && trimmed.starts_with('#')
        && trimmed[1..].bytes().all(|b| b.is_ascii_hexdigit());
    if !valid {
        return Err(AppError::BadRequest(
            "brandColor harus format hex #RRGGBB (contoh: #f59e0b)".into(),
        ));
    }
    Ok(Some(trimmed.to_ascii_lowercase()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteTeamMemberReq {
    pub email: String,
    pub role: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptTeamInviteReq {
    pub token: String,
}

pub async fn handle_get_account_profile(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let row = sqlx::query(
        r#"
        SELECT id, email, name, business_name, support_email, website_url,
               invoice_footer, billing_address, tax_id,
               logo_url, brand_color, checkout_success_url,
               notify_on_sale, notify_on_webhook_fail
        FROM builders
        WHERE id = $1
        LIMIT 1
        "#,
    )
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?;

    let Some(r) = row else {
        return Err(AppError::NotFound("profil builder tidak ditemukan".into()));
    };

    Ok(Json(json!({
        "profile": {
            "id": r.get::<Uuid, _>("id").to_string(),
            "email": r.get::<String, _>("email"),
            "name": r.get::<String, _>("name"),
            "businessName": r.get::<String, _>("business_name"),
            "supportEmail": r.get::<String, _>("support_email"),
            "websiteUrl": r.get::<String, _>("website_url"),
            "invoiceFooter": r.get::<String, _>("invoice_footer"),
            "billingAddress": r.get::<String, _>("billing_address"),
            "taxId": r.get::<String, _>("tax_id"),
            "logoUrl": r.get::<String, _>("logo_url"),
            "brandColor": r.get::<String, _>("brand_color"),
            "checkoutSuccessUrl": r.get::<String, _>("checkout_success_url"),
            "notifyOnSale": r.get::<bool, _>("notify_on_sale"),
            "notifyOnWebhookFail": r.get::<bool, _>("notify_on_webhook_fail"),
        }
    })))
}

pub async fn handle_update_account_profile(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpdateAccountProfileReq>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_team() {
        return Err(AppError::Forbidden(
            "hanya owner atau admin yang dapat mengubah profil workspace".into(),
        ));
    }
    let builder_id = access.builder_id;
    let clean_logo_url = sanitize_optional_http_url(req.logo_url.as_deref(), "logoUrl")?;
    let clean_brand_color = sanitize_optional_hex_color(req.brand_color.as_deref())?;
    let clean_success_url =
        sanitize_optional_http_url(req.checkout_success_url.as_deref(), "checkoutSuccessUrl")?;
    let row = sqlx::query(
        r#"
        UPDATE builders
        SET name = COALESCE($2, name),
            business_name = COALESCE($3, business_name),
            support_email = COALESCE($4, support_email),
            website_url = COALESCE($5, website_url),
            invoice_footer = COALESCE($6, invoice_footer),
            billing_address = COALESCE($7, billing_address),
            tax_id = COALESCE($8, tax_id),
            logo_url = COALESCE($9, logo_url),
            brand_color = COALESCE($10, brand_color),
            checkout_success_url = COALESCE($11, checkout_success_url),
            notify_on_sale = COALESCE($12, notify_on_sale),
            notify_on_webhook_fail = COALESCE($13, notify_on_webhook_fail)
        WHERE id = $1
        RETURNING id, email, name, business_name, support_email, website_url,
                  invoice_footer, billing_address, tax_id,
                  logo_url, brand_color, checkout_success_url,
                  notify_on_sale, notify_on_webhook_fail
        "#,
    )
    .bind(builder_id)
    .bind(req.name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.business_name.as_deref().map(str::trim))
    .bind(req.support_email.as_deref().map(str::trim))
    .bind(req.website_url.as_deref().map(str::trim))
    .bind(req.invoice_footer.as_deref().map(str::trim))
    .bind(req.billing_address.as_deref().map(str::trim))
    .bind(req.tax_id.as_deref().map(str::trim))
    .bind(clean_logo_url)
    .bind(clean_brand_color)
    .bind(clean_success_url)
    .bind(req.notify_on_sale)
    .bind(req.notify_on_webhook_fail)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("profil builder tidak ditemukan".into()))?;

    Ok(Json(json!({
        "ok": true,
        "profile": {
            "id": row.get::<Uuid, _>("id").to_string(),
            "email": row.get::<String, _>("email"),
            "name": row.get::<String, _>("name"),
            "businessName": row.get::<String, _>("business_name"),
            "supportEmail": row.get::<String, _>("support_email"),
            "websiteUrl": row.get::<String, _>("website_url"),
            "invoiceFooter": row.get::<String, _>("invoice_footer"),
            "billingAddress": row.get::<String, _>("billing_address"),
            "taxId": row.get::<String, _>("tax_id"),
            "logoUrl": row.get::<String, _>("logo_url"),
            "brandColor": row.get::<String, _>("brand_color"),
            "checkoutSuccessUrl": row.get::<String, _>("checkout_success_url"),
            "notifyOnSale": row.get::<bool, _>("notify_on_sale"),
            "notifyOnWebhookFail": row.get::<bool, _>("notify_on_webhook_fail"),
        }
    })))
}

pub async fn handle_list_account_sessions(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let uid = session
        .user
        .id
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("sesi pengguna tidak valid".into()))?;
    let current_sid = session.session.id.as_str().unwrap_or("");

    let rows = sqlx::query(
        r#"
        SELECT id, ip_address, user_agent,
               expires_at::timestamptz AS expires_at,
               created_at::timestamptz AS created_at
        FROM "session"
        WHERE user_id = $1 AND expires_at > NOW()
        ORDER BY created_at DESC
        LIMIT 20
        "#,
    )
    .bind(uid)
    .fetch_all(&state.db)
    .await?;

    let sessions: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            let sid: String = r.get("id");
            json!({
                "id": sid,
                "ipAddress": r.get::<Option<String>, _>("ip_address"),
                "userAgent": r.get::<Option<String>, _>("user_agent"),
                "isCurrent": sid == current_sid,
                "expiresAt": r.get::<chrono::DateTime<chrono::Utc>, _>("expires_at").to_rfc3339(),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "sessions": sessions })))
}

pub async fn handle_revoke_account_session(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let uid = session
        .user
        .id
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("sesi pengguna tidak valid".into()))?;

    let res = sqlx::query(r#"DELETE FROM "session" WHERE id = $1 AND user_id = $2"#)
        .bind(session_id.trim())
        .bind(uid)
        .execute(&state.db)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("sesi tidak ditemukan".into()));
    }

    Ok(Json(json!({ "revoked": true })))
}

pub async fn handle_list_team_members(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    let rows = sqlx::query(
        "SELECT id, member_email, role, status, accepted_at, created_at FROM builder_team_members WHERE builder_id = $1 ORDER BY created_at DESC LIMIT 50",
    )
    .bind(access.builder_id)
    .fetch_all(&state.db)
    .await?;

    let members: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            let accepted_at: Option<chrono::DateTime<chrono::Utc>> = r.get("accepted_at");
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "email": r.get::<String, _>("member_email"),
                "role": r.get::<String, _>("role"),
                "status": r.get::<String, _>("status"),
                "acceptedAt": accepted_at.map(|ts| ts.to_rfc3339()),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({
        "myRole": access.role.as_str(),
        "members": members,
    })))
}

pub async fn handle_invite_team_member(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<InviteTeamMemberReq>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_team() {
        return Err(AppError::Forbidden(
            "hanya owner atau admin yang dapat mengundang anggota tim".into(),
        ));
    }
    let builder_id = access.builder_id;
    let email = req.email.trim().to_ascii_lowercase();
    if !email.contains('@') || email.len() > 200 {
        return Err(AppError::BadRequest("email kolaborator tidak valid".into()));
    }
    let role = req
        .role
        .as_deref()
        .unwrap_or("developer")
        .trim()
        .to_ascii_lowercase();
    if !matches!(role.as_str(), "admin" | "developer" | "finance") {
        return Err(AppError::BadRequest(
            "role harus admin, developer, atau finance".into(),
        ));
    }

    let raw_token = format!("tmi_{}", Uuid::new_v4().simple());
    let token_hash = hex::encode(Sha256::digest(raw_token.as_bytes()));
    let id = Uuid::new_v4();
    let row = sqlx::query(
        r#"
        INSERT INTO builder_team_members (
            id, builder_id, member_email, role, status, invite_token_hash, invite_expires_at
        )
        VALUES ($1, $2, $3, $4, 'INVITED', $5, NOW() + INTERVAL '7 days')
        ON CONFLICT (builder_id, member_email) DO UPDATE
        SET role = EXCLUDED.role,
            status = 'INVITED',
            invite_token_hash = EXCLUDED.invite_token_hash,
            invite_expires_at = EXCLUDED.invite_expires_at,
            accepted_at = NULL,
            member_user_id = NULL
        RETURNING id, member_email, role, status, created_at
        "#,
    )
    .bind(id)
    .bind(builder_id)
    .bind(&email)
    .bind(&role)
    .bind(&token_hash)
    .fetch_one(&state.db)
    .await?;

    let ws_name: String = sqlx::query_scalar(
        "SELECT COALESCE(NULLIF(business_name, ''), NULLIF(name, ''), email) FROM builders WHERE id = $1",
    )
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?
    .unwrap_or_else(|| "Tertaut Workspace".to_string());

    let email_sent = match send_team_invite_email(
        &state.http,
        &state.config,
        &email,
        &ws_name,
        &role,
        &raw_token,
    )
    .await
    {
        Ok(sent) => sent,
        Err(err) => {
            tracing::warn!(%err, builder_id = %builder_id, "gagal mengirim email undangan tim");
            false
        }
    };

    let mut payload = json!({
        "ok": true,
        "emailSent": email_sent,
        "member": {
            "id": row.get::<Uuid, _>("id").to_string(),
            "email": row.get::<String, _>("member_email"),
            "role": row.get::<String, _>("role"),
            "status": row.get::<String, _>("status"),
            "createdAt": row.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
        }
    });
    if state.config.sandbox_mode {
        payload["inviteToken"] = json!(raw_token);
    }
    Ok(Json(payload))
}

pub async fn handle_accept_team_invite(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<AcceptTeamInviteReq>,
) -> Result<Json<Value>, AppError> {
    let uid = session
        .user
        .id
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("sesi pengguna tidak valid".into()))?;
    let email_verified = session
        .user
        .email_verified
        .typed()
        .ok()
        .copied()
        .unwrap_or(false);
    let user_email = session
        .user
        .email
        .typed()
        .ok()
        .and_then(|o| o.clone())
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Forbidden("akun tidak memiliki email terverifikasi".into()))?;
    if !email_verified {
        return Err(AppError::Forbidden(
            "verifikasi email Anda terlebih dahulu sebelum menerima undangan tim".into(),
        ));
    }

    let raw_token = req.token.trim();
    if raw_token.is_empty() {
        return Err(AppError::BadRequest("token undangan wajib diisi".into()));
    }
    let token_hash = hex::encode(Sha256::digest(raw_token.as_bytes()));

    let row = sqlx::query(
        r#"
        SELECT id, builder_id, member_email, role, status, invite_expires_at
        FROM builder_team_members
        WHERE invite_token_hash = $1
        LIMIT 1
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| {
        AppError::NotFound("token undangan tim tidak valid atau sudah digunakan".into())
    })?;

    let member_email: String = row.get("member_email");
    if !member_email.eq_ignore_ascii_case(&user_email) {
        return Err(AppError::Forbidden(
            "undangan ini ditujukan untuk alamat email lain".into(),
        ));
    }

    let expires_at: Option<chrono::DateTime<chrono::Utc>> = row.get("invite_expires_at");
    if expires_at.is_some_and(|exp| exp < chrono::Utc::now()) {
        return Err(AppError::BadRequest(
            "undangan tim telah kedaluwarsa".into(),
        ));
    }

    let invite_id: Uuid = row.get("id");
    let builder_id: Uuid = row.get("builder_id");
    let role: String = row.get("role");

    sqlx::query(
        r#"
        UPDATE builder_team_members
        SET status = 'ACTIVE',
            member_user_id = $2,
            accepted_at = NOW(),
            invite_token_hash = NULL,
            invite_expires_at = NULL
        WHERE id = $1
        "#,
    )
    .bind(invite_id)
    .bind(uid)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "accepted": true,
        "builderId": builder_id.to_string(),
        "role": role,
    })))
}

pub async fn handle_remove_team_member(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(member_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_team() {
        return Err(AppError::Forbidden(
            "hanya owner atau admin yang dapat menghapus anggota tim".into(),
        ));
    }
    let res = sqlx::query("DELETE FROM builder_team_members WHERE id = $1 AND builder_id = $2")
        .bind(member_id)
        .bind(access.builder_id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("anggota tim tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true })))
}
