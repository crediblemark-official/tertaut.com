use std::{future::Future, pin::Pin, sync::Arc};

use better_auth::{
    __private_core::BaseUrl,
    AuthConfig, AuthResult, AuthSchema, BetterAuth, FieldValue,
    plugins::{
        EmailPasswordPlugin, EmailVerificationPlugin, OAuthPlugin, PasswordManagementConfig,
        PasswordManagementPlugin, SendResetPassword, SendVerificationEmail,
        SessionManagementPlugin, oauth::OAuthProvider,
    },
    seaorm::{
        AuthEntity, Database, DatabaseConnection, SeaOrmStore,
        sea_orm::{self, ConnectionTrait, Schema, TransactionTrait, entity::prelude::*},
    },
};

use crate::{
    config::Config,
    services::email::{send_vendor_reset_password_email, send_vendor_verification_email},
};

struct ResendResetSender {
    http: reqwest::Client,
    config: Config,
}

impl SendResetPassword for ResendResetSender {
    fn send<'life0, 'life1, 'life2, 'life3, 'async_trait>(
        &'life0 self,
        user: &'life1 serde_json::Value,
        url: &'life2 str,
        _token: &'life3 str,
    ) -> Pin<Box<dyn Future<Output = AuthResult<()>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        'life2: 'async_trait,
        'life3: 'async_trait,
        Self: 'async_trait,
    {
        let email = user
            .get("email")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let url = url.to_string();
        let http = self.http.clone();
        let config = self.config.clone();
        Box::pin(async move {
            if let Some(email) = email {
                let _ = send_vendor_reset_password_email(&http, &config, &email, &url).await;
            }
            Ok(())
        })
    }
}

struct ResendVerifySender {
    http: reqwest::Client,
    config: Config,
}

impl SendVerificationEmail for ResendVerifySender {
    fn send<'life0, 'life1, 'life2, 'life3, 'async_trait>(
        &'life0 self,
        user: &'life1 FieldValue,
        url: &'life2 str,
        _token: &'life3 str,
    ) -> Pin<Box<dyn Future<Output = AuthResult<()>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        'life2: 'async_trait,
        'life3: 'async_trait,
        Self: 'async_trait,
    {
        let email = user
            .as_object()
            .and_then(|m| m.get("email").ok().flatten())
            .and_then(|v| v.as_str().map(str::to_string));
        let url = url.to_string();
        let http = self.http.clone();
        let config = self.config.clone();
        Box::pin(async move {
            if let Some(email) = email {
                let _ = send_vendor_verification_email(&http, &config, &email, &url).await;
            }
            Ok(())
        })
    }
}

mod user {
    use super::*;

    #[derive(Clone, Debug, serde::Serialize, DeriveEntityModel, AuthEntity)]
    #[auth(role = "user")]
    #[sea_orm(table_name = "user")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub name: Option<String>,
        pub email: Option<String>,
        pub email_verified: bool,
        pub image: Option<String>,
        pub created_at: DateTimeUtc,
        pub updated_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

mod session {
    use super::*;

    #[derive(Clone, Debug, serde::Serialize, DeriveEntityModel, AuthEntity)]
    #[auth(role = "session")]
    #[sea_orm(table_name = "session")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub expires_at: DateTimeUtc,
        pub token: String,
        pub created_at: DateTimeUtc,
        pub updated_at: DateTimeUtc,
        pub ip_address: Option<String>,
        pub user_agent: Option<String>,
        pub user_id: String,
        pub active: bool,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

mod account {
    use super::*;

    #[derive(Clone, Debug, serde::Serialize, DeriveEntityModel, AuthEntity)]
    #[auth(role = "account")]
    #[sea_orm(table_name = "account")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub account_id: String,
        pub provider_id: String,
        pub user_id: String,
        pub access_token: Option<String>,
        pub refresh_token: Option<String>,
        pub id_token: Option<String>,
        pub access_token_expires_at: Option<DateTimeUtc>,
        pub refresh_token_expires_at: Option<DateTimeUtc>,
        pub scope: Option<String>,
        pub password: Option<String>,
        pub created_at: DateTimeUtc,
        pub updated_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

mod verification {
    use super::*;

    #[derive(Clone, Debug, serde::Serialize, DeriveEntityModel, AuthEntity)]
    #[auth(role = "verification")]
    #[sea_orm(table_name = "verification")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub identifier: String,
        pub value: String,
        pub expires_at: DateTimeUtc,
        pub created_at: DateTimeUtc,
        pub updated_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub struct AppAuthSchema;

impl AuthSchema for AppAuthSchema {
    type User = user::Model;
    type Session = session::Model;
    type Account = account::Model;
    type Verification = verification::Model;
}

pub type TertautAuth = BetterAuth<AppAuthSchema>;

pub async fn init_auth(config: &Config) -> anyhow::Result<Arc<TertautAuth>> {
    // NOTE (Split-Origin Migration): Currently same-origin (tertaut.com -> tertaut_app:3000).
    // If frontend is later split to a separate origin from api.tertaut.com, configure
    // cookie domain (.tertaut.com) / SameSite=None; Secure and set CORS_ALLOWED_ORIGINS.
    let mut auth_cfg = AuthConfig::new(&config.better_auth_secret);
    auth_cfg.base_url = BaseUrl::Static(config.better_auth_url.clone());
    auth_cfg.base_path = "/api/auth".to_string();

    let db = Database::connect(&config.database_url).await?;
    ensure_auth_tables(&db).await?;
    let store = SeaOrmStore::<AppAuthSchema>::new(auth_cfg.clone(), db);

    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10))
        .build()?;
    let pw_cfg = PasswordManagementConfig {
        send_reset_password: Some(Arc::new(ResendResetSender {
            http: http.clone(),
            config: config.clone(),
        })),
        ..Default::default()
    };

    let mut builder = BetterAuth::<AppAuthSchema>::new(auth_cfg)
        .store(store)
        .plugin(EmailPasswordPlugin::new().enable_signup(true))
        .plugin(SessionManagementPlugin::new())
        .plugin(PasswordManagementPlugin::with_config(pw_cfg))
        .plugin(
            EmailVerificationPlugin::new().custom_send_verification_email(Arc::new(
                ResendVerifySender {
                    http,
                    config: config.clone(),
                },
            )),
        );

    if let (Some(cid), Some(csec)) = (
        config.google_client_id.as_deref(),
        config.google_client_secret.as_deref(),
    ) {
        builder = builder
            .plugin(OAuthPlugin::new().add_provider("google", OAuthProvider::google(cid, csec)));
    }

    let auth = builder.build().await?;

    Ok(Arc::new(auth))
}

async fn ensure_auth_tables(db: &DatabaseConnection) -> Result<(), sea_orm::DbErr> {
    let txn = db.begin().await?;
    let _ = txn
        .execute_unprepared("SELECT pg_advisory_xact_lock(73742881)")
        .await?;
    let schema = Schema::new(db.get_database_backend());
    for stmt in [
        schema
            .create_table_from_entity(user::Entity)
            .if_not_exists()
            .to_owned(),
        schema
            .create_table_from_entity(session::Entity)
            .if_not_exists()
            .to_owned(),
        schema
            .create_table_from_entity(account::Entity)
            .if_not_exists()
            .to_owned(),
        schema
            .create_table_from_entity(verification::Entity)
            .if_not_exists()
            .to_owned(),
    ] {
        let _ = txn.execute(&stmt).await?;
    }
    txn.commit().await?;
    Ok(())
}
