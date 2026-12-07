<script setup lang="ts">
import { onMounted, ref } from "vue";
import {
  activateLicense,
  clearLicense,
  trackUsage,
  verifyCachedLicense,
  type LicenseStatusDto,
} from "../../../crates/tauri-plugin-tertaut/guest-js";

const status = ref<LicenseStatusDto | null>(null);
const licenseKey = ref("");
const error = ref("");
const busy = ref(false);

const CHECKOUT_MAYAR_URL = "https://mayar.id/checkout/demo-product";
const CHECKOUT_STRIPE_URL = "https://buy.stripe.com/demo-product";

onMounted(async () => {
  status.value = await verifyCachedLicense();
});

async function handleActivate() {
  if (!licenseKey.value.trim()) return;
  busy.value = true;
  error.value = "";
  try {
    status.value = await activateLicense(licenseKey.value.trim(), "Desktop Workstation");
    licenseKey.value = "";
  } catch (e: unknown) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}

async function handleExport() {
  const queued = await trackUsage("exports", 1);
  console.log("Queued usage events:", queued);
}

async function handleDeactivate() {
  await clearLicense();
  status.value = await verifyCachedLicense();
}
</script>

<template>
  <main style="max-width: 520px; margin: 48px auto; font-family: system-ui, sans-serif">
    <h1>Tertaut Desktop App</h1>

    <section
      v-if="status?.active"
      style="padding: 16px; border: 1px solid #d4d4d8; border-radius: 8px"
    >
      <p>
        <strong>Status:</strong> Active ({{
          status.inGracePeriod ? "Grace Period" : "Verified Offline"
        }})
      </p>
      <p><strong>Features:</strong> {{ status.features.join(", ") || "standard" }}</p>
      <p>
        <strong>HWID:</strong> <code>{{ status.hwidHash }}</code>
      </p>
      <div style="display: flex; gap: 8px; margin-top: 12px">
        <button @click="handleExport">Run Pro Export (Metered)</button>
        <button @click="handleDeactivate">Deactivate Device</button>
      </div>
    </section>

    <section v-else style="padding: 16px; border: 1px solid #d4d4d8; border-radius: 8px">
      <p>Enter your license key to unlock Pro features offline.</p>
      <form @submit.prevent="handleActivate" style="display: flex; gap: 8px; margin-top: 8px">
        <input
          v-model="licenseKey"
          placeholder="TRTT-XXXX-XXXX-XXXX"
          style="flex: 1; padding: 8px"
        />
        <button type="submit" :disabled="busy">{{ busy ? "Activating..." : "Activate" }}</button>
      </form>
      <p v-if="error" style="color: #dc2626; margin-top: 8px">{{ error }}</p>
      <p style="margin-top: 16px; font-size: 13px">
        Need a license?
        <a :href="CHECKOUT_MAYAR_URL" target="_blank">Buy via Mayar (IDR)</a> ·
        <a :href="CHECKOUT_STRIPE_URL" target="_blank">Buy via Stripe (USD)</a>
      </p>
    </section>
  </main>
</template>
