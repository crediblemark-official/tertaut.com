<script setup lang="ts">
import { ref } from "vue";
import { syncUsage, trackUsage } from "../../../../crates/tauri-plugin-tertaut/guest-js";

const props = defineProps<{
  serverUrl: string;
  productId: string;
  licenseId: string | null;
  hwidHash: string;
  active: boolean;
  lang: "id" | "en";
}>();

const queuedCount = ref(0);
const syncing = ref(false);
const syncMsg = ref("");
const floatingMsg = ref("");
const updateMsg = ref("");
const platform = ref<"windows" | "macos" | "linux">("linux");

async function recordMetric(metric: string, delta: number) {
  try {
    queuedCount.value = await trackUsage(metric, delta);
    syncMsg.value =
      props.lang === "id"
        ? `Antrean: ${queuedCount.value} event`
        : `Queued: ${queuedCount.value} events`;
  } catch (e) {
    syncMsg.value = String(e);
  }
}

async function flushUsage() {
  syncing.value = true;
  try {
    const sent = await syncUsage();
    queuedCount.value = 0;
    syncMsg.value =
      props.lang === "id" ? `Terkirim ${sent} event ke server` : `Synced ${sent} events`;
  } catch (e) {
    syncMsg.value = String(e);
  } finally {
    syncing.value = false;
  }
}

async function sendFloating(action: "heartbeat" | "release") {
  if (!props.licenseId) return;
  floatingMsg.value = "...";
  try {
    const res = await fetch(`${props.serverUrl}/v1/licenses/floating/${action}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.productId,
        licenseKey: props.licenseId,
        hwid: props.hwidHash || "dev-hwid",
      }),
    });
    const data = await res.json();
    floatingMsg.value = res.ok
      ? `${action.toUpperCase()} OK (${JSON.stringify(data)})`
      : data?.message || `HTTP ${res.status}`;
  } catch (e) {
    floatingMsg.value = String(e);
  }
}

async function checkUpdates() {
  updateMsg.value = "...";
  try {
    const url = `${props.serverUrl}/v1/releases/check?appId=${encodeURIComponent(props.productId)}&platform=${platform.value}&currentVersion=1.0.0`;
    const res = await fetch(url);
    const data = await res.json();
    updateMsg.value = data?.updateAvailable
      ? `v${data.latestVersion} tersedia (${data.artifactUrl})`
      : props.lang === "id"
        ? "Aplikasi sudah versi terbaru"
        : "Already on latest version";
  } catch (e) {
    updateMsg.value = String(e);
  }
}
</script>

<template>
  <div class="grid">
    <section class="card">
      <h3>{{ lang === "id" ? "Meteran Penggunaan & Kredit" : "Usage Metering & Credits" }}</h3>
      <p class="muted">
        {{
          lang === "id"
            ? "Catat pemakaian lokal saat offline, lalu sinkronkan ke server."
            : "Queue local usage offline and sync to server."
        }}
      </p>
      <div class="row">
        <button class="btn" :disabled="!active" @click="recordMetric('exports', 1)">
          +1 Export
        </button>
        <button class="btn" :disabled="!active" @click="recordMetric('ai_calls', 5)">
          +5 AI Call
        </button>
        <button class="btn accent" :disabled="!active || syncing" @click="flushUsage">
          {{ syncing ? "..." : lang === "id" ? "Sinkronkan" : "Sync Usage" }}
        </button>
      </div>
      <p v-if="syncMsg" class="mono">{{ syncMsg }}</p>
    </section>

    <section class="card">
      <h3>{{ lang === "id" ? "Kursi Mengambang (Floating)" : "Floating Seat Session" }}</h3>
      <p class="muted">
        {{
          lang === "id"
            ? "Kirim heartbeat atau lepas kursi saat aplikasi ditutup."
            : "Send heartbeat or release seat on close."
        }}
      </p>
      <div class="row">
        <button class="btn" :disabled="!active" @click="sendFloating('heartbeat')">
          Heartbeat
        </button>
        <button class="btn" :disabled="!active" @click="sendFloating('release')">
          Release Seat
        </button>
      </div>
      <p v-if="floatingMsg" class="mono">{{ floatingMsg }}</p>
    </section>

    <section class="card">
      <h3>{{ lang === "id" ? "Pembaru Otomatis (Auto-Updater)" : "Auto-Updater Check" }}</h3>
      <div class="row">
        <select v-model="platform" class="input" style="max-width: 140px">
          <option value="windows">windows</option>
          <option value="macos">macos</option>
          <option value="linux">linux</option>
        </select>
        <button class="btn" @click="checkUpdates">
          {{ lang === "id" ? "Cek Pembaruan" : "Check Updates" }}
        </button>
      </div>
      <p v-if="updateMsg" class="mono">{{ updateMsg }}</p>
    </section>
  </div>
</template>
