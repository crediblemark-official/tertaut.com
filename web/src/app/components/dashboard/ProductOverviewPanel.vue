<script setup lang="ts">
import { computed, ref } from "vue";
import AppIcon from "../AppIcon.vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../lib/api";

interface QuickstartTab {
  id: "ts" | "rust" | "python" | "go" | "curl";
  label: string;
  install: string;
  filename: string;
}

const props = defineProps<{
  appId: string;
  appType: string;
  priceCents?: number;
  currency?: string;
  activeLicensesCount: number;
  connectorsCount: number;
  publicKey: string;
  apiKeyPreview?: string;
  revealedApiKey?: string;
  sandboxMode?: boolean;
}>();

const emit = defineEmits<{
  copyKey: [];
  goLicenses: [];
  simulated: [msg: string];
  error: [msg: string];
  toast: [msg: string, variant?: "success" | "error"];
  apiKeyRotated: [payload: { apiKey: string; apiKeyPreview: string }];
}>();

const simulating = ref(false);
const rotatingApiKey = ref(false);
const confirmRotateApiKey = ref(false);
const activeLang = ref<QuickstartTab["id"]>("ts");

const quickstartTabs: QuickstartTab[] = [
  {
    id: "ts",
    label: "TypeScript / JS",
    install: "bun add @tertaut/sdk",
    filename: "src/license-check.ts · @tertaut/sdk",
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

const baseOrigin = computed(() => {
  if (typeof window !== "undefined" && window.location?.origin) {
    return window.location.origin;
  }
  return "https://api.tertaut.id";
});

const safePublicKey = computed(() => props.publicKey || "<TERTAUT_PUBLIC_KEY_ED25519>");
const effectiveApiKey = computed(() => props.revealedApiKey || "<TERTAUT_API_KEY>");
const displayApiKey = computed(() => props.revealedApiKey || props.apiKeyPreview || "tt_live_••••");

const activeTabMeta = computed(
  () => quickstartTabs.find((t) => t.id === activeLang.value) || quickstartTabs[0]
);

const envTemplate = computed(
  () =>
    `TERTAUT_BASE_URL=${baseOrigin.value}
TERTAUT_APP_ID=${props.appId}
TERTAUT_PUBLIC_KEY=${safePublicKey.value}
TERTAUT_API_KEY=${props.revealedApiKey || "<ganti_dengan_api_key_anda>"}`
);

const quickstartCode = computed(() => {
  const origin = baseOrigin.value;
  const appId = props.appId;
  const pubKey = safePublicKey.value;
  const apiKey = effectiveApiKey.value;

  switch (activeLang.value) {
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
});

async function copyField(value: string, label: string) {
  if (!value) {
    emit("toast", `${label} belum tersedia`, "error");
    return;
  }
  const ok = await copyText(value);
  emit("toast", ok ? `${label} disalin` : `Gagal menyalin ${label}`, ok ? "success" : "error");
}

async function rotateApiKey() {
  if (!confirmRotateApiKey.value) {
    confirmRotateApiKey.value = true;
    return;
  }
  rotatingApiKey.value = true;
  try {
    const data = await apiJson<{ appId: string; apiKey: string; apiKeyPreview: string }>(
      `/v1/products/${encodeURIComponent(props.appId)}/rotate-api-key`,
      { method: "POST" }
    );
    confirmRotateApiKey.value = false;
    emit("apiKeyRotated", {
      apiKey: data.apiKey,
      apiKeyPreview: data.apiKeyPreview,
    });
    emit("toast", "S2S API Key baru diterbitkan — segera simpan key di backend Anda");
  } catch (e: any) {
    emit("error", extractApiError(e?.message, "Gagal merotasi API Key"));
  } finally {
    rotatingApiKey.value = false;
  }
}

async function simulatePurchase() {
  simulating.value = true;
  try {
    const data = await apiJson<any>("/v1/checkout/complete", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: `pembeli.${Math.floor(Math.random() * 900 + 100)}@contoh.id`,
        paymentMethod: "qris",
      }),
    });
    emit("simulated", `Simulasi sandbox sukses: ${data.licenseKey || "lisensi terbit"}`);
  } catch (e: any) {
    emit("error", extractApiError(e?.message, "Gagal menjalankan simulasi"));
  } finally {
    simulating.value = false;
  }
}
</script>

