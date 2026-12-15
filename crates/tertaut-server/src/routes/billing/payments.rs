use axum::{
    Json,
    extract::{FromRequestParts, Path, Query, State},
    http::{HeaderMap, request::Parts},
};
use better_auth::integrations::axum::CurrentSession;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::Sha256;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::resolve_workspace_access,
    services::{
        billing_connectors::{compute_mor_fee_for_channel, resolve_xendit_channel_rule},
        licensing::mask_api_key,
        package_proxy::validate_safe_external_url,
        tier_guard::{PlanTier, load_platform_settings, resolve_vendor_tier},
    },
    state::AppState,
};

type HmacSha256 = Hmac<Sha256>;

fn sanitize_http_return_url(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let parsed = reqwest::Url::parse(trimmed)
        .map_err(|_| AppError::BadRequest("return URL tidak valid".into()))?;
    match parsed.scheme() {
        "http" | "https" if parsed.host_str().is_some() => Ok(Some(parsed.to_string())),
        _ => Err(AppError::BadRequest(
            "return URL harus menggunakan skema http:// atau https://".into(),
        )),
    }
}

fn filter_safe_return_url(raw: Option<String>) -> Option<String> {
    raw.and_then(|s| sanitize_http_return_url(Some(&s)).ok().flatten())
}

pub enum ManagedPaymentAuth {
    Session(Box<CurrentSession<AppAuthSchema>>),
    ApiKey(String),
}

fn extract_mp_api_key(headers: &HeaderMap) -> Option<String> {
    for name in ["x-api-key", "x-tertaut-api-key"] {
        if let Some(val) = headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(val.to_string());
        }
    }
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| s.starts_with("mp_live_") || s.starts_with("mp_test_"))
        .map(ToString::to_string)
}

impl FromRequestParts<AppState> for ManagedPaymentAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if let Some(key) = extract_mp_api_key(&parts.headers) {
            return Ok(Self::ApiKey(key));
        }
        let session = CurrentSession::<AppAuthSchema>::from_request_parts(parts, state)
            .await
            .map_err(|_| {
                AppError::Unauthorized(
                    "autentikasi diperlukan: login sesi atau kirim header x-api-key".into(),
                )
            })?;
        Ok(Self::Session(Box::new(session)))
    }
}

pub struct ManagedAccount {
    pub id: String,
    pub builder_id: Uuid,
    pub live_api_key: String,
    pub test_api_key: String,
    pub mode: String,
    pub webhook_url: Option<String>,
    pub webhook_secret: String,
    pub webhook_token: String,
    pub success_return_url: Option<String>,
    pub cancel_return_url: Option<String>,
}

pub async fn ensure_managed_account(
    db: &PgPool,
    builder_id: Uuid,
) -> Result<ManagedAccount, AppError> {
    if let Some(r) = sqlx::query(
        r#"
        SELECT id, builder_id, live_api_key, test_api_key, mode, webhook_url, webhook_secret,
               webhook_token, success_return_url, cancel_return_url
        FROM managed_payment_accounts
        WHERE builder_id = $1
        LIMIT 1
        "#,
    )
    .bind(builder_id)
    .fetch_optional(db)
    .await?
    {
        return Ok(ManagedAccount {
            id: r.get("id"),
            builder_id: r.get("builder_id"),
            live_api_key: r.get("live_api_key"),
            test_api_key: r.get("test_api_key"),
            mode: r.get("mode"),
            webhook_url: r.get("webhook_url"),
            webhook_secret: r.get("webhook_secret"),
            webhook_token: r.get("webhook_token"),
            success_return_url: r.get("success_return_url"),
            cancel_return_url: r.get("cancel_return_url"),
        });
    }

    let id = format!("mpa_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let live_key = format!("mp_live_{}", Uuid::new_v4().simple());
    let test_key = format!("mp_test_{}", Uuid::new_v4().simple());
    let wh_secret = format!("whsec_{}", Uuid::new_v4().simple());
    let wh_token = format!("whtok_{}", Uuid::new_v4().simple());

    sqlx::query(
        r#"
        INSERT INTO managed_payment_accounts
            (id, builder_id, live_api_key, test_api_key, mode, webhook_secret, webhook_token)
        VALUES ($1, $2, $3, $4, 'sandbox', $5, $6)
        ON CONFLICT (builder_id) DO NOTHING
        "#,
    )
    .bind(&id)
    .bind(builder_id)
    .bind(&live_key)
    .bind(&test_key)
    .bind(&wh_secret)
    .bind(&wh_token)
    .execute(db)
    .await?;

    let r = sqlx::query(
        r#"
        SELECT id, builder_id, live_api_key, test_api_key, mode, webhook_url, webhook_secret,
               webhook_token, success_return_url, cancel_return_url
        FROM managed_payment_accounts
        WHERE builder_id = $1
        LIMIT 1
        "#,
    )
    .bind(builder_id)
    .fetch_one(db)
    .await?;

    Ok(ManagedAccount {
        id: r.get("id"),
        builder_id: r.get("builder_id"),
        live_api_key: r.get("live_api_key"),
        test_api_key: r.get("test_api_key"),
        mode: r.get("mode"),
        webhook_url: r.get("webhook_url"),
        webhook_secret: r.get("webhook_secret"),
        webhook_token: r.get("webhook_token"),
        success_return_url: r.get("success_return_url"),
        cancel_return_url: r.get("cancel_return_url"),
    })
}

async fn resolve_account_from_auth(
    db: &PgPool,
    auth: &ManagedPaymentAuth,
    requested_test_mode: Option<bool>,
) -> Result<(ManagedAccount, bool), AppError> {
    match auth {
        ManagedPaymentAuth::ApiKey(key) => {
            let r = sqlx::query(
                r#"
                SELECT id, builder_id, live_api_key, test_api_key, mode, webhook_url, webhook_secret,
                       webhook_token, success_return_url, cancel_return_url
                FROM managed_payment_accounts
                WHERE live_api_key = $1 OR test_api_key = $1
                LIMIT 1
                "#,
            )
            .bind(key)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| AppError::Unauthorized("API key Managed Payment tidak valid".into()))?;

            let test_key: String = r.get("test_api_key");
            let is_test = test_key == *key;
            let acct = ManagedAccount {
                id: r.get("id"),
                builder_id: r.get("builder_id"),
                live_api_key: r.get("live_api_key"),
                test_api_key: test_key,
                mode: r.get("mode"),
                webhook_url: r.get("webhook_url"),
                webhook_secret: r.get("webhook_secret"),
                webhook_token: r.get("webhook_token"),
                success_return_url: r.get("success_return_url"),
                cancel_return_url: r.get("cancel_return_url"),
            };
            Ok((acct, is_test))
        }
        ManagedPaymentAuth::Session(session) => {
            let access = resolve_workspace_access(db, session).await?;
            let acct = ensure_managed_account(db, access.builder_id).await?;
            let is_test = requested_test_mode.unwrap_or_else(|| acct.mode != "live");
            Ok((acct, is_test))
        }
    }
}

