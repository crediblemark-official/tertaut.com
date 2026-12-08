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

    if let Some(mb) = signals
        .motherboard_uuid
        .as_deref()
        .and_then(normalize_signal)
    {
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

/// Computes a cross-SDK portable HWID using SHA-256 (`hwid_<32 hex chars>`)
/// matching the canonical format used by the Python and JVM SDKs:
/// `"{product_id}|{os_family}|{machine_id}"`.
pub fn compute_portable_hwid(product_id: &str, os_family: &str, machine_id: &str) -> String {
    use sha2::{Digest, Sha256};
    let raw = format!(
        "{}|{}|{}",
        product_id.trim(),
        os_family.trim().to_ascii_lowercase(),
        machine_id.trim()
    );
    let digest = Sha256::digest(raw.as_bytes());
    let mut hex_str = String::with_capacity(32);
    for byte in &digest[..16] {
        use std::fmt::Write;
        let _ = write!(hex_str, "{byte:02x}");
    }
    format!("hwid_{hex_str}")
}

/// Verifies HWID either by exact primary hash or >=2 matching hardware component hashes
/// (allows tolerating single component / OS upgrade drift).
pub fn verify_hwid_match(
    expected_primary: &str,
    expected_components: &[String],
    actual: &HwidFingerprint,
) -> bool {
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
        let cpu = std::fs::read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|txt| {
                txt.lines()
                    .find(|l| l.starts_with("model name") || l.starts_with("Hardware"))
                    .and_then(|l| l.split(':').nth(1))
                    .map(|s| s.trim().to_string())
            });
        (mb, cpu, None, mid)
    };

    #[cfg(target_os = "macos")]
    let (motherboard_uuid, cpu_id, disk_serial, machine_id) = {
        let ioreg_out = std::process::Command::new("ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok());
        let uuid = ioreg_out.as_deref().and_then(|txt| {
            txt.lines()
                .find(|l| l.contains("IOPlatformUUID"))
                .and_then(|l| l.split('"').nth(3))
                .map(|s| s.to_string())
        });
        let serial = ioreg_out.as_deref().and_then(|txt| {
            txt.lines()
                .find(|l| l.contains("IOPlatformSerialNumber"))
                .and_then(|l| l.split('"').nth(3))
                .map(|s| s.to_string())
        });
        (serial, Some("apple-darwin".into()), None, uuid)
    };

    #[cfg(target_os = "windows")]
    let (motherboard_uuid, cpu_id, disk_serial, machine_id) = {
        let mb = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance -ClassName Win32_ComputerSystemProduct).UUID",
            ])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let mid = std::process::Command::new("reg")
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\Cryptography",
                "/v",
                "MachineGuid",
            ])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|txt| {
                txt.lines()
                    .find(|l| l.contains("MachineGuid"))
                    .and_then(|l| l.split_whitespace().last())
                    .map(|s| s.to_string())
            });
        (mb, None, None, mid)
    };

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    let (motherboard_uuid, cpu_id, disk_serial, machine_id) = (
        None::<String>,
        None::<String>,
        None::<String>,
        None::<String>,
    );

    HardwareSignals {
        motherboard_uuid,
        cpu_id,
        disk_serial,
        machine_id,
        os_family,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VmDetectionResult {
    pub is_virtual_machine: bool,
    pub hypervisor_hint: Option<String>,
}

const VM_SIGNATURES: &[(&str, &str)] = &[
    ("qemu", "QEMU"),
    ("kvm", "KVM"),
    ("vmware", "VMware"),
    ("virtualbox", "VirtualBox"),
    ("vbox", "VirtualBox"),
    ("microsoft corporation", "Hyper-V"),
    ("hyper-v", "Hyper-V"),
    ("xen", "Xen"),
    ("parallels", "Parallels"),
    ("bhyve", "bhyve"),
    ("bochs", "Bochs"),
];

/// Detects common virtual machine / hypervisor signatures from hardware signals and OS DMI hints.
pub fn detect_virtual_machine(signals: &HardwareSignals) -> VmDetectionResult {
    let mut haystack = String::new();
    for field in [
        signals.motherboard_uuid.as_deref(),
        signals.cpu_id.as_deref(),
        signals.disk_serial.as_deref(),
        signals.machine_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        haystack.push(' ');
        haystack.push_str(&field.to_ascii_lowercase());
    }

    #[cfg(target_os = "linux")]
    for dmi_path in [
        "/sys/class/dmi/id/sys_vendor",
        "/sys/class/dmi/id/product_name",
        "/sys/class/dmi/id/board_vendor",
    ] {
        if let Ok(val) = std::fs::read_to_string(dmi_path) {
            haystack.push(' ');
            haystack.push_str(&val.to_ascii_lowercase());
        }
    }

    for (needle, label) in VM_SIGNATURES {
        if haystack.contains(needle) {
            return VmDetectionResult {
                is_virtual_machine: true,
                hypervisor_hint: Some((*label).to_string()),
            };
        }
    }

    VmDetectionResult {
        is_virtual_machine: false,
        hypervisor_hint: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_vm_signatures_when_present() {
        let vm = detect_virtual_machine(&HardwareSignals {
            motherboard_uuid: Some("VMware-56 4d".into()),
            cpu_id: Some("QEMU Virtual CPU".into()),
            disk_serial: None,
            machine_id: None,
            os_family: "linux".into(),
        });
        assert!(vm.is_virtual_machine);
        assert!(vm.hypervisor_hint.is_some());
    }

    #[test]
    fn portable_hwid_matches_cross_sdk_vector() {
        assert_eq!(
            compute_portable_hwid("prod_1", "linux", "abc123"),
            "hwid_c0f41c9cb4ec9b65bc7d081698b5f966"
        );
    }
}
