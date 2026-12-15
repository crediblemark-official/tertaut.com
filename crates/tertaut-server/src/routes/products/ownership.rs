use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, request::Parts},
};
use better_auth::integrations::axum::{CurrentSession, OptionalSession};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema, error::AppError, services::billing_connectors::constant_time_eq,
    state::AppState,
};

#[derive(Debug, Clone)]
pub struct ProductAuthContext {
    pub builder_id: Uuid,
    pub is_test_mode: bool,
    pub via_api_key: bool,
    pub role: WorkspaceRole,
}

pub enum ProductAuth {
    Session(Box<CurrentSession<AppAuthSchema>>),
    ApiKey(String),
}

fn extract_api_key_from_headers(headers: &HeaderMap) -> Option<String> {
    if let Some(key) = headers
        .get("x-tertaut-api-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(key.to_string());
    }

    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| s.starts_with("tt_live_") || s.starts_with("tt_test_"))
        .map(ToString::to_string)
}

impl FromRequestParts<AppState> for ProductAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if let Some(api_key) = extract_api_key_from_headers(&parts.headers) {
            return Ok(Self::ApiKey(api_key));
        }
        let session = CurrentSession::<AppAuthSchema>::from_request_parts(parts, state)
            .await
            .map_err(|_| {
                AppError::Unauthorized(
                    "autentikasi diperlukan: login sesi atau kirim header x-tertaut-api-key".into(),
                )
            })?;
        Ok(Self::Session(Box::new(session)))
    }
}

impl ProductAuth {
    pub async fn authorize_product(
        &self,
        db: &PgPool,
        app_id: &str,
    ) -> Result<ProductAuthContext, AppError> {
        let clean_app_id = app_id.trim();
        match self {
            Self::Session(session) => {
                let access = resolve_workspace_access(db, session).await?;
                assert_product_owner(db, access.builder_id, clean_app_id).await?;
                Ok(ProductAuthContext {
                    builder_id: access.builder_id,
                    is_test_mode: false,
                    via_api_key: false,
                    role: access.role,
                })
            }
            Self::ApiKey(api_key) => {
                let row = sqlx::query(
                    "SELECT builder_id, api_key, COALESCE(test_api_key, '') AS test_api_key FROM projects WHERE id = $1 LIMIT 1",
                )
                .bind(clean_app_id)
                .fetch_optional(db)
                .await?;

                let Some(r) = row else {
                    return Err(AppError::NotFound(format!(
                        "produk '{clean_app_id}' tidak ditemukan"
                    )));
                };

                let builder_id: Uuid = r.get("builder_id");
                let live_key: String = r.get("api_key");
                let test_key: String = r.get("test_api_key");

                let matches_live = !live_key.is_empty()
                    && constant_time_eq(live_key.as_bytes(), api_key.as_bytes());
                let matches_test = !test_key.is_empty()
                    && constant_time_eq(test_key.as_bytes(), api_key.as_bytes());

                if !matches_live && !matches_test {
                    return Err(AppError::Unauthorized(
                        "TERTAUT_API_KEY tidak valid untuk produk ini".into(),
                    ));
                }

                Ok(ProductAuthContext {
                    builder_id,
                    is_test_mode: matches_test && !matches_live,
                    via_api_key: true,
                    role: WorkspaceRole::Developer,
                })
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceRole {
    Owner,
    Admin,
    Developer,
    Finance,
}

impl WorkspaceRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Developer => "developer",
            Self::Finance => "finance",
        }
    }

    pub fn from_db(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "admin" => Self::Admin,
            "finance" => Self::Finance,
            _ => Self::Developer,
        }
    }

    pub fn can_manage_team(self) -> bool {
        matches!(self, Self::Owner | Self::Admin)
    }

    pub fn can_manage_dev(self) -> bool {
        matches!(self, Self::Owner | Self::Admin | Self::Developer)
    }

    pub fn can_manage_finance(self) -> bool {
        matches!(self, Self::Owner | Self::Admin | Self::Finance)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WorkspaceAccess {
    pub builder_id: Uuid,
    pub role: WorkspaceRole,
}

pub async fn resolve_workspace_access_from_user(
    db: &PgPool,
    uid: &str,
    email: Option<&str>,
) -> Result<WorkspaceAccess, AppError> {
    let clean_uid = uid.trim();
    if clean_uid.is_empty() {
        return Err(AppError::Unauthorized("sesi pengguna tidak valid".into()));
    }
    let clean_email = email.map(str::trim).filter(|s| !s.is_empty());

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
    .bind(clean_email)
    .fetch_optional(db)
    .await?;

    if let Some(id) = existing {
        return Ok(WorkspaceAccess {
            builder_id: id,
            role: WorkspaceRole::Owner,
        });
    }

    let member_row = sqlx::query(
        r#"
        SELECT builder_id, role
        FROM builder_team_members
        WHERE status = 'ACTIVE'
          AND (member_user_id = $1 OR ($2::TEXT IS NOT NULL AND LOWER(member_email) = LOWER($2)))
        ORDER BY accepted_at DESC NULLS LAST, created_at DESC
        LIMIT 1
        "#,
    )
    .bind(clean_uid)
    .bind(clean_email)
    .fetch_optional(db)
    .await?;

    if let Some(r) = member_row {
        let builder_id: Uuid = r.get("builder_id");
        let role_str: String = r.get("role");
        return Ok(WorkspaceAccess {
            builder_id,
            role: WorkspaceRole::from_db(&role_str),
        });
    }

    let fallback_id = Uuid::parse_str(clean_uid)
        .unwrap_or_else(|_| Uuid::new_v5(&Uuid::NAMESPACE_OID, clean_uid.as_bytes()));
    Ok(WorkspaceAccess {
        builder_id: fallback_id,
        role: WorkspaceRole::Owner,
    })
}

pub async fn resolve_workspace_access(
    db: &PgPool,
    session: &CurrentSession<AppAuthSchema>,
) -> Result<WorkspaceAccess, AppError> {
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
    resolve_workspace_access_from_user(db, uid, email.as_deref()).await
}

pub async fn resolve_builder_id_from_user(
    db: &PgPool,
    uid: &str,
    email: Option<&str>,
) -> Result<Uuid, AppError> {
    Ok(resolve_workspace_access_from_user(db, uid, email)
        .await?
        .builder_id)
}

pub async fn resolve_builder_id(
    db: &PgPool,
    session: &CurrentSession<AppAuthSchema>,
) -> Result<Uuid, AppError> {
    Ok(resolve_workspace_access(db, session).await?.builder_id)
}

pub async fn is_session_product_member(
    db: &PgPool,
    session: &OptionalSession<AppAuthSchema>,
    app_id: &str,
) -> bool {
    let Some(sess) = &session.0 else {
        return false;
    };
    let Some(uid) = sess
        .user
        .id
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return false;
    };
    let email_verified = sess
        .user
        .email_verified
        .typed()
        .ok()
        .copied()
        .unwrap_or(false);
    let email = if email_verified {
        sess.user.email.typed().ok().and_then(|o| o.clone())
    } else {
        None
    };
    let Ok(access) = resolve_workspace_access_from_user(db, uid, email.as_deref()).await else {
        return false;
    };
    assert_product_owner(db, access.builder_id, app_id)
        .await
        .is_ok()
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
