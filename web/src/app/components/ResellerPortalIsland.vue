<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../composables/useI18n";
import { apiJson, copyText, extractApiError } from "../lib/api";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";
import AppSelect from "./common/AppSelect.vue";
import ResellerCommissionLedger from "./reseller/ResellerCommissionLedger.vue";

const { t } = useI18n();
const resellerKey = ref("");
const reseller = ref<any>(null);
const products = ref<any[]>([]);
const selectedAppId = ref("");
const customerEmail = ref("");
const maxSeats = ref(1);
const loading = ref(false);
const issuing = ref(false);
const error = ref("");
const issuedLicense = ref<any>(null);
const commissionLedger = ref<any>(null);

async function fetchResellerCommissions(key: string) {
  try {
    commissionLedger.value = await apiJson<any>("/v1/reseller/commissions", {
      headers: { "x-tertaut-reseller-key": key },
    });
  } catch {
    commissionLedger.value = null;
  }
}

async function signInReseller() {
  error.value = "";
  const key = resellerKey.value.trim();
  if (!key) {
    error.value = t("reseller.keyRequired");
    return;
  }
  loading.value = true;
  try {
    const data = await apiJson<any>("/v1/reseller/me", {
      headers: { "x-tertaut-reseller-key": key },
    });
    reseller.value = data.reseller;
    products.value = data.products || [];
    if (products.value.length > 0 && !selectedAppId.value) {
      selectedAppId.value = products.value[0].id;
    }
    await fetchResellerCommissions(key);
  } catch (e: any) {
    error.value = extractApiError(e?.message, t("reseller.invalidKey"));
    reseller.value = null;
  } finally {
    loading.value = false;
  }
}

async function issueSeat() {
  if (!reseller.value || !selectedAppId.value) return;
  error.value = "";
  issuedLicense.value = null;
  issuing.value = true;
  try {
    const data = await apiJson<any>(
      `/v1/reseller/orgs/${encodeURIComponent(reseller.value.id)}/issue`,
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "x-tertaut-reseller-key": resellerKey.value.trim(),
        },
        body: JSON.stringify({
          appId: selectedAppId.value,
          customerEmail: customerEmail.value.trim(),
          maxSeats: maxSeats.value,
        }),
      }
    );
    reseller.value.usedSeats = data.usedSeats;
    issuedLicense.value = data.license;
    customerEmail.value = "";
    await fetchResellerCommissions(resellerKey.value.trim());
  } catch (e: any) {
    error.value = extractApiError(e?.message, t("reseller.issueFailed"));
  } finally {
    issuing.value = false;
  }
}

function signOut() {
  reseller.value = null;
  products.value = [];
  issuedLicense.value = null;
  commissionLedger.value = null;
  resellerKey.value = "";
}
</script>

