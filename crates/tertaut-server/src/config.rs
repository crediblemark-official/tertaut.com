use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub better_auth_secret: String,
    pub better_auth_url: String,
    pub web_dist_dir: String,
}

impl Config {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();
        Self {
            port: env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3000),
            database_url: env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgresql://tertautuser:doaayyjfjvbd1ml1@localhost:5432/tertautname".into()
            }),
            better_auth_secret: env::var("BETTER_AUTH_SECRET").unwrap_or_else(|_| {
                "tertaut-dev-secret-change-in-production-32chars-min".into()
            }),
            better_auth_url: env::var("BETTER_AUTH_URL")
                .unwrap_or_else(|_| "http://localhost:3000".into()),
            web_dist_dir: env::var("WEB_DIST_DIR").unwrap_or_else(|_| "dist".into()),
        }
    }
}
