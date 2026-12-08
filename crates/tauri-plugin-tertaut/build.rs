const COMMANDS: &[&str] = &[
    "configure_client",
    "get_device_hwid",
    "activate_license",
    "verify_cached_license",
    "track_usage",
    "sync_usage",
    "clear_license",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
