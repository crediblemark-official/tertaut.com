<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../lib/api";

const props = withDefaults(
  defineProps<{
    appId: string;
    mode?: "all" | "releases" | "webhooks" | "wallets" | "analytics" | "sso";
  }>(),
  { mode: "all" }
);

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const activeSub = ref<"releases" | "webhooks" | "wallets" | "analytics" | "sso">("releases");
const effectiveSub = computed(() => (props.mode !== "all" ? props.mode : activeSub.value));

// Releases (BETA)
const releases = ref<any[]>([]);
const relVersion = ref("");
const relPlatform = ref("windows");
const relUrl = ref("");
const relSha = ref("");
const relMaint = ref(true);
const relBusy = ref(false);

// Outbound Webhooks (BETA)
const webhooks = ref<any[]>([]);
const deliveries = ref<any[]>([]);
const whUrl = ref("");
const whFilter = ref("*");
const whBusy = ref(false);
const testingWhId = ref<string | null>(null);
const createdWhSecret = ref("");

// Credit Wallets (BETA)
const wallets = ref<any[]>([]);
const walletEmail = ref("");
const walletCredits = ref(100);
const walletBusy = ref(false);

// Analytics (BETA)
const analytics = ref<any>(null);

// SAML & SCIM (LAB)
const samlInfo = ref<any>(null);
const idpEntityId = ref("");
const idpSsoUrl = ref("");
const idpCert = ref("");
const samlEnabled = ref(false);
const samlBusy = ref(false);

const scimTokens = ref<any[]>([]);
const scimUsers = ref<any[]>([]);
const scimTokenLabel = ref("");
const newScimTokenPlain = ref("");
const scimUserEmail = ref("");
const scimUserName = ref("");
const scimBusy = ref(false);

async function loadAll() {
  const aid = encodeURIComponent(props.appId);
  try {
    const [r, w, d, wl, an, sm, st, su] = await Promise.all([
      apiJson(`/v1/releases?appId=${aid}`),
      apiJson(`/v1/outbound-webhooks?appId=${aid}`),
      apiJson(`/v1/outbound-webhooks/deliveries?appId=${aid}`),
      apiJson(`/v1/wallets?appId=${aid}`),
      apiJson(`/v1/analytics/summary?appId=${aid}`),
      apiJson("/v1/enterprise/saml/config"),
      apiJson("/v1/enterprise/scim/tokens"),
      apiJson("/v1/enterprise/scim/v2/Users"),
    ]);
    releases.value = r.releases || [];
    webhooks.value = w.webhooks || [];
    deliveries.value = d.deliveries || [];
    wallets.value = wl.wallets || [];
    analytics.value = an;
    samlInfo.value = sm;
    if (sm.config) {
      idpEntityId.value = sm.config.idpEntityId || "";
      idpSsoUrl.value = sm.config.idpSsoUrl || "";
      idpCert.value = sm.config.idpCertificatePem || "";
      samlEnabled.value = Boolean(sm.config.enabled);
    }
    scimTokens.value = st.tokens || [];
    scimUsers.value = su.Resources || [];
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memuat data Enterprise Lab"), "error");
  }
}

watch(() => props.appId, loadAll);
onMounted(loadAll);

async function createRelease() {
  relBusy.value = true;
  try {
    await apiJson("/v1/releases", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        version: relVersion.value.trim(),
        platform: relPlatform.value,
        artifactUrl: relUrl.value.trim(),
        sha256: relSha.value.trim() || undefined,
        requiresActiveMaintenance: relMaint.value,
      }),
    });
    relVersion.value = "";
    relUrl.value = "";
    relSha.value = "";
    emit("toast", "Rilis baru dipublikasikan");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal membuat rilis"), "error");
  } finally {
    relBusy.value = false;
  }
}

