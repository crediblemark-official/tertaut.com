use std::sync::Arc;

use better_auth::{
    AuthConfig, AuthSchema, BetterAuth,
    __private_core::BaseUrl,
    plugins::{EmailPasswordPlugin, SessionManagementPlugin},
    seaorm::{
        AuthEntity, Database, DatabaseConnection, SeaOrmStore,
        sea_orm::{self, ConnectionTrait, Schema, entity::prelude::*},
    },
};

use crate::config::Config;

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
    let mut auth_cfg = AuthConfig::new(&config.better_auth_secret);
    auth_cfg.base_url = BaseUrl::Static(config.better_auth_url.clone());
    auth_cfg.base_path = "/api/auth".to_string();

    let db = Database::connect(&config.database_url).await?;
    ensure_auth_tables(&db).await?;
    let store = SeaOrmStore::<AppAuthSchema>::new(auth_cfg.clone(), db);

    let auth = BetterAuth::<AppAuthSchema>::new(auth_cfg)
        .store(store)
        .plugin(EmailPasswordPlugin::new().enable_signup(true))
        .plugin(SessionManagementPlugin::new())
        .build()
        .await?;

    Ok(Arc::new(auth))
}

async fn ensure_auth_tables(db: &DatabaseConnection) -> Result<(), sea_orm::DbErr> {
    let schema = Schema::new(db.get_database_backend());
    for stmt in [
        schema.create_table_from_entity(user::Entity).if_not_exists().to_owned(),
        schema.create_table_from_entity(session::Entity).if_not_exists().to_owned(),
        schema.create_table_from_entity(account::Entity).if_not_exists().to_owned(),
        schema.create_table_from_entity(verification::Entity).if_not_exists().to_owned(),
    ] {
        let _ = db.execute(&stmt).await?;
    }
    Ok(())
}
