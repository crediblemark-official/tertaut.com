export type QuickstartLang = "ts" | "rust" | "python" | "go" | "curl";

export interface QuickstartTab {
  id: QuickstartLang;
  label: string;
  install: string;
  filename: string;
}

export const QUICKSTART_TABS: QuickstartTab[] = [
  {
    id: "ts",
    label: "TypeScript / JS",
    install: "bun add @tertaut/sdk",
    filename: "src/license-check.ts · @tertaut/sdk",
  },
  {
    id: "rust",
    label: "Rust",
    install: "cargo add tertaut-sdk serde_json reqwest",
    filename: "src/license.rs · tertaut-sdk",
  },
  {
    id: "python",
    label: "Python",
    install: "pip install tertaut-sdk httpx pynacl",
    filename: "license_check.py · tertaut-sdk",
  },
  {
    id: "go",
    label: "Go",
    install: "go get github.com/tertaut/sdk-go",
    filename: "license.go · sdk-go",
  },
  {
    id: "curl",
    label: "cURL / Backend S2S",
    install: "HTTP REST · Client Aktivasi & Backend Issue S2S",
    filename: "terminal · HTTP API v1",
  },
];

export function buildQuickstartSnippet(
  lang: QuickstartLang,
  opts: { origin: string; appId: string; pubKey: string; apiKey: string }
): string {
  const { origin, appId, pubKey, apiKey } = opts;
  switch (lang) {
    case "ts":
      return `import { verifyEd25519LeaseOffline } from "@tertaut/sdk";

// 1. Aktivasi online di aplikasi client (tanpa API key rahasia)
const res = await fetch("${origin}/v1/licenses/activate", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({
    appId: "${appId}",
    licenseKey: userLicenseKey,
    hwid: deviceFingerprint,
  }),
});
const { lease } = await res.json();

// 2. Verifikasi Ed25519 offline (<1 ms, tanpa internet)
const check = await verifyEd25519LeaseOffline(lease, {
  publicKeyB64: "${pubKey}",
  currentHwid: deviceFingerprint,
});
if (!check.valid) throw new Error(check.reason);`;

    case "rust":
      return `use serde_json::json;
use tertaut_sdk::verify_offline;

pub async fn activate_and_verify(license_key: &str, hwid: &str) -> Result<(), String> {
    // 1. Aktivasi online di client (hanya App ID + license key + HWID)
    let client = reqwest::Client::new();
    let res: serde_json::Value = client
        .post("${origin}/v1/licenses/activate")
        .json(&json!({
            "appId": "${appId}",
            "licenseKey": license_key,
            "hwid": hwid,
        }))
        .send().await.map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())?;

    // 2. Verifikasi offline Ed25519 menggunakan Public Key aplikasi
    let lease = serde_json::to_string(&res["lease"]).map_err(|e| e.to_string())?;
    verify_offline(&lease, "${pubKey}", hwid).map_err(|e| e.to_string())
}`;

    case "python":
      return `import json
import httpx
from tertaut import verify_lease_offline

# 1. Aktivasi online dari aplikasi desktop / CLI / AI agent
resp = httpx.post(
    "${origin}/v1/licenses/activate",
    json={
        "appId": "${appId}",
        "licenseKey": user_license_key,
        "hwid": device_hwid,
    },
    timeout=10.0,
)
resp.raise_for_status()
lease = resp.json()["lease"]

# 2. Verifikasi Ed25519 offline tanpa memanggil server
verify_lease_offline(
    lease_json=json.dumps(lease),
    public_key_b64="${pubKey}",
    current_hwid=device_hwid,
)`;

    case "go":
      return `package main

import (
\t"bytes"
\t"encoding/json"
\t"net/http"
\t"github.com/tertaut/sdk-go"
)

func verifyLicense(licenseKey, hwid string) error {
\tpayload, _ := json.Marshal(map[string]string{
\t\t"appId": "${appId}", "licenseKey": licenseKey, "hwid": hwid,
\t})
\tresp, err := http.Post("${origin}/v1/licenses/activate", "application/json", bytes.NewReader(payload))
\tif err != nil {
\t\treturn err
\t}
\tdefer resp.Body.Close()

\tvar out struct{ Lease json.RawMessage \`json:"lease"\` }
\tif err := json.NewDecoder(resp.Body).Decode(&out); err != nil {
\t\treturn err
\t}
\treturn sdk.VerifyOffline(out.Lease, "${pubKey}", hwid)
}`;

    case "curl":
    default:
      return `# A. Client-Side: Aktivasi Lisensi + Ambil Signed Lease (tanpa API key)
curl -X POST "${origin}/v1/licenses/activate" \\
  -H "Content-Type: application/json" \\
  -d '{
    "appId": "${appId}",
    "licenseKey": "TT-XXXX-XXXX-XXXX",
    "hwid": "device-sha256-fingerprint"
  }'

# B. Server-to-Server (S2S): Terbitkan Lisensi dari Backend Anda (wajib API Key)
curl -X POST "${origin}/v1/licenses/issue" \\
  -H "Authorization: Bearer ${apiKey}" \\
  -H "Content-Type: application/json" \\
  -d '{
    "appId": "${appId}",
    "customerEmail": "pembeli@perusahaan.id",
    "maxDevices": 2
  }'`;
  }
}
