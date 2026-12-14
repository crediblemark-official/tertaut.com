use std::env;

const DEV_DEFAULT_AUTH_SECRET: &str = "tertaut-dev-secret-change-in-production-32chars-min";
const DEV_DEFAULT_DATABASE_URL: &str = "postgresql://postgres:postgres@localhost:5432/tertaut";

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub better_auth_secret: String,
    pub better_auth_url: String,
    pub web_dist_dir: String,
    pub resend_api_key: Option<String>,
    pub mail_from: String,
    pub email_reply_to: Option<String>,
    pub server_api_key: Option<String>,
    pub platform_xendit_secret_key: Option<String>,
    pub platform_xendit_webhook_token: Option<String>,
    pub polar_access_token: Option<String>,
    pub polar_api_base: String,
    pub polar_webhook_secret: Option<String>,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub sandbox_mode: bool,
    pub is_production: bool,
    pub cors_allowed_origins: Vec<String>,
    pub admin_emails: Vec<String>,
}

impl Config {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let app_env = env::var("APP_ENV")
            .or_else(|_| env::var("RUST_ENV"))
            .unwrap_or_else(|_| {
                if cfg!(debug_assertions) {
                    "development".into()
                } else {
                    "production".into()
                }
            })
            .to_ascii_lowercase();
        let is_production = matches!(app_env.as_str(), "production" | "prod");

        let database_url_env = env::var("DATABASE_URL")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let secret_env = env::var("BETTER_AUTH_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty());

        if is_production {
            if database_url_env.is_none() {
                panic!("DATABASE_URL must be explicitly set when APP_ENV/RUST_ENV=production");
            }
            match &secret_env {
                Some(sec) if sec != DEV_DEFAULT_AUTH_SECRET && sec.len() >= 32 => {}
                _ => {
                    panic!(
                        "BETTER_AUTH_SECRET must be set to a strong non-default secret (>= 32 chars) in production"
                    );
                }
            }
        }

        let better_auth_url =
            env::var("BETTER_AUTH_URL").unwrap_or_else(|_| "http://localhost:3000".into());

        let sandbox_mode = env::var("TERTAUT_SANDBOX_MODE")
            .ok()
            .map(|v| {
                matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes" | "on"
                )
            })
            .unwrap_or_else(|| !is_production);

        let mut cors_allowed_origins: Vec<String> = env::var("CORS_ALLOWED_ORIGINS")
            .ok()
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().trim_end_matches('/').to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        let base_origin = better_auth_url.trim_end_matches('/').to_string();
        if !base_origin.is_empty() && !cors_allowed_origins.contains(&base_origin) {
            cors_allowed_origins.push(base_origin);
        }

        let admin_emails: Vec<String> = env::var("ADMIN_EMAILS")
            .or_else(|_| env::var("ADMIN_EMAIL"))
            .ok()
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_ascii_lowercase())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        Self {
            port: env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3000),
            database_url: database_url_env.unwrap_or_else(|| DEV_DEFAULT_DATABASE_URL.into()),
            better_auth_secret: secret_env.unwrap_or_else(|| DEV_DEFAULT_AUTH_SECRET.into()),
            better_auth_url,
            web_dist_dir: env::var("WEB_DIST_DIR").unwrap_or_else(|_| "dist".into()),
            resend_api_key: env::var("RESEND_API_KEY")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            mail_from: env::var("MAIL_FROM")
                .unwrap_or_else(|_| "Tertaut <no-reply@mail.tertaut.com>".into()),
            email_reply_to: env::var("EMAIL_REPLY_TO")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            server_api_key: env::var("TERTAUT_API_KEY")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            platform_xendit_secret_key: env::var("PLATFORM_XENDIT_SECRET_KEY")
                .or_else(|_| env::var("XENDIT_SECRET_KEY"))
                .ok()
                .filter(|s| !s.trim().is_empty()),
            platform_xendit_webhook_token: env::var("PLATFORM_XENDIT_WEBHOOK_TOKEN")
                .or_else(|_| env::var("XENDIT_WEBHOOK_VERIFICATION_TOKEN"))
                .ok()
                .filter(|s| !s.trim().is_empty()),
            polar_access_token: env::var("POLAR_ACCESS_TOKEN")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            polar_api_base: env::var("POLAR_API_BASE")
                .ok()
                .map(|s| s.trim().trim_end_matches('/').to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    if sandbox_mode {
                        "https://sandbox-api.polar.sh/v1".into()
                    } else {
                        "https://api.polar.sh/v1".into()
                    }
                }),
            polar_webhook_secret: env::var("POLAR_WEBHOOK_SECRET")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            google_client_id: env::var("GOOGLE_CLIENT_ID")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            google_client_secret: env::var("GOOGLE_CLIENT_SECRET")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            sandbox_mode,
            is_production,
            cors_allowed_origins,
            admin_emails,
        }
    }
}
