<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import {
  activateLicense,
  clearLicense,
  configureClient,
  getDeviceHwid,
  verifyCachedLicense,
  type HwidFingerprint,
  type LicenseStatusDto,
} from "../../../crates/tauri-plugin-tertaut/guest-js";
import MeteringUpdaterPanel from "./components/MeteringUpdaterPanel.vue";
import AirgapProxyPanel from "./components/AirgapProxyPanel.vue";

const CONFIG_STORAGE_KEY = "tertaut_example_config";
const lang = ref<"id" | "en">("id");
const showConfig = ref(false);
const envPaste = ref("");
const configMsg = ref("");
const serverUrl = ref("http://localhost:3000");
const productId = ref("app_demo_desktop");
const publicKeyB64 = ref("");
const hwid = ref<HwidFingerprint | null>(null);
const status = ref<LicenseStatusDto | null>(null);
const licenseKey = ref("TT-DEMO-9012-A1B2");
const deviceName = ref("Studio Workstation");
const error = ref("");
const busy = ref(false);

const hasProDsp = computed(
  () =>
    Boolean(status.value?.active) &&
    (status.value!.features.includes("pro_dsp") ||
      Boolean((status.value!.entitlements as Record<string, any>)?.pro_dsp?.active))
);

async function loadPublicKey() {
  try {
    const res = await fetch(
      `${serverUrl.value}/v1/products/${encodeURIComponent(productId.value)}/public-key`
    );
    if (res.ok) {
      const data = await res.json();
      publicKeyB64.value = data.publicKeyB64 || "";
    }
  } catch {
    // ignore offline
  }
}