async function deleteRelease(id: string) {
  try {
    await apiJson(`/v1/releases/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "Rilis dihapus");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus rilis"), "error");
  }
}

async function createWebhook() {
  whBusy.value = true;
  createdWhSecret.value = "";
  try {
    const res = await apiJson<any>("/v1/outbound-webhooks", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        targetUrl: whUrl.value.trim(),
        eventFilter: whFilter.value.trim() || "*",
      }),
    });
    createdWhSecret.value = res.secret || "";
    whUrl.value = "";
    emit("toast", "Outbound webhook ditambahkan");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menambah webhook"), "error");
  } finally {
    whBusy.value = false;
  }
}

async function testWebhook(id: string) {
  testingWhId.value = id;
  try {
    const res = await apiJson<any>(`/v1/outbound-webhooks/${encodeURIComponent(id)}/test`, {
      method: "POST",
    });
    emit(
      "toast",
      `Test webhook: ${res.status}${res.responseCode ? ` (${res.responseCode})` : ""}`,
      res.status === "DELIVERED" ? "success" : "error"
    );
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menguji webhook"), "error");
  } finally {
    testingWhId.value = null;
  }
}

async function deleteWebhook(id: string) {
  try {
    await apiJson(`/v1/outbound-webhooks/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "Webhook dihapus");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus webhook"), "error");
  }
}

async function adjustWallet(op: "topup" | "debit") {
  if (!walletEmail.value.trim() || walletCredits.value <= 0) return;
  walletBusy.value = true;
  try {
    const res = await apiJson<any>(`/v1/wallets/${op}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: walletEmail.value.trim(),
        credits: walletCredits.value,
      }),
    });
    emit("toast", `Saldo kredit diperbarui: ${res.balanceCredits}`);
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memproses kredit"), "error");
  } finally {
    walletBusy.value = false;
  }
}

async function saveSamlConfig() {
  samlBusy.value = true;
  try {
    await apiJson("/v1/enterprise/saml/config", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        idpEntityId: idpEntityId.value.trim(),
        idpSsoUrl: idpSsoUrl.value.trim(),
        idpCertificatePem: idpCert.value.trim(),
        enabled: samlEnabled.value,
      }),
    });
    emit("toast", "Konfigurasi SAML IdP tersimpan");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menyimpan SAML"), "error");
  } finally {
    samlBusy.value = false;
  }
}

async function createScimToken() {
  if (!scimTokenLabel.value.trim()) return;
  scimBusy.value = true;
  newScimTokenPlain.value = "";
  try {
    const res = await apiJson<any>("/v1/enterprise/scim/tokens", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ label: scimTokenLabel.value.trim() }),
    });
    newScimTokenPlain.value = res.token || "";
    scimTokenLabel.value = "";
    emit("toast", "SCIM Bearer token diterbitkan");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal membuat SCIM token"), "error");
  } finally {
    scimBusy.value = false;
  }
}

async function deleteScimToken(id: string) {
  try {
    await apiJson(`/v1/enterprise/scim/tokens/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "SCIM token dicabut");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal mencabut token"), "error");
  }
}

async function createScimUser() {
  if (!scimUserEmail.value.trim()) return;
  scimBusy.value = true;
  try {
    await apiJson("/v1/enterprise/scim/v2/Users", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        userName: scimUserEmail.value.trim(),
        displayName: scimUserName.value.trim() || undefined,
      }),
    });
    scimUserEmail.value = "";
    scimUserName.value = "";
    emit("toast", "SCIM user ditambahkan");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menambah SCIM user"), "error");
  } finally {
    scimBusy.value = false;
  }
}

async function deleteScimUser(id: string) {
  try {
    await apiJson(`/v1/enterprise/scim/v2/Users/${encodeURIComponent(id)}`, {
      method: "DELETE",
    });
    emit("toast", "SCIM user dihapus");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus SCIM user"), "error");
  }
}

async function copyStr(val: string, label: string) {
  if (await copyText(val)) emit("toast", label);
}
</script>

