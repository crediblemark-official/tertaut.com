use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HardwareSignals {
    pub motherboard_uuid: Option<String>,
    pub cpu_id: Option<String>,
    pub disk_serial: Option<String>,
    pub machine_id: Option<String>,
    pub os_family: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HwidFingerprint {
    pub primary_hash: String,
    pub component_hashes: Vec<String>,
}

fn normalize_signal(val: &str) -> Option<String> {
    let trimmed = val.trim().to_ascii_lowercase();
    if trimmed.is_empty()
        || trimmed == "unknown"
        || trimmed == "default string"
        || trimmed == "to be filled by o.e.m."
        || trimmed == "none"
    {
        return None;
    }
    Some(trimmed)
}

fn hash_component(label: &str, value: &str, salt: &str) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(salt.as_bytes());
    hasher.update(b":");
    hasher.update(label.as_bytes());
    hasher.update(b":");
    hasher.update(value.as_bytes());
    hasher.finalize().to_hex().to_string()
}

/// Computes a deterministic cross-platform HWID fingerprint resilient to OS updates.
pub fn compute_hwid_fingerprint(signals: &HardwareSignals, salt: &str) -> HwidFingerprint {
    let mut components = Vec::new();

    if let Some(mb) = signals.motherboard_uuid.as_deref().and_then(normalize_signal) {
        components.push(("mb", mb));
    }
    if let Some(cpu) = signals.cpu_id.as_deref().and_then(normalize_signal) {
        components.push(("cpu", cpu));
    }
    if let Some(disk) = signals.disk_serial.as_deref().and_then(normalize_signal) {
        components.push(("disk", disk));
    }
    if let Some(mid) = signals.machine_id.as_deref().and_then(normalize_signal) {
        components.push(("mid", mid));
    }

    let component_hashes: Vec<String> = components
        .iter()
        .map(|(k, v)| hash_component(k, v, salt))
        .collect();

    let mut primary = blake3::Hasher::new();
    primary.update(salt.as_bytes());
    primary.update(b"|");
    primary.update(signals.os_family.trim().to_ascii_lowercase().as_bytes());
    for h in &component_hashes {
        primary.update(b"|");
        primary.update(h.as_bytes());
    }

    HwidFingerprint {
        primary_hash: format!("hwid_{}", &primary.finalize().to_hex()[..32]),
        component_hashes,
    }
}

/// Verifies HWID either by exact primary hash or >=2 matching hardware component hashes
/// (allows tolerating single component / OS upgrade drift).
pub fn verify_hwid_match(expected_primary: &str, expected_components: &[String], actual: &HwidFingerprint) -> bool {
    if expected_primary == actual.primary_hash {
        return true;
    }
    if expected_components.is_empty() || actual.component_hashes.is_empty() {
        return false;
    }
    let matches = actual
        .component_hashes
        .iter()
        .filter(|h| expected_components.contains(h))
        .count();
    matches >= 2
}

/// Collects deterministic OS-level hardware signals without external C/C++ dependencies.
pub fn collect_hardware_signals() -> HardwareSignals {
    let os_family = std::env::consts::OS.to_string();

    #[cfg(target_os = "linux")]
    let (motherboard_uuid, cpu_id, disk_serial, machine_id) = {
        let mid = std::fs::read_to_string("/etc/machine-id")
            .ok()
            .or_else(|| std::fs::read_to_string("/var/lib/dbus/machine-id").ok());
        let mb = std::fs::read_to_string("/sys/class/dmi/id/product_uuid").ok();
        let cpu = std::fs::read_to_string("/proc/cpuinfo").ok().and_then(|txt| {
            txt.lines()
                .find(|l| l.starts_with("model name") || l.starts_with("Hardware"))
                .and_then(|l| l.split(':').nth(1))
                .map(|s| s.trim().to_string())
        });
        (mb, cpu, None, mid)
    };

    #[cfg(target_os = "macos")]
    let (motherboard_uuid, cpu_id, disk_serial, machine_id) = {
        let mid = std::process::Command::new("ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|txt| {
                txt.lines()
                    .find(|l| l.contains("IOPlatformUUID"))
                    .and_then(|l| l.split('"').nth(3))
                    .map(|s| s.to_string())
            });
        (mid.clone(), Some("apple-darwin".into()), None, mid)
    };

    #[cfg(target_os = "windows")]
    let (motherboard_uuid, cpu_id, disk_serial, machine_id) = {
        let mb = std::process::Command::new("wmic")
            .args(["csproduct", "get", "UUID"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|txt| txt.lines().nth(1).map(|s| s.trim().to_string()));
        (mb.clone(), None, None, mb)
    };

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    let (motherboard_uuid, cpu_id, disk_serial, machine_id) =
        (None::<String>, None::<String>, None::<String>, None::<String>);

    HardwareSignals {
        motherboard_uuid,
        cpu_id,
        disk_serial,
        machine_id,
        os_family,
    }
}
