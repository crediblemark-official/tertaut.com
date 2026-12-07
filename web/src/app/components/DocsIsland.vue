<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import AppIcon from "./AppIcon.vue";
import { copyText } from "../lib/api";

interface DocTab {
  id: "ts" | "rust" | "python" | "go" | "curl";
  label: string;
  install: string;
  filename: string;
}

interface EndpointRef {
  method: string;
  path: string;
  auth: string;
  desc: string;
}

const appIdInput = ref("app_studio_pro");
const publicKeyInput = ref("");
const baseUrlInput = ref("https://api.tertaut.id");
const activeLang = ref<DocTab["id"]>("ts");
const copiedLabel = ref("");
let copyTimer: any = null;

onMounted(() => {
  if (typeof window !== "undefined" && window.location?.origin) {
    baseUrlInput.value = window.location.origin;
  }
});

const docTabs: DocTab[] = [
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
    install: "HTTP REST · Client Aktivasi & S2S Server",
    filename: "terminal · HTTP API v1",
  },
];

const endpoints: EndpointRef[] = [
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
    path: "/v1/floating/heartbeat",
    auth: "App ID + License Key + HWID",
    desc: "Menyewa dan memperpanjang slot kursi aktif (floating seat) untuk lisensi concurrent/tim.",
  },
  {
    method: "POST",
    path: "/v1/floating/release",
    auth: "App ID + License Key + HWID",
    desc: "Melepaskan slot floating seat saat aplikasi ditutup atau sesi pengguna berakhir.",
  },
  {
    method: "POST",
    path: "/v1/airgap/exchange",
    auth: "Session Dashboard / File .ttreq",
    desc: "Menukar file tantangan offline (.ttreq) menjadi sertifikat lisensi offline (.ttlic) untuk lingkungan tanpa internet.",
  },
  {
    method: "POST",
    path: "/v1/webhooks/{provider}",
    auth: "Signature Provider",
    desc: "Menerima notifikasi pembayaran Midtrans, Xendit, Duitku, Stripe, LemonSqueezy, atau Paddle dan menerbitkan lisensi otomatis.",
  },
];

const activeTabMeta = computed(() => docTabs.find((t) => t.id === activeLang.value) || docTabs[0]);

const resolvedBase = computed(
  () => baseUrlInput.value.trim().replace(/\/$/, "") || "https://api.tertaut.id"
);
const resolvedAppId = computed(() => appIdInput.value.trim() || "app_studio_pro");
const resolvedPubKey = computed(
  () => publicKeyInput.value.trim() || "<TERTAUT_PUBLIC_KEY_ED25519>"
);

const codeSnippet = computed(() => {
  const origin = resolvedBase.value;
  const appId = resolvedAppId.value;
  const pubKey = resolvedPubKey.value;

  switch (activeLang.value) {
    case "ts":
      return `import { verifyEd25519LeaseOffline } from "@tertaut/sdk";

// 1. Aktivasi online di aplikasi client (tanpa API Key rahasia)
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

// 2. Simpan lease lokal & verifikasi offline (<1 ms tanpa internet)
const check = await verifyEd25519LeaseOffline(lease, {
  publicKeyB64: "${pubKey}",
  currentHwid: deviceFingerprint,
});
if (!check.valid) throw new Error(check.reason);`;

    case "rust":
      return `use serde_json::json;
use tertaut_sdk::verify_offline;

pub async fn activate_and_verify(license_key: &str, hwid: &str) -> Result<(), String> {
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

    let lease = serde_json::to_string(&res["lease"]).map_err(|e| e.to_string())?;
    verify_offline(&lease, "${pubKey}", hwid).map_err(|e| e.to_string())
}`;

    case "python":
      return `import json
import httpx
from tertaut import verify_lease_offline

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
      return `# 1. Client-Side: Aktivasi & ambil signed lease (tanpa API Key rahasia)
curl -X POST "${origin}/v1/licenses/activate" \\
  -H "Content-Type: application/json" \\
  -d '{
    "appId": "${appId}",
    "licenseKey": "TT-XXXX-XXXX-XXXX",
    "hwid": "device-sha256-fingerprint"
  }'

# 2. Backend S2S: Terbitkan lisensi otomatis dari server Anda (wajib API Key)
curl -X POST "${origin}/v1/licenses/issue" \\
  -H "Authorization: Bearer <TERTAUT_API_KEY>" \\
  -H "Content-Type: application/json" \\
  -d '{
    "appId": "${appId}",
    "customerEmail": "pembeli@perusahaan.id",
    "maxDevices": 2
  }'`;
  }
});