<template>
  <section class="space-y-6">
    <div
      v-if="mode === 'all'"
      class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-900/15 pb-4"
    >
      <div>
        <div class="flex items-center gap-2">
          <h2 class="text-base font-bold text-zinc-950">Enterprise &amp; Automation Suite</h2>
          <span class="brutal-badge-beta">BETA</span>
          <span class="brutal-badge-lab">LAB</span>
        </div>
        <p class="mt-0.5 text-xs text-zinc-600">
          Fitur pengembangan aktif — siap diuji langsung dengan tanda kestabilan masing-masing.
        </p>
      </div>
      <div class="flex flex-wrap gap-2">
        <button
          v-for="t in [
            { id: 'releases', label: 'Releases', badge: 'BETA' },
            { id: 'webhooks', label: 'Outbound Webhooks', badge: 'BETA' },
            { id: 'wallets', label: 'Credit Wallets', badge: 'BETA' },
            { id: 'analytics', label: 'Analytics', badge: 'BETA' },
            { id: 'sso', label: 'SAML & SCIM', badge: 'LAB' },
          ]"
          :key="t.id"
          type="button"
          @click="activeSub = t.id as any"
          :class="activeSub === t.id ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
        >
          <span>{{ t.label }}</span>
          <span :class="t.badge === 'LAB' ? 'brutal-badge-lab' : 'brutal-badge-beta'">
            {{ t.badge }}
          </span>
        </button>
      </div>
    </div>

    <!-- 1. RELEASES & AUTO-UPDATER [BETA] -->
    <div v-if="effectiveSub === 'releases'" class="grid gap-6 lg:grid-cols-12">
      <form @submit.prevent="createRelease" class="brutal-card space-y-3 p-5 lg:col-span-5">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-bold text-zinc-950">Publikasi Rilis Baru</h3>
          <span class="brutal-badge-beta">BETA</span>
        </div>
        <div class="grid grid-cols-2 gap-2">
          <input v-model="relVersion" required placeholder="1.2.0" class="brutal-input font-mono" />
          <select v-model="relPlatform" class="brutal-input">
            <option value="windows">windows</option>
            <option value="macos">macos</option>
            <option value="linux">linux</option>
          </select>
        </div>
        <input
          v-model="relUrl"
          required
          type="url"
          placeholder="https://cdn.example.com/app-1.2.0.zip"
          class="brutal-input font-mono"
        />
        <input
          v-model="relSha"
          placeholder="SHA-256 checksum (opsional)"
          class="brutal-input font-mono"
        />
        <label class="flex items-center gap-2 text-xs text-zinc-700">
          <input type="checkbox" v-model="relMaint" />
          <span>Wajib lisensi / maintenance aktif</span>
        </label>
        <button type="submit" :disabled="relBusy" class="brutal-btn w-full">
          {{ relBusy ? "Menyimpan..." : "Terbitkan Rilis" }}
        </button>
      </form>

      <div class="brutal-card p-5 lg:col-span-7">
        <h3 class="mb-3 text-sm font-bold text-zinc-950">Daftar Rilis ({{ releases.length }})</h3>
        <p v-if="releases.length === 0" class="text-xs text-zinc-500">Belum ada rilis.</p>
        <div v-else class="divide-y divide-zinc-900/15 border border-zinc-900/20 text-xs">
          <div
            v-for="r in releases"
            :key="r.id"
            class="flex flex-wrap items-center justify-between gap-2 px-3 py-2.5"
          >
            <div class="min-w-0">
              <div class="font-mono font-bold text-zinc-950">
                v{{ r.version }} · {{ r.platform }}
              </div>
              <div class="truncate font-mono text-[11px] text-zinc-500">{{ r.artifactUrl }}</div>
            </div>
            <button
              type="button"
              @click="deleteRelease(r.id)"
              class="font-semibold text-rose-600 hover:underline"
            >
              Hapus
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- 2. OUTBOUND WEBHOOKS [BETA] -->
    <div v-else-if="effectiveSub === 'webhooks'" class="space-y-6">
      <div class="grid gap-6 lg:grid-cols-12">
        <form @submit.prevent="createWebhook" class="brutal-card space-y-3 p-5 lg:col-span-5">
          <div class="flex items-center justify-between">
            <h3 class="text-sm font-bold text-zinc-950">Tambah Webhook Outbound</h3>
            <span class="brutal-badge-beta">BETA</span>
          </div>
          <input
            v-model="whUrl"
            required
            type="url"
            placeholder="https://api.anda.com/webhooks/tertaut"
            class="brutal-input font-mono"
          />
          <input
            v-model="whFilter"
            placeholder="* atau license.issued,license.revoked"
            class="brutal-input font-mono"
          />
          <button type="submit" :disabled="whBusy" class="brutal-btn w-full">
            {{ whBusy ? "Menyimpan..." : "Simpan Webhook" }}
          </button>
          <div
            v-if="createdWhSecret"
            class="border-2 border-zinc-950 bg-amber-100 p-2.5 font-mono text-[11px]"
          >
            <div class="font-bold">HMAC Secret (simpan sekarang):</div>
            <div class="mt-1 flex items-center justify-between gap-2">
              <span class="truncate">{{ createdWhSecret }}</span>
              <button
                type="button"
                @click="copyStr(createdWhSecret, 'Secret disalin')"
                class="underline"
              >
                Salin
              </button>
            </div>
          </div>
        </form>

        <div class="brutal-card p-5 lg:col-span-7">
          <h3 class="mb-3 text-sm font-bold text-zinc-950">Endpoints ({{ webhooks.length }})</h3>
          <p v-if="webhooks.length === 0" class="text-xs text-zinc-500">
            Belum ada outbound webhook.
          </p>
          <div v-else class="divide-y divide-zinc-900/15 border border-zinc-900/20 text-xs">
            <div
              v-for="w in webhooks"
              :key="w.id"
              class="flex flex-wrap items-center justify-between gap-2 px-3 py-2.5"
            >
              <div class="min-w-0">
                <div class="truncate font-mono font-semibold text-zinc-950">{{ w.targetUrl }}</div>
                <div class="font-mono text-[11px] text-zinc-500">Filter: {{ w.eventFilter }}</div>
              </div>
              <div class="flex items-center gap-2">
                <button
                  type="button"
                  :disabled="testingWhId === w.id"
                  @click="testWebhook(w.id)"
                  class="brutal-btn-secondary min-h-[34px] px-2.5 py-1"
                >
                  {{ testingWhId === w.id ? "Mengirim..." : "Test Ping" }}
                </button>
                <button
                  type="button"
                  @click="deleteWebhook(w.id)"
                  class="font-semibold text-rose-600 hover:underline"
                >
                  Hapus
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div class="brutal-card p-5">
        <h3 class="mb-3 text-sm font-bold text-zinc-950">
          Riwayat Pengiriman ({{ deliveries.length }})
        </h3>
        <p v-if="deliveries.length === 0" class="text-xs text-zinc-500">
          Belum ada log pengiriman.
        </p>
        <div v-else class="overflow-x-auto border border-zinc-900/20 text-xs">
          <table class="w-full text-left">
            <thead
              class="border-b border-zinc-900/15 bg-zinc-50 font-mono text-[11px] uppercase text-zinc-500"
            >
              <tr>
                <th class="px-3 py-2">Event</th>
                <th class="px-3 py-2">Status</th>
                <th class="px-3 py-2">HTTP</th>
                <th class="px-3 py-2">Percobaan</th>
                <th class="px-3 py-2">Error</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-zinc-900/15 font-mono">
              <tr v-for="d in deliveries" :key="d.id">
                <td class="px-3 py-2">{{ d.eventType }}</td>
                <td class="px-3 py-2 font-bold">{{ d.status }}</td>
                <td class="px-3 py-2">{{ d.responseCode ?? "—" }}</td>
                <td class="px-3 py-2">{{ d.attempts }}x</td>
                <td class="px-3 py-2 text-rose-600">{{ d.lastError || "—" }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>

    <!-- 3. CREDIT WALLETS [BETA] -->
    <div v-else-if="effectiveSub === 'wallets'" class="grid gap-6 lg:grid-cols-12">
      <div class="brutal-card space-y-3 p-5 lg:col-span-5">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-bold text-zinc-950">Top-up / Debit Kredit</h3>
          <span class="brutal-badge-beta">BETA</span>
        </div>
        <input
          v-model="walletEmail"
          type="email"
          placeholder="pelanggan@email.com"
          class="brutal-input"
        />
        <input
          v-model.number="walletCredits"
          type="number"
          min="1"
          class="brutal-input font-mono"
        />
        <div class="grid grid-cols-2 gap-2">
          <button
            type="button"
            :disabled="walletBusy"
            @click="adjustWallet('topup')"
            class="brutal-btn"
          >
            + Top-Up
          </button>
          <button
            type="button"
            :disabled="walletBusy"
            @click="adjustWallet('debit')"
            class="brutal-btn-secondary"
          >
            - Debit
          </button>
        </div>
      </div>

      <div class="brutal-card p-5 lg:col-span-7">
        <h3 class="mb-3 text-sm font-bold text-zinc-950">Saldo Kredit ({{ wallets.length }})</h3>
        <p v-if="wallets.length === 0" class="text-xs text-zinc-500">Belum ada wallet kredit.</p>
        <div v-else class="divide-y divide-zinc-900/15 border border-zinc-900/20 text-xs">
          <div
            v-for="w in wallets"
            :key="w.id"
            class="flex items-center justify-between px-3 py-2.5"
          >
            <span class="font-medium text-zinc-900">{{ w.customerEmail }}</span>
            <span class="font-mono font-bold text-zinc-950">{{ w.balanceCredits }} credits</span>
          </div>
        </div>
      </div>
    </div>

    <!-- 4. ANALYTICS [BETA] -->
    <div v-else-if="effectiveSub === 'analytics'" class="brutal-card space-y-4 p-5">
      <div class="flex items-center justify-between">
        <h3 class="text-sm font-bold text-zinc-950">Ringkasan Metrik 30 Hari Terakhir</h3>
        <span class="brutal-badge-beta">BETA</span>
      </div>
      <div class="grid gap-4 sm:grid-cols-4 text-xs">
        <div class="border border-zinc-900/20 bg-zinc-50 p-4">
          <div class="font-mono text-[11px] text-zinc-500">MTR IDR (30h)</div>
          <div class="mt-1 font-mono text-lg font-bold text-zinc-950">
            {{ formatCurrency(analytics?.mtrIdr30d ?? 0, "IDR") }}
          </div>
        </div>
        <div class="border border-zinc-900/20 bg-zinc-50 p-4">
          <div class="font-mono text-[11px] text-zinc-500">MTR USD (30h)</div>
          <div class="mt-1 font-mono text-lg font-bold text-zinc-950">
            {{ formatCurrency(analytics?.mtrUsdCents30d ?? 0, "USD") }}
          </div>
        </div>
        <div class="border border-zinc-900/20 bg-zinc-50 p-4">
          <div class="font-mono text-[11px] text-zinc-500">Perangkat Aktif</div>
          <div class="mt-1 font-mono text-lg font-bold text-zinc-950">
            {{ analytics?.activeActivations ?? 0 }}
          </div>
        </div>
        <div class="border border-zinc-900/20 bg-zinc-50 p-4">
          <div class="font-mono text-[11px] text-zinc-500">Lisensi Aktif</div>
          <div class="mt-1 font-mono text-lg font-bold text-zinc-950">
            {{ analytics?.activeLicenses ?? 0 }}
          </div>
        </div>
      </div>
    </div>

    <!-- 5. SAML SSO & SCIM v2 [LAB] -->
    <div v-else class="grid gap-6 lg:grid-cols-2">
      <form @submit.prevent="saveSamlConfig" class="brutal-card space-y-3 p-5">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-bold text-zinc-950">SAML 2.0 Identity Provider</h3>
          <span class="brutal-badge-lab">LAB</span>
        </div>
        <div
          class="border border-zinc-900/15 bg-zinc-50 p-3 font-mono text-[11px] text-zinc-700 space-y-1"
        >
          <div>SP Entity ID: {{ samlInfo?.spEntityId }}</div>
          <div>ACS URL: {{ samlInfo?.acsUrl }}</div>
          <a
            href="/v1/enterprise/saml/metadata"
            target="_blank"
            class="inline-block font-bold underline"
          >
            Unduh SP Metadata XML
          </a>
        </div>
        <input v-model="idpEntityId" placeholder="IdP Entity ID" class="brutal-input font-mono" />
        <input
          v-model="idpSsoUrl"
          type="url"
          placeholder="IdP SSO URL (https://...)"
          class="brutal-input font-mono"
        />
        <textarea
          v-model="idpCert"
          rows="3"
          placeholder="-----BEGIN CERTIFICATE-----"
          class="brutal-input font-mono"
        ></textarea>
        <label class="flex items-center gap-2 text-xs text-zinc-700">
          <input type="checkbox" v-model="samlEnabled" />
          <span>Aktifkan konfigurasi SAML IdP</span>
        </label>
        <button type="submit" :disabled="samlBusy" class="brutal-btn">
          {{ samlBusy ? "Menyimpan..." : "Simpan Konfigurasi SAML" }}
        </button>
      </form>

      <div class="brutal-card space-y-4 p-5">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-bold text-zinc-950">SCIM v2 Directory &amp; Tokens</h3>
          <span class="brutal-badge-lab">LAB</span>
        </div>
        <form @submit.prevent="createScimToken" class="flex gap-2">
          <input
            v-model="scimTokenLabel"
            required
            placeholder="Label token (mis. Okta Prod)"
            class="brutal-input flex-1"
          />
          <button type="submit" :disabled="scimBusy" class="brutal-btn">Buat Token</button>
        </form>
        <div
          v-if="newScimTokenPlain"
          class="border-2 border-zinc-950 bg-amber-100 p-2.5 font-mono text-[11px]"
        >
          <div>SCIM Bearer Token (tampil sekali):</div>
          <div class="mt-1 flex items-center justify-between gap-2">
            <span class="truncate font-bold">{{ newScimTokenPlain }}</span>
            <button
              type="button"
              @click="copyStr(newScimTokenPlain, 'SCIM token disalin')"
              class="underline"
            >
              Salin
            </button>
          </div>
        </div>
        <div
          v-if="scimTokens.length"
          class="divide-y divide-zinc-900/15 border border-zinc-900/20 text-xs"
        >
          <div
            v-for="t in scimTokens"
            :key="t.id"
            class="flex items-center justify-between px-3 py-2"
          >
            <span class="font-semibold">{{ t.label }}</span>
            <button
              type="button"
              @click="deleteScimToken(t.id)"
              class="text-rose-600 hover:underline"
            >
              Cabut
            </button>
          </div>
        </div>

        <form
          @submit.prevent="createScimUser"
          class="flex flex-wrap gap-2 border-t border-zinc-900/15 pt-3"
        >
          <input
            v-model="scimUserEmail"
            type="email"
            required
            placeholder="user@company.com"
            class="brutal-input flex-1"
          />
          <input v-model="scimUserName" placeholder="Nama (opsional)" class="brutal-input w-36" />
          <button type="submit" :disabled="scimBusy" class="brutal-btn-secondary">+ User</button>
        </form>
        <div
          v-if="scimUsers.length"
          class="divide-y divide-zinc-900/15 border border-zinc-900/20 text-xs"
        >
          <div
            v-for="u in scimUsers"
            :key="u.id"
            class="flex items-center justify-between px-3 py-2"
          >
            <div>
              <span class="font-semibold">{{ u.displayName }}</span>
              <span class="ml-2 font-mono text-zinc-500">{{ u.userName }}</span>
            </div>
            <button
              type="button"
              @click="deleteScimUser(u.id)"
              class="text-rose-600 hover:underline"
            >
              Hapus
            </button>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
