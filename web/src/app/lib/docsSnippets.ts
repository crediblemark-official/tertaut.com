export interface DocTab {
  id: "ts" | "rust" | "python" | "go" | "curl";
  label: string;
  install: string;
  filename: string;
}

export interface EndpointRef {
  method: string;
  path: string;
  auth: string;
  desc: string;
}

export const DOC_TABS: DocTab[] = [
  {
    id: "ts",
    label: "TypeScript / JS",
    install: "bun add @tertaut/sdk",
    filename: "src/license.ts · @tertaut/sdk",
  },
  {
    id: "rust",
    label: "Rust",
    install: "cargo add tertaut-sdk reqwest serde_json",
    filename: "src/main.rs · tertaut-sdk",
  },
  {
    id: "python",
    label: "Python",
    install: "pip install httpx cryptography  # + packages/sdk-python",
    filename: "license_check.py · tertaut",
  },
  {
    id: "go",
    label: "Go",
    install: "CGO_ENABLED=1 go build  # packages/sdk-go (tertaut-ffi)",
    filename: "license.go · tertaut-go",
  },
  {
    id: "curl",
    label: "cURL / Backend S2S",
    install: "HTTP REST · Client Aktivasi & S2S Server",
    filename: "terminal · HTTP API v1",
  },
];

export const DOC_ENDPOINTS: EndpointRef[] = [
  {
    method: "POST",
    path: "/v1/licenses/activate",
    auth: "Publik (App ID + License Key)",
    desc: "Aktivasi perangkat client, mencatat HWID, dan mengembalikan signed Ed25519 lease untuk cache offline.",
  },
  {
    method: "POST",
    path: "/v1/licenses/issue",
    auth: "Bearer <TERTAUT_API_KEY>",
    desc: "Penerbitan lisensi dari backend server-to-server (S2S) atau sistem order custom Anda.",
  },
  {
    method: "GET",
    path: "/v1/products/{app_id}/public-key",
    auth: "Publik",
    desc: "Mengambil Ed25519 public key Base64 versi terbaru untuk verifikasi tanda tangan lease di client.",
  },
  {
    method: "POST",
    path: "/v1/licenses/floating/heartbeat",
    auth: "License Key + HWID Hash",
    desc: "Menyewa dan memperpanjang slot kursi aktif (floating seat) untuk lisensi concurrent/tim.",
  },
  {
    method: "POST",
    path: "/v1/licenses/floating/release",
    auth: "License Key + HWID Hash + Lease Key",
    desc: "Melepaskan slot floating seat saat aplikasi ditutup atau sesi pengguna berakhir.",
  },
  {
    method: "POST",
    path: "/v1/licenses/airgap/exchange",
    auth: "Challenge Token (TAUT-REQ)",
    desc: "Menukar token tantangan offline (TAUT-REQ) menjadi token respons terenkripsi (TAUT-RES) untuk lingkungan tanpa internet.",
  },
  {
    method: "POST",
    path: "/v1/webhooks/{provider}/{app_id}",
    auth: "Signature Provider",
    desc: "Menerima notifikasi pembayaran Mayar.id, Xendit, Midtrans, Stripe, Polar.sh, Paddle, atau Creem.io dan menerbitkan lisensi otomatis.",
  },
];

export function buildDocSnippet(
  lang: DocTab["id"],
  origin: string,
  appId: string,
  pubKey: string
): string {
  switch (lang) {
    case "ts":
      return `import { verifyEd25519LeaseOffline } from "@tertaut/sdk";

// 1. Aktivasi online di aplikasi client (tanpa API Key rahasia)
const res = await fetch("${origin}/v1/licenses/activate", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({
    licenseKey: userLicenseKey,
    hwidHash: deviceFingerprint,
    deviceName: "Desktop Client",
    format: "json",
  }),
});
const { signedLease, publicKeyB64 } = await res.json();

// 2. Simpan signedLease lokal & verifikasi offline (<1 ms tanpa internet)
const check = await verifyEd25519LeaseOffline(signedLease, {
  publicKeyB64: publicKeyB64 || "${pubKey}",
  currentHwid: deviceFingerprint,
});
if (!check.valid) throw new Error(check.reason);`;

    case "rust":
      return `use serde_json::json;
use tertaut_sdk::TertautClient;

pub async fn activate_and_verify(license_key: &str, hwid: &str) -> Result<(), String> {
    let http = reqwest::Client::new();
    let res: serde_json::Value = http
        .post("${origin}/v1/licenses/activate")
        .json(&json!({
            "licenseKey": license_key,
            "hwidHash": hwid,
            "format": "json",
        }))
        .send().await.map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())?;

    let lease: tertaut_core::SignedLicenseLease =
        serde_json::from_value(res["signedLease"].clone()).map_err(|e| e.to_string())?;
    let sdk = TertautClient::new("${origin}", "${pubKey}");
    sdk.verify_offline(&lease, Some(hwid.to_string()), None)
        .map(|_| ())
        .map_err(|e| e.to_string())
}`;

    case "python":
      return `import httpx
from tertaut import verify_ed25519_lease_offline

resp = httpx.post(
    "${origin}/v1/licenses/activate",
    json={
        "licenseKey": user_license_key,
        "hwidHash": device_hwid,
        "format": "json",
    },
    timeout=10.0,
)
resp.raise_for_status()
data = resp.json()

verify_ed25519_lease_offline(
    signed_lease=data["signedLease"],
    public_key_b64=data.get("publicKeyB64") or "${pubKey}",
    current_hwid=device_hwid,
)`;

    case "go":
      return `package main

import (
\t"bytes"
\t"encoding/json"
\t"net/http"
\tsdk "github.com/crediblemark-official/tertaut.com/packages/sdk-go"
)

func verifyLicense(licenseKey, hwid string) error {
\tpayload, _ := json.Marshal(map[string]string{
\t\t"licenseKey": licenseKey, "hwidHash": hwid, "format": "json",
\t})
\tresp, err := http.Post("${origin}/v1/licenses/activate", "application/json", bytes.NewReader(payload))
\tif err != nil {
\t\treturn err
\t}
\tdefer resp.Body.Close()

\tvar out struct {
\t\tSignedLease  json.RawMessage \`json:"signedLease"\`
\t\tPublicKeyB64 string          \`json:"publicKeyB64"\`
\t}
\tif err := json.NewDecoder(resp.Body).Decode(&out); err != nil {
\t\treturn err
\t}
\t_, err = sdk.VerifyLeaseOfflineJSON(string(out.SignedLease), "${pubKey}", hwid)
\treturn err
}`;

    case "curl":
    default:
      return `# 1. Client-Side: Aktivasi & ambil signedLease (tanpa API Key rahasia)
curl -X POST "${origin}/v1/licenses/activate" \\
  -H "Content-Type: application/json" \\
  -d '{
    "licenseKey": "TT-XXXX-XXXX-XXXX",
    "hwidHash": "device-blake3-fingerprint",
    "format": "json"
  }'

# 2. Backend S2S: Terbitkan lisensi otomatis dari server Anda (wajib API Key)
curl -X POST "${origin}/v1/licenses/issue" \\
  -H "x-tertaut-api-key: <TERTAUT_API_KEY>" \\
  -H "Content-Type: application/json" \\
  -d '{
    "appId": "${appId}",
    "customerEmail": "pembeli@perusahaan.id",
    "maxSeats": 2
  }'`;
  }
}