async function handleCopy(text: string, label: string) {
  const ok = await copyText(text);
  copiedLabel.value = ok ? `${label} disalin ke clipboard.` : `Gagal menyalin ${label}.`;
  clearTimeout(copyTimer);
  copyTimer = setTimeout(() => (copiedLabel.value = ""), 2500);
}
</script>

<template>
  <section class="mx-auto max-w-6xl space-y-10 px-4 py-12 sm:px-6">
    <!-- Hero -->
    <div
      class="flex flex-col justify-between gap-6 border-b border-zinc-900/15 pb-8 lg:flex-row lg:items-end"
    >
      <div class="max-w-2xl space-y-3">
        <span class="brutal-badge-amber">DOKUMENTASI &amp; QUICKSTART v1</span>
        <h1 class="text-3xl font-extrabold tracking-tight text-zinc-950 sm:text-4xl">
          Panduan Integrasi &amp; Quickstart Developer
        </h1>
        <p class="text-sm leading-relaxed text-zinc-600 sm:text-base">
          Hubungkan aplikasi desktop, CLI, plugin, atau backend SaaS Anda ke infrastruktur lisensi
          Tertaut dalam hitungan menit. Aktivasi online sekali, verifikasi Ed25519 offline
          <strong class="font-semibold text-zinc-950">&lt;1 ms</strong> di perangkat pengguna.
        </p>
      </div>
      <div class="flex flex-wrap gap-3">
        <a href="/dashboard/products" class="brutal-btn">
          <span>Ambil Kredensial di Dashboard</span>
          <AppIcon name="arrow-right" :size="14" />
        </a>
        <a href="/tools/" class="brutal-btn-secondary"> Buka Dev Tools </a>
      </div>
    </div>

    <!-- 3 Credentials Matrix -->
    <div class="space-y-3">
      <h2 class="text-sm font-bold uppercase tracking-wider text-zinc-500 font-mono">
        1. Pahami 3 Kredensial Produk
      </h2>
      <div
        class="grid grid-cols-1 divide-y divide-zinc-900/15 border-2 border-zinc-950 bg-white shadow-[3px_3px_0_#09090b] md:grid-cols-3 md:divide-x md:divide-y-0"
      >
        <div class="space-y-2 p-5">
          <div class="flex items-center justify-between gap-2">
            <span class="text-sm font-bold text-zinc-950">App ID</span>
            <span
              class="border border-zinc-950 bg-zinc-100 px-2 py-0.5 font-mono text-[10px] font-bold text-zinc-800"
            >
              PUBLIK · CLIENT
            </span>
          </div>
          <code class="block font-mono text-xs text-zinc-700">TERTAUT_APP_ID</code>
          <p class="text-xs leading-relaxed text-zinc-600">
            Pengenal unik produk untuk request
            <code class="font-mono">/v1/licenses/activate</code> dan URL Hosted Checkout (<code
              class="font-mono"
              >/pay/?app=...</code
            >). Aman ditanam di aplikasi client.
          </p>
        </div>

        <div class="space-y-2 p-5">
          <div class="flex items-center justify-between gap-2">
            <span class="text-sm font-bold text-zinc-950">Ed25519 Public Key</span>
            <span
              class="border border-zinc-950 bg-emerald-100 px-2 py-0.5 font-mono text-[10px] font-bold text-emerald-950"
            >
              OFFLINE VERIFY
            </span>
          </div>
          <code class="block font-mono text-xs text-zinc-700">TERTAUT_PUBLIC_KEY</code>
          <p class="text-xs leading-relaxed text-zinc-600">
            Kunci publik kriptografi yang ditanam di binary aplikasi untuk memvalidasi tanda tangan
            file/JSON lease secara offline tanpa perlu memanggil server.
          </p>
        </div>

        <div class="space-y-2 p-5">
          <div class="flex items-center justify-between gap-2">
            <span class="text-sm font-bold text-zinc-950">S2S Secret API Key</span>
            <span
              class="border border-zinc-950 bg-amber-200 px-2 py-0.5 font-mono text-[10px] font-bold text-zinc-950"
            >
              RAHASIA · BACKEND
            </span>
          </div>
          <code class="block font-mono text-xs text-zinc-700">TERTAUT_API_KEY</code>
          <p class="text-xs leading-relaxed text-zinc-600">
            Bearer token khusus backend S2S untuk menerbitkan lisensi otomatis dari server Anda.
            Jangan pernah menanam secret ini di binary desktop/mobile/web.
          </p>
        </div>
      </div>
    </div>

    <!-- Interactive Quickstart Playground -->
    <div class="space-y-4">
      <div class="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h2 class="text-sm font-bold uppercase tracking-wider text-zinc-500 font-mono">
            2. Interactive Quickstart &amp; Snippet SDK
          </h2>
          <p class="mt-1 text-xs text-zinc-600">
            Tempel App ID &amp; Ed25519 Public Key dari tab Ringkasan Dashboard untuk langsung
            menyalin kode siap pakai.
          </p>
        </div>
        <button
          type="button"
          @click="handleCopy(codeSnippet, `Snippet ${activeTabMeta.label}`)"
          class="brutal-btn-amber min-h-[38px]"
        >
          Salin Kode
        </button>
      </div>

      <!-- Optional credential prefill inputs -->
      <div
        class="grid grid-cols-1 gap-3 border-2 border-zinc-950 bg-white p-4 shadow-[2px_2px_0_#09090b] md:grid-cols-3"
      >
        <div>
          <label class="mb-1 block font-mono text-[11px] font-semibold uppercase text-zinc-500">
            Base URL Server
          </label>
          <input v-model="baseUrlInput" type="text" class="brutal-input font-mono text-xs" />
        </div>
        <div>
          <label class="mb-1 block font-mono text-[11px] font-semibold uppercase text-zinc-500">
            App ID (TERTAUT_APP_ID)
          </label>
          <input
            v-model="appIdInput"
            type="text"
            placeholder="app_studio_pro"
            class="brutal-input font-mono text-xs"
          />
        </div>
        <div>
          <label class="mb-1 block font-mono text-[11px] font-semibold uppercase text-zinc-500">
            Ed25519 Public Key (Opsional)
          </label>
          <input
            v-model="publicKeyInput"
            type="text"
            placeholder="Base64 public key dari Dashboard"
            class="brutal-input font-mono text-xs"
          />
        </div>
      </div>

      <div class="flex flex-wrap gap-1.5">
        <button
          v-for="tab in docTabs"
          :key="tab.id"
          type="button"
          @click="activeLang = tab.id"
          :class="activeLang === tab.id ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
          class="min-h-[36px] px-3 py-1 text-xs"
        >
          {{ tab.label }}
        </button>
      </div>

      <div class="overflow-hidden border-2 border-zinc-950 bg-zinc-950 shadow-[3px_3px_0_#09090b]">
        <div
          class="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-800 bg-zinc-900/70 px-4 py-2 font-mono text-[11px] text-zinc-300"
        >
          <span>{{ activeTabMeta.filename }}</span>
          <span class="text-amber-300">{{ activeTabMeta.install }}</span>
        </div>
        <pre
          class="overflow-x-auto p-4 font-mono text-xs leading-relaxed text-zinc-100"
        ><code>{{ codeSnippet }}</code></pre>
      </div>

      <p
        v-if="copiedLabel"
        class="border-2 border-zinc-950 bg-emerald-100 px-3 py-2 text-xs font-semibold text-zinc-950"
      >
        {{ copiedLabel }}
      </p>
    </div>

    <!-- Endpoint Reference -->
    <div class="space-y-3">
      <h2 class="text-sm font-bold uppercase tracking-wider text-zinc-500 font-mono">
        3. Referensi Endpoint Utama (API v1) &amp; Portal
      </h2>
      <div class="overflow-x-auto border-2 border-zinc-950 bg-white shadow-[3px_3px_0_#09090b]">
        <table class="w-full border-collapse text-left text-xs">
          <thead>
            <tr
              class="border-b-2 border-zinc-950 bg-zinc-50 font-mono text-[11px] uppercase text-zinc-600"
            >
              <th class="px-4 py-3">Method &amp; Path</th>
              <th class="px-4 py-3">Autentikasi</th>
              <th class="px-4 py-3">Kegunaan</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-zinc-900/15">
            <tr v-for="ep in endpoints" :key="ep.path" class="hover:bg-zinc-50/70">
              <td class="whitespace-nowrap px-4 py-3 font-mono font-semibold text-zinc-950">
                <span class="mr-2 border border-zinc-950 bg-amber-200 px-1.5 py-0.5 text-[10px]">
                  {{ ep.method }}
                </span>
                <span>{{ ep.path }}</span>
              </td>
              <td class="whitespace-nowrap px-4 py-3 font-mono text-[11px] text-zinc-700">
                {{ ep.auth }}
              </td>
              <td class="px-4 py-3 text-zinc-600">{{ ep.desc }}</td>
            </tr>
          </tbody>
        </table>
      </div>
      <p class="text-xs text-zinc-600">
        Untuk pembayaran instan tanpa koding backend, arahkan pembeli ke
        <code class="font-mono text-zinc-950">/pay/?app={app_id}</code> dan berikan link
        <a href="/portal/" class="font-semibold text-zinc-950 underline"
          >Customer Portal (/portal/)</a
        >
        agar pembeli dapat mengelola perangkat &amp; mengunduh sertifikat lisensi secara mandiri.
      </p>
    </div>
  </section>
</template>
