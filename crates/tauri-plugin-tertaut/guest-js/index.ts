import { invoke } from "@tauri-apps/api/core";

export interface HwidFingerprint {
  primaryHash: string;
  signals: {
    motherboardUuid?: string;
    cpuId?: string;
    diskSerial?: string;
    machineId?: string;
    osFamily: string;
  };
}

export interface LicenseStatusDto {
  active: boolean;
  inGracePeriod: boolean;
  licenseId: string | null;
  features: string[];
  entitlements: Record<string, unknown>;
  expiresAt: string | null;
  hwidHash: string;
}

export async function getDeviceHwid(): Promise<HwidFingerprint> {
  return invoke("plugin:tertaut|get_device_hwid");
}

export async function activateLicense(
  licenseKey: string,
  deviceName?: string
): Promise<LicenseStatusDto> {
  return invoke("plugin:tertaut|activate_license", { licenseKey, deviceName });
}

export async function verifyCachedLicense(): Promise<LicenseStatusDto> {
  return invoke("plugin:tertaut|verify_cached_license");
}

export async function trackUsage(metricKey: string, delta = 1): Promise<number> {
  return invoke("plugin:tertaut|track_usage", { metricKey, delta });
}

export async function syncUsage(): Promise<number> {
  return invoke("plugin:tertaut|sync_usage");
}

export async function clearLicense(): Promise<void> {
  return invoke("plugin:tertaut|clear_license");
}
