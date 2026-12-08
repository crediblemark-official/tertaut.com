<script setup lang="ts">
import { computed, ref } from "vue";

const props = defineProps<{
  serverUrl: string;
  productId: string;
  licenseId: string | null;
  hwidHash: string;
  lang: "id" | "en";
}>();

const challengeToken = ref("");
const airgapLease = ref("");
const airgapErr = ref("");
const customerQuery = ref("budi@acme.id");
const apiKey = ref("");
const customerInfo = ref("");
const eco = ref<"npm" | "cargo" | "composer" | "docker">("npm");

const proxySnippet = computed(() => {
  const key = props.licenseId || "<LICENSE_KEY>";
  const base = `${props.serverUrl}/proxy/${eco.value}/${props.productId}`;
  if (eco.value === "npm")
    return `npm config set registry ${base}\n//${props.serverUrl.replace(/^https?:\/\//, "")}/proxy/npm/${props.productId}/:_authToken=${key}`;
  if (eco.value === "cargo")
    return `[registries.tertaut]\nindex = "sparse+${base}/"\n# Header: Authorization: Bearer ${key}`;
  if (eco.value === "composer")
    return `composer config repositories.tertaut composer ${base}\ncomposer config bearer.${props.serverUrl.replace(/^https?:\/\//, "").split(":")[0]} ${key}`;
  return `docker login ${props.serverUrl.replace(/^https?:\/\//, "")} -u license -p ${key}`;
});

async function exchangeAirgap() {
  airgapErr.value = "";
  airgapLease.value = "";
  try {
    const res = await fetch(`${props.serverUrl}/v1/licenses/airgap/exchange`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.productId,
        challengeToken: challengeToken.value.trim(),
        hwid: props.hwidHash || "airgap-hwid",
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.message || `HTTP ${res.status}`);
    airgapLease.value = JSON.stringify(data, null, 2);
  } catch (e) {
    airgapErr.value = String(e);
  }
}

async function fetchCustomerEntitlements() {
  customerInfo.value = "...";
  try {
    const headers: Record<string, string> = {};
    if (apiKey.value.trim()) headers["x-tertaut-api-key"] = apiKey.value.trim();
    const res = await fetch(
      `${props.serverUrl}/v1/customers/${encodeURIComponent(customerQuery.value.trim())}/entitlements`,
      { headers }
    );
    const data = await res.json();
    customerInfo.value = JSON.stringify(data, null, 2);
  } catch (e) {
    customerInfo.value = String(e);
  }
}
</script>

<template>
  <div class="grid">
    <section class="card">
      <h3>{{ lang === "id" ? "Aktivasi Air-Gap Offline" : "Air-Gap Offline Exchange" }}</h3>
      <p class="muted">
        {{
          lang === "id"
            ? "Tukar challenge token dari perangkat offline."
            : "Exchange challenge token for offline lease."
        }}
      </p>
      <input v-model="challengeToken" class="input" placeholder="tt_airgap_challenge_..." />
      <button class="btn accent" :disabled="!challengeToken.trim()" @click="exchangeAirgap">
        {{ lang === "id" ? "Tukar Token" : "Exchange Token" }}
      </button>
      <p v-if="airgapErr" class="err">{{ airgapErr }}</p>
      <pre v-if="airgapLease" class="mono">{{ airgapLease }}</pre>
    </section>

    <section class="card">
      <h3>
        {{ lang === "id" ? "Hak Akses & Kredit Pelanggan" : "Customer Entitlements & Credits" }}
      </h3>
      <input v-model="customerQuery" class="input" placeholder="budi@acme.id" />
      <input v-model="apiKey" type="password" class="input" placeholder="x-tertaut-api-key (S2S)" />
      <button class="btn" @click="fetchCustomerEntitlements">
        {{ lang === "id" ? "Cek Entitlements" : "Check Entitlements" }}
      </button>
      <pre v-if="customerInfo" class="mono">{{ customerInfo }}</pre>
    </section>

    <section class="card">
      <h3>{{ lang === "id" ? "Proksi Paket (Package Proxy)" : "Package Proxy Config" }}</h3>
      <select v-model="eco" class="input">
        <option value="npm">npm</option>
        <option value="cargo">Cargo</option>
        <option value="composer">Composer</option>
        <option value="docker">Docker OCI</option>
      </select>
      <pre class="mono">{{ proxySnippet }}</pre>
    </section>
  </div>
</template>