<template>
  <section class="w-full px-0 sm:px-6 lg:px-8">
    <div class="wa-rail border-b-2 border-slate-950 bg-surface">
      <div
        class="flex flex-wrap items-center justify-between gap-3 border-b-2 border-slate-950 px-4 py-6 sm:px-6"
      >
        <div>
          <h1 class="text-xl font-extrabold tracking-tight text-slate-950">
            {{ t("reseller.title") }}
          </h1>
          <p class="mt-1 text-xs text-slate-600">
            {{ t("reseller.subtitle") }}
          </p>
        </div>
        <AppButton v-if="reseller" variant="secondary" size="sm" @click="signOut">
          {{ t("reseller.signOut") }}
        </AppButton>
      </div>

      <div
        v-if="error"
        role="alert"
        class="mt-4 border-y-2 border-slate-950 bg-rose-50 px-4 py-3 text-xs font-medium text-rose-700 sm:mx-6 sm:border-2"
      >
        {{ error }}
      </div>

      <form v-if="!reseller" @submit.prevent="signInReseller" class="space-y-4 px-4 py-8 sm:px-6">
        <AppInput
          id="reseller-key"
          v-model="resellerKey"
          type="password"
          :label="t('reseller.keyLabel')"
          placeholder="rsl_key_..."
          :hint="t('reseller.keyHint')"
          mono
          required
        />
        <AppButton type="submit" block :loading="loading"> {{ t("reseller.signIn") }} </AppButton>
      </form>

      <div v-else>
        <!-- Horizontal Snap Rail on Mobile, Hairline Grid on Desktop -->
        <div
          class="flex snap-x snap-mandatory overflow-x-auto divide-x-2 divide-slate-950 border-b-2 border-slate-950 sm:grid sm:grid-cols-2 lg:grid-cols-4 sm:overflow-visible"
        >
          <div class="min-w-[65%] shrink-0 snap-start px-4 py-4 sm:min-w-0 sm:px-6">
            <p class="font-mono text-[10px] font-bold uppercase text-slate-600">
              {{ t("reseller.partner") }}
            </p>
            <p class="mt-1 truncate text-sm font-bold text-slate-950">{{ reseller.name }}</p>
            <p class="text-xs text-slate-600">
              {{ t("reseller.tier", { tier: reseller.tierLevel }) }}
            </p>
          </div>
          <div class="min-w-[65%] shrink-0 snap-start px-4 py-4 sm:min-w-0 sm:px-6">
            <p class="font-mono text-[10px] font-bold uppercase text-slate-600">
              {{ t("reseller.seatQuota") }}
            </p>
            <p class="mt-1 font-mono text-sm font-bold text-slate-950">
              {{ reseller.usedSeats }} / {{ reseller.allocatedSeats }}
            </p>
            <p class="text-xs text-slate-600">
              {{
                t("reseller.seatsLeft", {
                  count: Math.max(0, reseller.allocatedSeats - reseller.usedSeats),
                })
              }}
            </p>
          </div>
          <div class="min-w-[65%] shrink-0 snap-start bg-amber-50/40 px-4 py-4 sm:min-w-0 sm:px-6">
            <p class="font-mono text-[10px] font-bold uppercase text-amber-800">
              {{ t("reseller.commission") }}
            </p>
            <p class="mt-1 font-mono text-sm font-bold text-amber-800">
              {{ (Number(reseller.commissionBps || 0) / 100).toFixed(1) }}%
            </p>
            <p class="font-mono text-xs text-amber-800">{{ reseller.commissionBps }} bps</p>
          </div>
          <div class="min-w-[65%] shrink-0 snap-start px-4 py-4 sm:min-w-0 sm:px-6">
            <p class="font-mono text-[10px] font-bold uppercase text-slate-600">
              {{ t("reseller.commissionEntries") }}
            </p>
            <p class="mt-1 font-mono text-sm font-bold text-slate-950">
              {{ (commissionLedger?.entries || []).length }}
            </p>
            <p class="text-xs text-slate-600">
              {{ t("reseller.productsAvailable", { count: products.length }) }}
            </p>
          </div>
        </div>

        <form @submit.prevent="issueSeat" class="space-y-4 px-4 py-6 sm:px-6">
          <h2 class="text-sm font-bold text-slate-950">{{ t("reseller.issueTitle") }}</h2>
          <div class="grid gap-3 sm:grid-cols-3">
            <AppSelect
              id="rsl-product"
              v-model="selectedAppId"
              :label="t('reseller.productLabel')"
              required
            >
              <option v-for="p in products" :key="p.id" :value="p.id">
                {{ p.name }} ({{ p.id }})
              </option>
            </AppSelect>
            <AppInput
              id="rsl-email"
              v-model="customerEmail"
              type="email"
              :label="t('reseller.emailLabel')"
              placeholder="klien@perusahaan.com"
              required
            />
            <AppInput
              id="rsl-seats"
              v-model="maxSeats"
              type="number"
              :label="t('reseller.seatsLabel')"
              required
            />
          </div>
          <AppButton type="submit" class="w-full sm:w-auto" :loading="issuing">
            {{ t("reseller.issueBtn") }}
          </AppButton>
        </form>

        <ResellerCommissionLedger :commissionLedger="commissionLedger" />

        <div
          v-if="issuedLicense"
          class="mb-6 border-y-2 border-slate-950 bg-emerald-50 p-4 text-xs text-emerald-900 sm:mx-6 sm:border-2 sm:wa-cta-offset"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="font-bold">{{ t("reseller.issueSuccess") }}</span>
            <AppButton variant="secondary" size="sm" @click="copyText(issuedLicense.licenseKey)">
              {{ t("reseller.copy") }}
            </AppButton>
          </div>
          <p class="mt-2 font-mono text-sm font-bold">{{ issuedLicense.licenseKey }}</p>
        </div>
      </div>
    </div>
  </section>
</template>