fn sign_mp_payload(secret: &str, body: &[u8]) -> String {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return String::new();
    };
    mac.update(body);
    hex::encode(mac.finalize().into_bytes())
}

struct MpWebhookTarget {
    builder_id: Uuid,
    payment_id: Option<String>,
    url: Option<String>,
    secret: String,
    token: String,
}

fn dispatch_mp_webhook(state: &AppState, target: MpWebhookTarget, event_type: String, data: Value) {
    let Some(url) = target.url.filter(|s| !s.trim().is_empty()) else {
        return;
    };
    let db = state.db.clone();
    let http = state.http.clone();
    let builder_id = target.builder_id;
    let payment_id = target.payment_id;
    let secret = target.secret;
    let token = target.token;
    tokio::spawn(async move {
        let delivery_id = Uuid::now_v7();
        let envelope = json!({
            "event_type": event_type,
            "data": data,
            "timestamp": Utc::now().to_rfc3339(),
        });
        let body_bytes = serde_json::to_vec(&envelope).unwrap_or_default();
        let sig = sign_mp_payload(&secret, &body_bytes);

        let (status_str, resp_code, err_msg) = match validate_safe_external_url(&url).await {
            Ok(safe_url) => match http
                .post(safe_url)
                .header("content-type", "application/json")
                .header("x-tertaut-signature", sig)
                .header("x-webhook-token", &token)
                .header("x-tertaut-event", &event_type)
                .timeout(std::time::Duration::from_secs(10))
                .body(body_bytes)
                .send()
                .await
            {
                Ok(resp) => {
                    let code = i32::from(resp.status().as_u16());
                    if resp.status().is_success() {
                        ("DELIVERED", Some(code), None)
                    } else {
                        ("FAILED", Some(code), Some(format!("HTTP {code}")))
                    }
                }
                Err(e) => ("FAILED", None, Some(e.to_string())),
            },
            Err(e) => ("FAILED", None, Some(e.to_string())),
        };

        let _ = sqlx::query(
            r#"
            INSERT INTO managed_payment_webhook_deliveries
                (id, builder_id, payment_id, event_type, target_url, payload, status, response_code, last_error)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(delivery_id)
        .bind(builder_id)
        .bind(payment_id)
        .bind(&event_type)
        .bind(&url)
        .bind(&envelope)
        .bind(status_str)
        .bind(resp_code)
        .bind(err_msg)
        .execute(&db)
        .await;
    });
}

pub async fn handle_get_managed_account(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    let acct = ensure_managed_account(&state.db, access.builder_id).await?;

    let delivery_rows = sqlx::query(
        r#"
        SELECT id, payment_id, event_type, target_url, status, response_code, last_error, created_at
        FROM managed_payment_webhook_deliveries
        WHERE builder_id = $1
        ORDER BY created_at DESC
        LIMIT 25
        "#,
    )
    .bind(acct.builder_id)
    .fetch_all(&state.db)
    .await?;

    let deliveries: Vec<Value> = delivery_rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "paymentId": r.get::<Option<String>, _>("payment_id"),
                "eventType": r.get::<String, _>("event_type"),
                "targetUrl": r.get::<String, _>("target_url"),
                "status": r.get::<String, _>("status"),
                "responseCode": r.get::<Option<i32>, _>("response_code"),
                "lastError": r.get::<Option<String>, _>("last_error"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({
        "account": {
            "id": acct.id,
            "mode": acct.mode,
            "liveApiKeyPreview": mask_api_key(&acct.live_api_key),
            "testApiKeyPreview": mask_api_key(&acct.test_api_key),
            "webhookUrl": acct.webhook_url,
            "webhookSecretPreview": mask_api_key(&acct.webhook_secret),
            "webhookTokenPreview": mask_api_key(&acct.webhook_token),
            "successReturnUrl": acct.success_return_url,
            "cancelReturnUrl": acct.cancel_return_url,
        },
        "deliveries": deliveries,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManagedAccountReq {
    pub mode: Option<String>,
    pub webhook_url: Option<String>,
    pub success_return_url: Option<String>,
    pub cancel_return_url: Option<String>,
}

pub async fn handle_update_managed_account(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpdateManagedAccountReq>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    let acct = ensure_managed_account(&state.db, access.builder_id).await?;

    let next_mode = req.mode.as_deref().and_then(|m| {
        let low = m.trim().to_ascii_lowercase();
        if low == "live" || low == "sandbox" {
            Some(low)
        } else {
            None
        }
    });
    if let Some(ref url) = req.webhook_url
        && !url.trim().is_empty()
    {
        let _ = validate_safe_external_url(url.trim()).await?;
    }
    if let Some(ref url) = req.success_return_url {
        let _ = sanitize_http_return_url(Some(url))?;
    }
    if let Some(ref url) = req.cancel_return_url {
        let _ = sanitize_http_return_url(Some(url))?;
    }

    let next_token = if acct.webhook_token.trim().is_empty()
        && req
            .webhook_url
            .as_deref()
            .map(str::trim)
            .is_some_and(|s| !s.is_empty())
    {
        Some(format!("whtok_{}", Uuid::new_v4().simple()))
    } else {
        None
    };

    let row = sqlx::query(
        r#"
        UPDATE managed_payment_accounts
        SET mode = COALESCE($2, mode),
            webhook_url = COALESCE($3, webhook_url),
            success_return_url = COALESCE($4, success_return_url),
            cancel_return_url = COALESCE($5, cancel_return_url),
            webhook_token = COALESCE($6, webhook_token),
            updated_at = NOW()
        WHERE id = $1
        RETURNING mode, webhook_url, success_return_url, cancel_return_url
        "#,
    )
    .bind(&acct.id)
    .bind(next_mode.as_deref())
    .bind(req.webhook_url.as_deref().map(str::trim))
    .bind(req.success_return_url.as_deref().map(str::trim))
    .bind(req.cancel_return_url.as_deref().map(str::trim))
    .bind(next_token.as_deref())
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "mode": row.get::<String, _>("mode"),
        "webhookUrl": row.get::<Option<String>, _>("webhook_url"),
        "successReturnUrl": filter_safe_return_url(row.get::<Option<String>, _>("success_return_url")),
        "cancelReturnUrl": filter_safe_return_url(row.get::<Option<String>, _>("cancel_return_url")),
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RotateMpKeyReq {
    pub kind: String,
}

pub async fn handle_rotate_managed_key(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<RotateMpKeyReq>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    let acct = ensure_managed_account(&state.db, access.builder_id).await?;
    let kind = req.kind.trim().to_ascii_lowercase();

    let (new_val, sql) = match kind.as_str() {
        "live" => (
            format!("mp_live_{}", Uuid::new_v4().simple()),
            "UPDATE managed_payment_accounts SET live_api_key = $2, updated_at = NOW() WHERE id = $1",
        ),
        "test" | "sandbox" => (
            format!("mp_test_{}", Uuid::new_v4().simple()),
            "UPDATE managed_payment_accounts SET test_api_key = $2, updated_at = NOW() WHERE id = $1",
        ),
        "webhook" => (
            format!("whsec_{}", Uuid::new_v4().simple()),
            "UPDATE managed_payment_accounts SET webhook_secret = $2, updated_at = NOW() WHERE id = $1",
        ),
        "webhook_token" => (
            format!("whtok_{}", Uuid::new_v4().simple()),
            "UPDATE managed_payment_accounts SET webhook_token = $2, updated_at = NOW() WHERE id = $1",
        ),
        _ => {
            return Err(AppError::BadRequest(
                "kind harus 'live', 'test', 'webhook', atau 'webhook_token'".into(),
            ));
        }
    };

    sqlx::query(sql)
        .bind(&acct.id)
        .bind(&new_val)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({
        "kind": kind,
        "key": new_val,
        "preview": mask_api_key(&new_val),
    })))
}

pub async fn handle_test_managed_webhook(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    let acct = ensure_managed_account(&state.db, access.builder_id).await?;
    let Some(url) = acct.webhook_url.filter(|s| !s.trim().is_empty()) else {
        return Err(AppError::BadRequest("Webhook URL belum diatur".into()));
    };
    let safe_url = validate_safe_external_url(&url).await?;
    let envelope = json!({
        "event_type": "payment.test",
        "data": {
            "payment_id": "mpay_test_preview",
            "order_id": "ORD-TEST-001",
            "amount": 50000,
            "currency": "IDR",
            "status": "test",
        },
        "timestamp": Utc::now().to_rfc3339(),
    });
    let body_bytes = serde_json::to_vec(&envelope).unwrap_or_default();
    let sig = sign_mp_payload(&acct.webhook_secret, &body_bytes);

    let (status_str, resp_code, err_msg) = match state
        .http
        .post(safe_url)
        .header("content-type", "application/json")
        .header("x-tertaut-signature", sig)
        .header("x-webhook-token", &acct.webhook_token)
        .header("x-tertaut-event", "payment.test")
        .timeout(std::time::Duration::from_secs(10))
        .body(body_bytes)
        .send()
        .await
    {
        Ok(resp) => {
            let code = i32::from(resp.status().as_u16());
            if resp.status().is_success() {
                ("DELIVERED", Some(code), None)
            } else {
                ("FAILED", Some(code), Some(format!("HTTP {code}")))
            }
        }
        Err(e) => ("FAILED", None, Some(e.to_string())),
    };

    let _ = sqlx::query(
        r#"
        INSERT INTO managed_payment_webhook_deliveries
            (id, builder_id, payment_id, event_type, target_url, payload, status, response_code, last_error)
        VALUES ($1, $2, NULL, 'payment.test', $3, $4, $5, $6, $7)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(acct.builder_id)
    .bind(&url)
    .bind(&envelope)
    .bind(status_str)
    .bind(resp_code)
    .bind(&err_msg)
    .execute(&state.db)
    .await;

    Ok(Json(json!({
        "status": status_str,
        "responseCode": resp_code,
        "lastError": err_msg,
    })))
}

#[derive(Deserialize)]
pub struct CreatePaymentReq {
    #[serde(alias = "orderId")]
    pub order_id: Option<String>,
    pub amount: i64,
    pub currency: Option<String>,
    #[serde(alias = "expiresInHours")]
    pub expires_in_hours: Option<i64>,
    #[serde(alias = "successReturnUrl")]
    pub success_return_url: Option<String>,
    #[serde(alias = "cancelReturnUrl")]
    pub cancel_return_url: Option<String>,
    #[serde(alias = "paymentMethodTypeCode", alias = "paymentMethod")]
    pub payment_method_type_code: Option<String>,
    pub description: Option<String>,
    #[serde(alias = "customerEmail")]
    pub customer_email: Option<String>,
    #[serde(alias = "testMode")]
    pub test_mode: Option<bool>,
}

pub async fn handle_create_payment(
    auth: ManagedPaymentAuth,
    State(state): State<AppState>,
    Json(req): Json<CreatePaymentReq>,
) -> Result<Json<Value>, AppError> {
    if req.amount <= 0 {
        return Err(AppError::BadRequest(
            "amount harus lebih besar dari 0".into(),
        ));
    }

    let (acct, is_test) = resolve_account_from_auth(&state.db, &auth, req.test_mode).await?;

    let currency = req
        .currency
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("IDR")
        .to_ascii_uppercase();
    let order_id = req
        .order_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    if let Some(ref oid) = order_id {
        let existing: Option<String> = sqlx::query_scalar(
            "SELECT id FROM managed_payments WHERE builder_id = $1 AND order_id = $2 LIMIT 1",
        )
        .bind(acct.builder_id)
        .bind(oid)
        .fetch_optional(&state.db)
        .await?;
        if existing.is_some() {
            return Err(AppError::Conflict(format!(
                "order_id '{oid}' sudah digunakan"
            )));
        }
    }

    let expires_in_hours = req.expires_in_hours.unwrap_or(24).clamp(1, 168);
    let expires_at = Utc::now() + Duration::hours(expires_in_hours);

    let tier = resolve_vendor_tier(&state.db, acct.builder_id)
        .await
        .unwrap_or(PlanTier::Free);
    let settings = load_platform_settings(&state.db).await.unwrap_or_default();
    let provider = req
        .payment_method_type_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("qris")
        .to_ascii_lowercase();
    if currency == "IDR"
        && let Some(rule) = resolve_xendit_channel_rule(&provider, &settings.xendit_fee_schedule)
        && req.amount < rule.min_amount_idr
    {
        return Err(AppError::BadRequest(format!(
            "nominal minimal untuk channel {provider} adalah Rp {}",
            rule.min_amount_idr
        )));
    }
    let fee_bps = if tier == PlanTier::Free {
        settings.mor_fee_bps
    } else {
        tier.mor_platform_fee_bps()
    };
    let (_, _, fee_cents) = compute_mor_fee_for_channel(
        req.amount,
        &currency,
        fee_bps,
        Some(&provider),
        &settings.xendit_fee_schedule,
    );
    let net_amount_cents = (req.amount - fee_cents).max(0);

    let payment_id = format!("mpay_{}", Uuid::now_v7());
    let base_url = state.config.better_auth_url.trim_end_matches('/');
    let payment_link_url = format!("{base_url}/pay-link/?id={payment_id}");

    // Managed Payment follows its own account/API-key mode. The server-wide
    // sandbox switch remains available to other systems, but must not override
    // this feature's independent LIVE/TEST selection.
    if !is_test {
        return Err(AppError::BadRequest(
            "Managed Payment LIVE belum tersedia. Gunakan mode TEST / sandbox.".into(),
        ));
    }
    let mode_str = "sandbox";
    let email = req
        .customer_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase);
    let success_url = sanitize_http_return_url(req.success_return_url.as_deref())?
        .or_else(|| filter_safe_return_url(acct.success_return_url));
    let cancel_url = sanitize_http_return_url(req.cancel_return_url.as_deref())?
        .or_else(|| filter_safe_return_url(acct.cancel_return_url));
    let description = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    sqlx::query(
        r#"
        INSERT INTO managed_payments
            (id, builder_id, order_id, description, customer_email, amount_cents, fee_cents,
             net_amount_cents, currency, provider, mode, status, payment_link_url,
             success_return_url, cancel_return_url, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'PENDING', $12, $13, $14, $15)
        "#,
    )
    .bind(&payment_id)
    .bind(acct.builder_id)
    .bind(order_id.as_deref())
    .bind(description)
    .bind(email.as_deref())
    .bind(req.amount)
    .bind(fee_cents)
    .bind(net_amount_cents)
    .bind(&currency)
    .bind(&provider)
    .bind(mode_str)
    .bind(&payment_link_url)
    .bind(success_url.as_deref())
    .bind(cancel_url.as_deref())
    .bind(expires_at)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "payment_id": payment_id,
        "order_id": order_id,
        "amount": req.amount,
        "fee": fee_cents,
        "net_amount": net_amount_cents,
        "currency": currency,
        "payment_link_url": payment_link_url,
        "status": "pending",
        "mode": mode_str,
        "expires_at": expires_at.to_rfc3339(),
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListPaymentsQuery {
    pub status: Option<String>,
    pub mode: Option<String>,
}

pub async fn handle_list_payments(
    auth: ManagedPaymentAuth,
    State(state): State<AppState>,
    Query(q): Query<ListPaymentsQuery>,
) -> Result<Json<Value>, AppError> {
    let (acct, is_test) = resolve_account_from_auth(&state.db, &auth, None).await?;

    let _ = sqlx::query(
        "UPDATE managed_payments SET status = 'EXPIRED' WHERE builder_id = $1 AND status = 'PENDING' AND expires_at < NOW()",
    )
    .bind(acct.builder_id)
    .execute(&state.db)
    .await;

    let rows = sqlx::query(
        r#"
        SELECT id, order_id, description, customer_email, amount_cents, fee_cents, net_amount_cents,
               currency, provider, payment_link_url, mode, status, source_app_id, created_at, paid_at, expires_at
        FROM managed_payments
        WHERE builder_id = $1
        ORDER BY created_at DESC
        LIMIT 100
        "#,
    )
    .bind(acct.builder_id)
    .fetch_all(&state.db)
    .await?;

    let status_filter = q.status.as_deref().map(|s| s.trim().to_ascii_uppercase());
    let mode_filter = q.mode.as_deref().map(|s| s.trim().to_ascii_lowercase());

    let payments: Vec<Value> = rows
        .into_iter()
        .filter(|r| {
            let st: String = r.get("status");
            let md: String = r.get("mode");
            if let Some(ref sf) = status_filter
                && !sf.is_empty()
                && st != *sf
            {
                return false;
            }
            if let Some(ref mf) = mode_filter
                && !mf.is_empty()
                && md != *mf
            {
                return false;
            }
            true
        })
        .map(|r| {
            let st: String = r.get("status");
            json!({
                "paymentId": r.get::<String, _>("id"),
                "orderId": r.get::<Option<String>, _>("order_id"),
                "description": r.get::<Option<String>, _>("description"),
                "customerEmail": r.get::<Option<String>, _>("customer_email"),
                "amount": r.get::<i64, _>("amount_cents"),
                "fee": r.get::<i64, _>("fee_cents"),
                "netAmount": r.get::<i64, _>("net_amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "provider": r.get::<String, _>("provider"),
                "paymentLinkUrl": r.get::<String, _>("payment_link_url"),
                "mode": r.get::<String, _>("mode"),
                "status": st.to_ascii_lowercase(),
                "sourceAppId": r.get::<Option<String>, _>("source_app_id"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                "paidAt": r.get::<Option<DateTime<Utc>>, _>("paid_at").map(|d| d.to_rfc3339()),
                "expiresAt": r.get::<DateTime<Utc>, _>("expires_at").to_rfc3339(),
            })
        })
        .collect();

    let bal_mode = mode_filter
        .as_deref()
        .filter(|m| !m.is_empty())
        .unwrap_or(if is_test { "sandbox" } else { "live" });

    let settled_cents: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(net_amount_cents), 0)::BIGINT
        FROM managed_payments
        WHERE builder_id = $1 AND mode = $2 AND currency = 'IDR' AND status = 'PAID' AND held = FALSE AND paid_at <= NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(acct.builder_id)
    .bind(bal_mode)
    .fetch_one(&state.db)
    .await?;

    let pending_cents: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(net_amount_cents), 0)::BIGINT
        FROM managed_payments
        WHERE builder_id = $1 AND mode = $2 AND currency = 'IDR' AND status = 'PAID' AND held = FALSE AND paid_at > NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(acct.builder_id)
    .bind(bal_mode)
    .fetch_one(&state.db)
    .await?;

    let held_cents: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(net_amount_cents), 0)::BIGINT
        FROM managed_payments
        WHERE builder_id = $1 AND mode = $2 AND currency = 'IDR' AND status = 'PAID' AND held = TRUE
        "#,
    )
    .bind(acct.builder_id)
    .bind(bal_mode)
    .fetch_one(&state.db)
    .await?;

    let payouts_cents: i64 = if bal_mode == "sandbox" {
        0
    } else {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(amount_cents), 0)::BIGINT FROM payout_requests WHERE user_id = $1 AND status IN ('PENDING', 'PROCESSING', 'PAID')",
        )
        .bind(acct.builder_id.to_string())
        .fetch_one(&state.db)
        .await?
    };

    Ok(Json(json!({
        "payments": payments,
        "balance": {
            "availableCents": (settled_cents - payouts_cents).max(0),
            "pendingCents": pending_cents.max(0),
            "heldCents": held_cents.max(0),
            "payoutsCents": payouts_cents.max(0),
        }
    })))
}

pub async fn handle_get_payment(
    auth: ManagedPaymentAuth,
    State(state): State<AppState>,
    Path(payment_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let (acct, _) = resolve_account_from_auth(&state.db, &auth, None).await?;
    let row = sqlx::query(
        r#"
        SELECT id, order_id, description, amount_cents, fee_cents, net_amount_cents, currency,
               payment_link_url, mode, status, paid_at, expires_at
        FROM managed_payments
        WHERE id = $1 AND builder_id = $2
        LIMIT 1
        "#,
    )
    .bind(&payment_id)
    .bind(acct.builder_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("pembayaran tidak ditemukan".into()))?;

    let mut status: String = row.get("status");
    let expires_at: DateTime<Utc> = row.get("expires_at");
    if status == "PENDING" && Utc::now() > expires_at {
        let updated = sqlx::query(
            "UPDATE managed_payments SET status = 'EXPIRED' WHERE id = $1 AND status = 'PENDING'",
        )
        .bind(&payment_id)
        .execute(&state.db)
        .await?
        .rows_affected();
        status = "EXPIRED".to_string();
        if updated > 0 {
            dispatch_mp_webhook(
                &state,
                MpWebhookTarget {
                    builder_id: acct.builder_id,
                    payment_id: Some(payment_id.clone()),
                    url: acct.webhook_url.clone(),
                    secret: acct.webhook_secret.clone(),
                    token: acct.webhook_token.clone(),
                },
                "payment.expired".into(),
                json!({
                    "payment_id": payment_id,
                    "order_id": row.get::<Option<String>, _>("order_id"),
                    "amount": row.get::<i64, _>("amount_cents"),
                    "currency": row.get::<String, _>("currency"),
                    "status": "expired",
                }),
            );
        }
    }

    Ok(Json(json!({
        "payment_id": row.get::<String, _>("id"),
        "order_id": row.get::<Option<String>, _>("order_id"),
        "description": row.get::<Option<String>, _>("description"),
        "amount": row.get::<i64, _>("amount_cents"),
        "fee": row.get::<i64, _>("fee_cents"),
        "net_amount": row.get::<i64, _>("net_amount_cents"),
        "currency": row.get::<String, _>("currency"),
        "payment_link_url": row.get::<String, _>("payment_link_url"),
        "status": status.to_ascii_lowercase(),
        "mode": row.get::<String, _>("mode"),
        "paid_at": row.get::<Option<DateTime<Utc>>, _>("paid_at").map(|d| d.to_rfc3339()),
        "expires_at": expires_at.to_rfc3339(),
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulatePaymentReq {
    pub outcome: String,
}

pub async fn handle_simulate_payment(
    auth: ManagedPaymentAuth,
    State(state): State<AppState>,
    Path(payment_id): Path<String>,
    Json(req): Json<SimulatePaymentReq>,
) -> Result<Json<Value>, AppError> {
    let (acct, _) = resolve_account_from_auth(&state.db, &auth, Some(true)).await?;
    let row = sqlx::query(
        r#"
        SELECT id, order_id, amount_cents, fee_cents, net_amount_cents, currency, mode, status
        FROM managed_payments
        WHERE id = $1 AND builder_id = $2
        LIMIT 1
        "#,
    )
    .bind(&payment_id)
    .bind(acct.builder_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("pembayaran tidak ditemukan".into()))?;

    let mode: String = row.get("mode");
    if mode != "sandbox" {
        return Err(AppError::Forbidden(
            "simulasi pembayaran hanya diizinkan pada transaksi mode sandbox".into(),
        ));
    }
    let current_status: String = row.get("status");
    if current_status != "PENDING" {
        return Err(AppError::BadRequest(format!(
            "transaksi sudah berstatus {}",
            current_status.to_ascii_lowercase()
        )));
    }

    let order_id: Option<String> = row.get("order_id");
    let amount: i64 = row.get("amount_cents");
    let fee: i64 = row.get("fee_cents");
    let net_amount: i64 = row.get("net_amount_cents");
    let currency: String = row.get("currency");
    let outcome = req.outcome.trim().to_ascii_lowercase();

    match outcome.as_str() {
        "paid" | "succeeded" | "completed" => {
            let res = sqlx::query(
                "UPDATE managed_payments SET status = 'PAID', paid_at = NOW() WHERE id = $1 AND builder_id = $2 AND status = 'PENDING'",
            )
            .bind(&payment_id)
            .bind(acct.builder_id)
            .execute(&state.db)
            .await?;
            if res.rows_affected() == 0 {
                return Err(AppError::BadRequest(
                    "transaksi sudah diproses sebelumnya".into(),
                ));
            }

            dispatch_mp_webhook(
                &state,
                MpWebhookTarget {
                    builder_id: acct.builder_id,
                    payment_id: Some(payment_id.clone()),
                    url: acct.webhook_url.clone(),
                    secret: acct.webhook_secret.clone(),
                    token: acct.webhook_token.clone(),
                },
                "payment.succeeded".into(),
                json!({
                    "payment_id": payment_id,
                    "order_id": order_id,
                    "amount": amount,
                    "fee": fee,
                    "net_amount": net_amount,
                    "currency": currency,
                    "status": "paid",
                    "mode": "sandbox",
                }),
            );
            Ok(Json(
                json!({ "ok": true, "paymentId": payment_id, "status": "paid" }),
            ))
        }
        "failed" => {
            let res = sqlx::query(
                "UPDATE managed_payments SET status = 'FAILED' WHERE id = $1 AND builder_id = $2 AND status = 'PENDING'",
            )
            .bind(&payment_id)
            .bind(acct.builder_id)
            .execute(&state.db)
            .await?;
            if res.rows_affected() == 0 {
                return Err(AppError::BadRequest(
                    "transaksi sudah diproses sebelumnya".into(),
                ));
            }

            dispatch_mp_webhook(
                &state,
                MpWebhookTarget {
                    builder_id: acct.builder_id,
                    payment_id: Some(payment_id.clone()),
                    url: acct.webhook_url.clone(),
                    secret: acct.webhook_secret.clone(),
                    token: acct.webhook_token.clone(),
                },
                "payment.failed".into(),
                json!({
                    "payment_id": payment_id,
                    "order_id": order_id,
                    "amount": amount,
                    "currency": currency,
                    "status": "failed",
                    "mode": "sandbox",
                }),
            );
            Ok(Json(
                json!({ "ok": true, "paymentId": payment_id, "status": "failed" }),
            ))
        }
        _ => Err(AppError::BadRequest(
            "outcome harus 'paid' atau 'failed'".into(),
        )),
    }
}

pub async fn handle_get_public_payment(
    State(state): State<AppState>,
    Path(payment_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = sqlx::query(
        r#"
        SELECT mp.id, mp.order_id, mp.description, mp.amount_cents, mp.currency, mp.provider,
               mp.mode, mp.status, mp.success_return_url, mp.cancel_return_url, mp.expires_at, mp.paid_at,
               b.name AS merchant_name
        FROM managed_payments mp
        LEFT JOIN builders b ON b.id = mp.builder_id
        WHERE mp.id = $1
        LIMIT 1
        "#,
    )
    .bind(&payment_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("tautan pembayaran tidak ditemukan".into()))?;

    let mut status: String = row.get("status");
    let expires_at: DateTime<Utc> = row.get("expires_at");
    if status == "PENDING" && Utc::now() > expires_at {
        let _ = sqlx::query(
            "UPDATE managed_payments SET status = 'EXPIRED' WHERE id = $1 AND status = 'PENDING'",
        )
        .bind(&payment_id)
        .execute(&state.db)
        .await;
        status = "EXPIRED".to_string();
    }

    Ok(Json(json!({
        "paymentId": row.get::<String, _>("id"),
        "merchantName": row.get::<Option<String>, _>("merchant_name").unwrap_or_else(|| "Merchant".into()),
        "orderId": row.get::<Option<String>, _>("order_id"),
        "description": row.get::<Option<String>, _>("description"),
        "amount": row.get::<i64, _>("amount_cents"),
        "currency": row.get::<String, _>("currency"),
        "provider": row.get::<String, _>("provider"),
        "mode": row.get::<String, _>("mode"),
        "status": status.to_ascii_lowercase(),
        "successReturnUrl": filter_safe_return_url(row.get::<Option<String>, _>("success_return_url")),
        "cancelReturnUrl": filter_safe_return_url(row.get::<Option<String>, _>("cancel_return_url")),
        "expiresAt": expires_at.to_rfc3339(),
        "paidAt": row.get::<Option<DateTime<Utc>>, _>("paid_at").map(|d| d.to_rfc3339()),
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicCompleteReq {
    pub payment_method: Option<String>,
    pub customer_email: Option<String>,
}

pub async fn handle_complete_public_payment(
    State(state): State<AppState>,
    Path(payment_id): Path<String>,
    Json(req): Json<PublicCompleteReq>,
) -> Result<Json<Value>, AppError> {
    let row = sqlx::query(
        r#"
        SELECT mp.id, mp.builder_id, mp.order_id, mp.amount_cents, mp.fee_cents, mp.net_amount_cents,
               mp.currency, mp.mode, mp.status, mp.success_return_url, mp.expires_at,
               a.webhook_url, a.webhook_secret, a.webhook_token
        FROM managed_payments mp
        JOIN managed_payment_accounts a ON a.builder_id = mp.builder_id
        WHERE mp.id = $1
        LIMIT 1
        "#,
    )
    .bind(&payment_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("tautan pembayaran tidak ditemukan".into()))?;

    let mode: String = row.get("mode");
    if mode != "sandbox" {
        return Err(AppError::Forbidden(
            "pembayaran instan hanya tersedia pada mode sandbox".into(),
        ));
    }
    let status: String = row.get("status");
    if status != "PENDING" {
        return Err(AppError::BadRequest(format!(
            "pembayaran sudah berstatus {}",
            status.to_ascii_lowercase()
        )));
    }
    let expires_at: DateTime<Utc> = row.get("expires_at");
    if Utc::now() > expires_at {
        return Err(AppError::BadRequest(
            "tautan pembayaran sudah kedaluwarsa".into(),
        ));
    }

    let method = req
        .payment_method
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("qris");
    let email = req
        .customer_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase);

    let res = sqlx::query(
        r#"
        UPDATE managed_payments
        SET status = 'PAID',
            provider = $2,
            customer_email = COALESCE($3, customer_email),
            paid_at = NOW()
        WHERE id = $1 AND status = 'PENDING'
        "#,
    )
    .bind(&payment_id)
    .bind(method)
    .bind(email.as_deref())
    .execute(&state.db)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::BadRequest(
            "pembayaran sudah diproses sebelumnya".into(),
        ));
    }

    let builder_id: Uuid = row.get("builder_id");
    let order_id: Option<String> = row.get("order_id");
    let amount: i64 = row.get("amount_cents");
    let fee: i64 = row.get("fee_cents");
    let net_amount: i64 = row.get("net_amount_cents");
    let currency: String = row.get("currency");
    let success_return_url =
        filter_safe_return_url(row.get::<Option<String>, _>("success_return_url"));
    let webhook_url: Option<String> = row.get("webhook_url");
    let webhook_secret: String = row.get("webhook_secret");
    let webhook_token: String = row.get("webhook_token");

    dispatch_mp_webhook(
        &state,
        MpWebhookTarget {
            builder_id,
            payment_id: Some(payment_id.clone()),
            url: webhook_url,
            secret: webhook_secret,
            token: webhook_token,
        },
        "payment.succeeded".into(),
        json!({
            "payment_id": payment_id,
            "order_id": order_id,
            "amount": amount,
            "fee": fee,
            "net_amount": net_amount,
            "currency": currency,
            "payment_method": method,
            "customer_email": email,
            "status": "paid",
            "mode": "sandbox",
        }),
    );

    Ok(Json(json!({
        "ok": true,
        "paymentId": payment_id,
        "status": "paid",
        "redirectUrl": success_return_url,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_return_url_rejects_unsafe_schemes() {
        assert!(sanitize_http_return_url(Some("javascript:alert(1)")).is_err());
        assert!(
            sanitize_http_return_url(Some("data:text/html,<script>alert(1)</script>")).is_err()
        );
        assert!(sanitize_http_return_url(Some("ftp://example.com/file")).is_err());
        assert!(sanitize_http_return_url(Some("not-a-url")).is_err());
        assert_eq!(sanitize_http_return_url(Some("   ")).unwrap(), None);
        assert_eq!(
            sanitize_http_return_url(Some("https://app.example.com/ok?a=1")).unwrap(),
            Some("https://app.example.com/ok?a=1".to_string())
        );
    }
}