function parseEnvBlock() {
  for (const line of envPaste.value.split(/\r?\n/)) {
    const m = line.trim().match(/^([A-Z0-9_]+)\s*=\s*(.+)$/);
    if (!m) continue;
    const [, k, raw] = m;
    const v = raw.trim().replace(/^['"]|['"]$/g, "");
    if (k === "TERTAUT_BASE_URL" || k === "TERTAUT_SERVER_URL") serverUrl.value = v;
    if (k === "TERTAUT_APP_ID" || k === "TERTAUT_PRODUCT_ID") productId.value = v;
    if (k === "TERTAUT_PUBLIC_KEY" || k === "TERTAUT_PUBLIC_KEY_B64") publicKeyB64.value = v;
  }
}

async function applyRuntimeConfig() {
  if (envPaste.value.trim()) parseEnvBlock();
  localStorage.setItem(
    CONFIG_STORAGE_KEY,
    JSON.stringify({
      serverUrl: serverUrl.value,
      productId: productId.value,
      publicKeyB64: publicKeyB64.value,
    })
  );
  try {
    await configureClient(
      serverUrl.value.trim(),
      productId.value.trim(),
      publicKeyB64.value.trim()
    );
    status.value = await verifyCachedLicense();
  } catch {
    // ignore outside Tauri runtime
  }
  configMsg.value = lang.value === "id" ? "Konfigurasi diterapkan!" : "Configuration applied!";
  envPaste.value = "";
}

onMounted(async () => {
  try {
    const saved = localStorage.getItem(CONFIG_STORAGE_KEY);
    if (saved) {
      const parsed = JSON.parse(saved);
      if (parsed.serverUrl) serverUrl.value = parsed.serverUrl;
      if (parsed.productId) productId.value = parsed.productId;
      if (parsed.publicKeyB64) publicKeyB64.value = parsed.publicKeyB64;
      await configureClient(serverUrl.value, productId.value, publicKeyB64.value);
    } else {
      const cfg = await invoke<{ serverUrl: string; productId: string; publicKeyB64: string }>(
        "get_runtime_config"
      );
      serverUrl.value = cfg.serverUrl;
      productId.value = cfg.productId;
      publicKeyB64.value = cfg.publicKeyB64;
    }
  } catch {
    // Running in plain browser Vite preview without Tauri IPC
  }
  try {
    hwid.value = await getDeviceHwid();
    status.value = await verifyCachedLicense();
  } catch {
    // ignore if outside Tauri runtime
  }
  if (!publicKeyB64.value || publicKeyB64.value.startsWith("REPLACE_")) {
    await loadPublicKey();
  }
});

async function handleActivate() {
  if (!licenseKey.value.trim()) return;
  busy.value = true;
  error.value = "";
  try {
    status.value = await activateLicense(
      licenseKey.value.trim(),
      deviceName.value.trim() || "Desktop"
    );
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}

async function handleVerifyOffline() {
  error.value = "";
  try {
    status.value = await verifyCachedLicense();
  } catch (e) {
    error.value = String(e);
  }
}

async function handleDeactivate() {
  await clearLicense();
  status.value = await verifyCachedLicense();
}
</script>

<template>
  <main class="wrap">
    <header class="topbar">
      <div>
        <h1>Tertaut Desktop · {{ productId }}</h1>
        <p class="muted">
          {{ serverUrl }} · Ed25519 Key:
          {{ publicKeyB64 ? `${publicKeyB64.slice(0, 18)}...` : "—" }}
        </p>
      </div>
      <div class="row">
        <button class="btn" @click="showConfig = !showConfig">
          {{ showConfig ? (lang === "id" ? "Tutup .env" : "Close .env") : "Konfigurasi (.env)" }}
        </button>
        <div class="lang">
          <button :class="{ active: lang === 'id' }" @click="lang = 'id'">ID</button>
          <button :class="{ active: lang === 'en' }" @click="lang = 'en'">EN</button>
        </div>
      </div>
    </header>

    <section v-if="showConfig" class="card">
      <h3>{{ lang === "id" ? "Konfigurasi Produk (.env)" : "Product Configuration (.env)" }}</h3>
      <textarea
        v-model="envPaste"
        rows="4"
        class="input"
        placeholder="Tempel hasil 'Salin .env' dari dashboard (TERTAUT_BASE_URL, TERTAUT_APP_ID, TERTAUT_PUBLIC_KEY)..."
      />
      <div class="row">
        <input v-model="serverUrl" class="input" placeholder="http://localhost:3000" />
        <input v-model="productId" class="input" placeholder="app_..." />
      </div>
      <div class="row">
        <input v-model="publicKeyB64" class="input" placeholder="Ed25519 Public Key Base64" />
        <button class="btn accent" @click="applyRuntimeConfig">
          {{ lang === "id" ? "Simpan & Terapkan" : "Save & Apply" }}
        </button>
      </div>
      <p v-if="configMsg" class="mono">{{ configMsg }}</p>
    </section>

    <section class="card">
      <div class="head-row">
        <h2>
          {{
            lang === "id" ? "Status Lisensi & Ed25519 Offline" : "License & Ed25519 Offline Status"
          }}
        </h2>
        <span class="badge" :class="status?.active ? 'ok' : 'warn'">
          {{
            status?.active
              ? status.inGracePeriod
                ? "GRACE PERIOD"
                : "VERIFIED OFFLINE"
              : "UNACTIVATED"
          }}
        </span>
      </div>

      <div v-if="status?.active" class="space">
        <p>
          <strong>ID:</strong> <code>{{ status.licenseId }}</code> · <strong>Expires:</strong>
          <code>{{ status.expiresAt || "Lifetime" }}</code>
        </p>
        <p>
          <strong>Features / Entitlements:</strong>
          <code>{{ status.features.join(", ") || JSON.stringify(status.entitlements) }}</code>
        </p>
        <div class="gate" :class="hasProDsp ? 'ok' : 'warn'">
          {{
            hasProDsp
              ? lang === "id"
                ? "✓ Fitur Pro DSP Terbuka (Offline Gate)"
                : "✓ Pro DSP Unlocked (Offline Gate)"
              : "Locked"
          }}
        </div>
        <div class="row">
          <button class="btn" @click="handleVerifyOffline">
            {{ lang === "id" ? "Verifikasi Offline" : "Verify Offline" }}
          </button>
          <button class="btn danger" @click="handleDeactivate">
            {{ lang === "id" ? "Lepas Perangkat" : "Deactivate Device" }}
          </button>
        </div>
      </div>

      <form v-else @submit.prevent="handleActivate" class="space">
        <div class="row">
          <input v-model="licenseKey" class="input" placeholder="TT-DEMO-9012-A1B2" />
          <input
            v-model="deviceName"
            class="input"
            placeholder="Device Name"
            style="max-width: 190px"
          />
          <button type="submit" class="btn accent" :disabled="busy">
            {{ busy ? "..." : lang === "id" ? "Aktivasi" : "Activate" }}
          </button>
        </div>
        <p v-if="error" class="err">{{ error }}</p>
        <p class="muted">
          {{ lang === "id" ? "Belum punya lisensi?" : "Need a license?" }}
          <a :href="`${serverUrl}/pay/?app=${encodeURIComponent(productId)}`" target="_blank"
            >Checkout (/pay/)</a
          >
          ·
          <a :href="`${serverUrl}/portal/`" target="_blank">Customer Portal</a>
        </p>
      </form>
    </section>

    <section class="card">
      <h3>
        {{ lang === "id" ? "Sidik Jari Perangkat (HWID)" : "Device Hardware Fingerprint (HWID)" }}
      </h3>
      <p class="mono">Hash: {{ hwid?.primary_hash || status?.hwidHash || "—" }}</p>
      <p v-if="hwid" class="muted">
        {{
          lang === "id" ? "Komponen perangkat keras terdeteksi:" : "Detected hardware components:"
        }}
        {{ hwid.component_hashes?.length || 0 }}
      </p>
    </section>

    <MeteringUpdaterPanel
      :serverUrl="serverUrl"
      :productId="productId"
      :licenseId="status?.licenseId || null"
      :hwidHash="hwid?.primary_hash || status?.hwidHash || ''"
      :active="Boolean(status?.active)"
      :lang="lang"
    />

    <AirgapProxyPanel
      :serverUrl="serverUrl"
      :productId="productId"
      :licenseId="status?.licenseId || null"
      :hwidHash="hwid?.primary_hash || status?.hwidHash || ''"
      :lang="lang"
    />
  </main>
</template>

<style>
body {
  margin: 0;
  background: #f1f5f9;
  color: #020617;
  font-family: system-ui, sans-serif;
}
.wrap {
  max-width: 900px;
  margin: 24px auto;
  padding: 0 16px;
  display: grid;
  gap: 16px;
}
.topbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border: 2px solid #020617;
  background: #fff;
  padding: 14px 18px;
  box-shadow: 3px 3px 0 #020617;
}
.topbar h1 {
  margin: 0;
  font-size: 17px;
}
.card {
  border: 2px solid #020617;
  background: #fff;
  padding: 16px;
  box-shadow: 3px 3px 0 #020617;
  display: grid;
  gap: 10px;
}
.grid {
  display: grid;
  gap: 16px;
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
}
.head-row,
.row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
  justify-content: space-between;
}
.row {
  justify-content: flex-start;
}
.input {
  flex: 1;
  min-width: 140px;
  padding: 9px 10px;
  border: 2px solid #020617;
  font-family: monospace;
  font-size: 13px;
}
.btn {
  padding: 9px 12px;
  border: 2px solid #020617;
  background: #fff;
  font-weight: 700;
  font-size: 12px;
  cursor: pointer;
  box-shadow: 2px 2px 0 #020617;
}
.btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
.btn.accent {
  background: #fbbf24;
}
.btn.danger {
  background: #ffe4e6;
  color: #881337;
}
.lang {
  display: inline-flex;
  border: 2px solid #020617;
}
.lang button {
  border: 0;
  background: #fff;
  padding: 6px 10px;
  font-family: monospace;
  font-weight: 800;
  cursor: pointer;
}
.lang button.active {
  background: #fbbf24;
}
.badge {
  border: 2px solid #020617;
  padding: 3px 8px;
  font-family: monospace;
  font-size: 11px;
  font-weight: 800;
}
.badge.ok,
.gate.ok {
  background: #d1fae5;
  color: #065f46;
}
.badge.warn {
  background: #fef3c7;
}
.gate {
  border: 2px solid #020617;
  padding: 8px 12px;
  font-weight: 700;
  font-size: 13px;
}
.muted {
  margin: 0;
  font-size: 12px;
  color: #475569;
}
.mono {
  margin: 0;
  font-family: monospace;
  font-size: 12px;
  word-break: break-all;
}
.err {
  margin: 0;
  color: #dc2626;
  font-size: 12px;
  font-weight: 700;
}
.space {
  display: grid;
  gap: 10px;
}
</style>