<template>
  <section class="space-y-8">
    <!-- KPI Strip -->
    <div
      class="grid grid-cols-1 divide-y divide-zinc-900/15 border-2 border-zinc-950 bg-white shadow-[3px_3px_0_#09090b] sm:grid-cols-2 sm:divide-x sm:divide-y-0 lg:grid-cols-4"
    >
      <div class="p-4 sm:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Lisensi Aktif
        </div>
        <div class="mt-1 text-2xl font-bold tabular-nums text-zinc-950">
          {{ activeLicensesCount }}
        </div>
        <div class="mt-0.5 text-xs font-medium text-emerald-700">Siap verifikasi Ed25519</div>
      </div>
      <div class="p-4 sm:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Tipe &amp; Harga Default
        </div>
        <div class="mt-1 font-mono text-sm font-bold text-zinc-950">
          {{ formatCurrency(priceCents ?? 299000, currency || "IDR") }}
        </div>
        <div class="mt-0.5 font-mono text-xs text-zinc-500">{{ appType }}</div>
      </div>
      <div class="p-4 sm:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Konektor Aktif
        </div>
        <div class="mt-1 text-2xl font-bold tabular-nums text-zinc-950">
          {{ connectorsCount }}
        </div>
        <div class="mt-0.5 text-xs text-zinc-500">Dual-Track MoR</div>
      </div>
      <div class="flex flex-col justify-between p-4 sm:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Aksi Cepat
        </div>
        <div class="mt-2 flex flex-col gap-2">
          <button @click="emit('goLicenses')" class="brutal-btn-secondary w-full">
            <AppIcon name="zap" :size="14" />
            <span>Kelola Lisensi</span>
          </button>
          <a
            :href="`/pay/?app=${encodeURIComponent(appId)}`"
            target="_blank"
            class="brutal-btn w-full text-center"
          >
            Buka Hosted Checkout
          </a>
        </div>
      </div>
    </div>

    <!-- Sandbox Simulator -->
    <div
      v-if="sandboxMode"
      class="flex flex-wrap items-center justify-between gap-3 border-2 border-zinc-950 bg-sky-50 p-4 text-xs shadow-[2px_2px_0_#09090b]"
    >
      <div>
        <div class="flex items-center gap-2 font-bold text-zinc-950">
          <span class="brutal-badge-sandbox">SANDBOX</span>
          <span>Simulator Pembelian Lokal</span>
        </div>
        <p class="mt-0.5 text-zinc-600">
          Hanya aktif di mode sandbox untuk menguji penerbitan lisensi &amp; settlement ledger.
        </p>
      </div>
      <button
        type="button"
        @click="simulatePurchase"
        :disabled="simulating"
        class="brutal-btn-amber"
      >
        {{ simulating ? "Memproses..." : "Simulasi Pembelian" }}
      </button>
    </div>

    <!-- Unified Developer Credentials Card -->
    <div class="border-2 border-zinc-950 bg-white shadow-[3px_3px_0_#09090b]">
      <div
        class="flex flex-wrap items-center justify-between gap-3 border-b-2 border-zinc-950 bg-zinc-50 px-4 py-3 sm:px-5"
      >
        <div>
          <h2 class="flex items-center gap-2 text-sm font-bold text-zinc-950">
            <AppIcon name="key" :size="15" />
            <span>Kredensial Developer</span>
          </h2>
          <p class="mt-0.5 text-xs text-zinc-600">
            Semua identitas produk, public key offline client, dan secret S2S API key dalam satu
            tempat.
          </p>
        </div>
        <button
          type="button"
          @click="copyField(envTemplate, 'Template .env')"
          class="brutal-btn-secondary min-h-[36px] px-3 py-1"
        >
          Salin .env
        </button>
      </div>

      <div class="divide-y divide-zinc-900/15">
        <!-- 1. App ID -->
        <div
          class="flex flex-col gap-2 px-4 py-3.5 sm:flex-row sm:items-center sm:justify-between sm:px-5"
        >
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="text-xs font-bold text-zinc-950">App ID</span>
              <span
                class="border border-zinc-950 bg-zinc-100 px-1.5 py-0.5 font-mono text-[10px] font-bold text-zinc-700"
              >
                TERTAUT_APP_ID · PUBLIK
              </span>
            </div>
            <p class="mt-0.5 text-[11px] text-zinc-500">
              Aman ditanam di aplikasi desktop/CLI atau halaman checkout untuk aktivasi &amp;
              identifikasi produk.
            </p>
          </div>
          <div class="flex shrink-0 items-center gap-2">
            <code
              class="border border-zinc-300 bg-zinc-50 px-2.5 py-1.5 font-mono text-xs font-semibold text-zinc-900"
            >
              {{ appId }}
            </code>
            <button
              type="button"
              @click="copyField(appId, 'App ID')"
              class="brutal-btn-secondary min-h-[34px] px-3 py-1"
            >
              Salin
            </button>
          </div>
        </div>

        <!-- 2. Ed25519 Public Key -->
        <div
          class="flex flex-col gap-2 px-4 py-3.5 sm:flex-row sm:items-center sm:justify-between sm:px-5"
        >
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="text-xs font-bold text-zinc-950">Ed25519 Public Key</span>
              <span
                class="border border-zinc-950 bg-emerald-100 px-1.5 py-0.5 font-mono text-[10px] font-bold text-emerald-950"
              >
                TERTAUT_PUBLIC_KEY · VERIFIKASI OFFLINE
              </span>
            </div>
            <p class="mt-0.5 text-[11px] text-zinc-500">
              Ditanam di binary aplikasi client untuk memverifikasi tanda tangan lease secara
              offline (&lt;1 ms).
            </p>
          </div>
          <div class="flex min-w-0 items-center gap-2 sm:max-w-md">
            <code
              class="min-w-0 truncate border border-zinc-300 bg-zinc-50 px-2.5 py-1.5 font-mono text-xs text-zinc-900"
              :title="publicKey"
            >
              {{ publicKey || "Memuat public key..." }}
            </code>
            <button
              type="button"
              @click="emit('copyKey')"
              class="brutal-btn-secondary min-h-[34px] shrink-0 px-3 py-1"
            >
              Salin
            </button>
          </div>
        </div>

        <!-- 3. S2S Secret API Key -->
        <div class="space-y-2.5 px-4 py-3.5 sm:px-5">
          <div class="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
            <div class="min-w-0">
              <div class="flex items-center gap-2">
                <span class="text-xs font-bold text-zinc-950">S2S Secret API Key</span>
                <span
                  class="border border-zinc-950 bg-amber-200 px-1.5 py-0.5 font-mono text-[10px] font-bold text-zinc-950"
                >
                  TERTAUT_API_KEY · KHUSUS BACKEND
                </span>
              </div>
              <p class="mt-0.5 text-[11px] text-zinc-500">
                Jangan pernah ditanam di aplikasi client. Gunakan hanya di backend server Anda untuk
                menerbitkan atau mencabut lisensi via REST API.
              </p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
              <code
                :class="
                  revealedApiKey
                    ? 'border-zinc-950 bg-amber-100 font-bold'
                    : 'border-zinc-300 bg-zinc-50'
                "
                class="border px-2.5 py-1.5 font-mono text-xs text-zinc-900"
              >
                {{ displayApiKey }}
              </code>
              <button
                v-if="revealedApiKey"
                type="button"
                @click="copyField(revealedApiKey, 'S2S API Key')"
                class="brutal-btn-amber min-h-[34px] px-3 py-1"
              >
                Salin Key
              </button>
              <button
                type="button"
                @click="rotateApiKey"
                :disabled="rotatingApiKey"
                :class="confirmRotateApiKey ? 'brutal-btn-danger' : 'brutal-btn-secondary'"
                class="min-h-[34px] px-3 py-1"
              >
                {{
                  rotatingApiKey
                    ? "Merotasi..."
                    : confirmRotateApiKey
                      ? "Konfirmasi Regenerate"
                      : "Regenerate API Key"
                }}
              </button>
              <button
                v-if="confirmRotateApiKey"
                type="button"
                @click="confirmRotateApiKey = false"
                class="brutal-btn-secondary min-h-[34px] px-2.5 py-1"
              >
                Batal
              </button>
            </div>
          </div>
          <p
            v-if="confirmRotateApiKey"
            class="border border-rose-600 bg-rose-50 px-3 py-2 text-[11px] font-medium text-rose-900"
          >
            Merotasi API Key akan langsung menonaktifkan API Key lama di backend integrasi Anda.
            Klik "Konfirmasi Regenerate" untuk menerbitkan key baru.
          </p>
          <p
            v-else-if="revealedApiKey"
            class="border border-zinc-950 bg-amber-50 px-3 py-2 text-[11px] font-medium text-zinc-900"
          >
            API Key penuh ini hanya ditampilkan satu kali selama sesi aktif. Simpan ke `.env`
            backend Anda sebelum menutup halaman.
          </p>
        </div>
      </div>
    </div>

    <!-- Interactive Multi-Language SDK Quickstart -->
    <div class="space-y-3">
      <div class="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h2 class="text-sm font-bold text-zinc-950">Quickstart &amp; Integrasi SDK</h2>
          <p class="text-xs text-zinc-600">
            Alur standar: aktivasi online di
            <code class="font-mono">/v1/licenses/activate</code> lalu verifikasi Ed25519 offline di
            perangkat pengguna.
          </p>
        </div>
        <button
          type="button"
          @click="copyField(quickstartCode, `Snippet ${activeTabMeta.label}`)"
          class="brutal-btn-secondary min-h-[36px] px-3 py-1"
        >
          Salin Kode
        </button>
      </div>

      <!-- Language Tabs -->
      <div class="flex flex-wrap gap-1.5">
        <button
          v-for="tab in quickstartTabs"
          :key="tab.id"
          type="button"
          @click="activeLang = tab.id"
          :class="activeLang === tab.id ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
          class="min-h-[34px] px-3 py-1 text-xs"
        >
          {{ tab.label }}
        </button>
      </div>

      <!-- Code Container -->
      <div class="overflow-hidden border-2 border-zinc-950 bg-zinc-950 shadow-[3px_3px_0_#09090b]">
        <div
          class="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-800 bg-zinc-900/70 px-3.5 py-2 font-mono text-[11px] text-zinc-300"
        >
          <span>{{ activeTabMeta.filename }}</span>
          <span class="text-amber-300">{{ activeTabMeta.install }}</span>
        </div>
        <pre
          class="overflow-x-auto p-4 font-mono text-xs leading-relaxed text-zinc-100"
        ><code>{{ quickstartCode }}</code></pre>
      </div>
    </div>
  </section>
</template>
