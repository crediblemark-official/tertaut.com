use std::{sync::Arc, time::Duration};

use axum::extract::FromRef;
use sqlx::PgPool;

use crate::{auth::TertautAuth, config::Config};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Config,
    pub http: reqwest::Client,
    pub auth: Arc<TertautAuth>,
}

impl AppState {
    pub fn new(db: PgPool, config: Config, auth: Arc<TertautAuth>) -> Self {
        let http = reqwest::Client::builder()
            .user_agent("Tertaut-Server/3.0")
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(20))
            .build()
            .expect("reqwest client");
        Self {
            db,
            config,
            http,
            auth,
        }
    }
}

impl FromRef<AppState> for Arc<TertautAuth> {
    fn from_ref(state: &AppState) -> Self {
        state.auth.clone()
    }
}
