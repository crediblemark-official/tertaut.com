use better_auth::integrations::axum::CurrentSession;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{auth::AppAuthSchema, error::AppError};

pub async fn resolve_builder_id_from_user(
    db: &PgPool,
    uid: &str,
    email: Option<&str>,
) -> Result<Uuid, AppError> {
    let clean_uid = uid.trim();
    if clean_uid.is_empty() {
        return Err(AppError::Unauthorized("sesi pengguna tidak valid".into()));
    }
    let existing: Option<Uuid> = sqlx::query_scalar(
        r#"
        SELECT id FROM builders
        WHERE user_id = $1
           OR ($2::TEXT IS NOT NULL AND LOWER(email) = LOWER($2))
        ORDER BY CASE WHEN user_id = $1 THEN 0 ELSE 1 END, created_at ASC
        LIMIT 1
        "#,
    )
    .bind(clean_uid)
    .bind(email.map(str::trim).filter(|s| !s.is_empty()))
    .fetch_optional(db)
    .await?;

    if let Some(id) = existing {
        return Ok(id);
    }

    Ok(Uuid::parse_str(clean_uid)
        .unwrap_or_else(|_| Uuid::new_v5(&Uuid::NAMESPACE_OID, clean_uid.as_bytes())))
}

pub async fn resolve_builder_id(
    db: &PgPool,
    session: &CurrentSession<AppAuthSchema>,
) -> Result<Uuid, AppError> {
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
    let email = if email_verified {
        session.user.email.typed().ok().and_then(|o| o.clone())
    } else {
        None
    };
    resolve_builder_id_from_user(db, uid, email.as_deref()).await
}

pub async fn assert_product_owner(
    db: &PgPool,
    builder_id: Uuid,
    app_id: &str,
) -> Result<(), AppError> {
    let owner: Option<Uuid> =
        sqlx::query_scalar("SELECT builder_id FROM projects WHERE id = $1 LIMIT 1")
            .bind(app_id.trim())
            .fetch_optional(db)
            .await?;

    match owner {
        Some(bid) if bid == builder_id => Ok(()),
        Some(_) => Err(AppError::Forbidden(
            "anda tidak memiliki akses ke produk ini".into(),
        )),
        None => Err(AppError::NotFound(format!(
            "produk '{app_id}' tidak ditemukan"
        ))),
    }
}

pub async fn assert_license_owner(
    db: &PgPool,
    builder_id: Uuid,
    license_id: &str,
) -> Result<String, AppError> {
    let row: Option<(String, Uuid)> = sqlx::query_as(
        "SELECT l.app_id, p.builder_id FROM licenses l JOIN projects p ON p.id = l.app_id WHERE l.id = $1 LIMIT 1",
    )
    .bind(license_id.trim())
    .fetch_optional(db)
    .await?;

    match row {
        Some((app_id, bid)) if bid == builder_id => Ok(app_id),
        Some(_) => Err(AppError::Forbidden(
            "anda tidak memiliki akses ke lisensi ini".into(),
        )),
        None => Err(AppError::NotFound("lisensi tidak ditemukan".into())),
    }
}
