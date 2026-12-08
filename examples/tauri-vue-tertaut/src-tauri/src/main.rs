use serde::Serialize;
use tauri::State;
use tauri_plugin_tertaut::TertautPluginConfig;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeConfigDto {
    server_url: String,
    product_id: String,
    public_key_b64: String,
}

#[tauri::command]
fn get_runtime_config(cfg: State<'_, RuntimeConfigDto>) -> RuntimeConfigDto {
    cfg.inner().clone()
}

fn main() {
    let server_url = std::env::var("TERTAUT_SERVER_URL")
        .or_else(|_| std::env::var("TERTAUT_BASE_URL"))
        .unwrap_or_else(|_| "http://localhost:3000".into());
    let product_id = std::env::var("TERTAUT_PRODUCT_ID")
        .or_else(|_| std::env::var("TERTAUT_APP_ID"))
        .unwrap_or_else(|_| "app_demo_desktop".into());
    let public_key_b64 = std::env::var("TERTAUT_PUBLIC_KEY_B64")
        .or_else(|_| std::env::var("TERTAUT_PUBLIC_KEY"))
        .unwrap_or_else(|_| "REPLACE_WITH_PRODUCT_ED25519_PUBLIC_KEY_B64".into());

    let dto = RuntimeConfigDto {
        server_url: server_url.clone(),
        product_id: product_id.clone(),
        public_key_b64: public_key_b64.clone(),
    };

    let config = TertautPluginConfig {
        server_url,
        product_id,
        public_key_b64,
        lease_filename: "tertaut_lease.json".into(),
    };

    tauri::Builder::default()
        .manage(dto)
        .invoke_handler(tauri::generate_handler![get_runtime_config])
        .plugin(tauri_plugin_tertaut::init(config))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
