use tauri_plugin_tertaut::TertautPluginConfig;

fn main() {
    let config = TertautPluginConfig {
        server_url: std::env::var("TERTAUT_SERVER_URL")
            .unwrap_or_else(|_| "http://localhost:3000".into()),
        product_id: std::env::var("TERTAUT_PRODUCT_ID")
            .unwrap_or_else(|_| "app_demo_tauri".into()),
        public_key_b64: std::env::var("TERTAUT_PUBLIC_KEY_B64")
            .unwrap_or_else(|_| "REPLACE_WITH_PRODUCT_ED25519_PUBLIC_KEY_B64".into()),
        lease_filename: "tertaut_lease.json".into(),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_tertaut::init(config))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
