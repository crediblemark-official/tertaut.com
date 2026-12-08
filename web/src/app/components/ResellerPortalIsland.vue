<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError } from "../lib/api";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";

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
    error.value = "Masukkan Reseller API Key (rsl_key_...).";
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
    error.value = extractApiError(e?.message, "Reseller API Key tidak valid.");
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
    error.value = extractApiError(e?.message, "Gagal menerbitkan lisensi.");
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
    <div class="wa-rail border-b border-slate-200 bg-surface">
      <div
        class="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 px-4 py-6 sm:px-6"
      >
        <div>
          <div class="flex items-center gap-2">
            <h1 class="text-xl font-extrabold tracking-tight text-slate-950">
              Reseller Partner Portal
            </h1>
            <AppBadge tone="warning">BETA</AppBadge>
          </div>
          <p class="mt-1 text-xs text-slate-600">
            Pantau kuota seat, komisi, dan terbitkan lisensi pelanggan akhir.
          </p>
        </div>
        <AppButton v-if="reseller" variant="secondary" size="sm" @click="signOut">
          Keluar
        </AppButton>
      </div>

      <div
        v-if="error"
        role="alert"
        class="mx-4 mt-4 rounded-lg border border-rose-200 bg-rose-50 p-3 text-xs font-medium text-rose-700 sm:mx-6"
      >
        {{ error }}
      </div>

      <form v-if="!reseller" @submit.prevent="signInReseller" class="space-y-4 px-4 py-8 sm:px-6">
        <AppInput
          id="reseller-key"
          v-model="resellerKey"
          type="password"
          label="Reseller API Key"
          placeholder="rsl_key_..."
          hint="Dapatkan Reseller API Key dari vendor produk di Dashboard → Reseller."
          mono
          required
        />
        <AppButton type="submit" block :loading="loading"> Masuk </AppButton>
      </form>

      <div v-else>
        <!-- Horizontal Snap Rail on Mobile, Hairline Grid on Desktop -->
        <div
          class="flex snap-x snap-mandatory overflow-x-auto divide-x divide-slate-200 border-b border-slate-200 sm:grid sm:grid-cols-3 sm:overflow-visible"
        >
          <div class="min-w-[65%] shrink-0 snap-start px-4 py-4 sm:min-w-0 sm:px-6">
            <p class="font-mono text-[10px] font-bold uppercase text-slate-600">Mitra</p>
            <p class="mt-1 truncate text-sm font-bold text-slate-950">{{ reseller.name }}</p>
            <p class="text-xs text-slate-600">Tier {{ reseller.tierLevel }}</p>
          </div>
          <div class="min-w-[65%] shrink-0 snap-start px-4 py-4 sm:min-w-0 sm:px-6">
            <p class="font-mono text-[10px] font-bold uppercase text-slate-600">Kuota Seat</p>
            <p class="mt-1 font-mono text-sm font-bold text-slate-950">
              {{ reseller.usedSeats }} / {{ reseller.allocatedSeats }}
            </p>
            <p class="text-xs text-slate-600">
              Tersisa {{ Math.max(0, reseller.allocatedSeats - reseller.usedSeats) }} seat
            </p>
          </div>
          <div class="min-w-[65%] shrink-0 snap-start bg-amber-50/40 px-4 py-4 sm:min-w-0 sm:px-6">
            <p class="font-mono text-[10px] font-bold uppercase text-amber-800">Komisi Mitra</p>
            <p class="mt-1 font-mono text-sm font-bold text-amber-800">
              {{ (Number(reseller.commissionBps || 0) / 100).toFixed(1) }}%
            </p>
            <p class="font-mono text-xs text-amber-800">{{ reseller.commissionBps }} bps</p>
          </div>
        </div>

        <form @submit.prevent="issueSeat" class="space-y-4 px-4 py-6 sm:px-6">
          <h2 class="text-sm font-bold text-slate-950">Terbitkan Lisensi Pelanggan</h2>
          <div class="grid gap-3 sm:grid-cols-3">
            <div class="space-y-1.5">
              <label for="rsl-product" class="block text-xs font-semibold text-slate-700">
                Produk
              </label>
              <select
                id="rsl-product"
                v-model="selectedAppId"
                required
                class="min-h-[44px] w-full rounded-lg border border-slate-300 bg-surface px-3 text-sm text-slate-950 focus:border-amber-600 focus:outline-none focus-visible:outline-2 focus-visible:outline-amber-600"
              >
                <option v-for="p in products" :key="p.id" :value="p.id">
                  {{ p.name }} ({{ p.id }})
                </option>
              </select>
            </div>
            <AppInput
              id="rsl-email"
              v-model="customerEmail"
              type="email"
              label="Email Pelanggan"
              placeholder="klien@perusahaan.com"
              required
            />
            <AppInput
              id="rsl-seats"
              v-model="maxSeats"
              type="number"
              label="Jumlah Seat"
              required
            />
          </div>
          <AppButton type="submit" :loading="issuing"> Terbitkan </AppButton>
        </form>

        <div v-if="commissionLedger" class="space-y-3 border-t border-slate-200 px-4 py-6 sm:px-6">
          <h2 class="text-sm font-bold text-slate-950">Saldo &amp; Ledger Komisi</h2>
          <div class="flex flex-wrap gap-3 text-xs">
            <div
              v-for="(bal, cur) in commissionLedger.balancesByCurrency || {}"
              :key="String(cur)"
              class="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 font-mono"
            >
              <span class="font-bold">{{ cur }}</span
              >: Tersedia
              <span class="font-bold text-emerald-700">{{ bal.availableBalanceCents }}</span>
              (Total {{ bal.totalEarnedCents }}, Dibayar {{ bal.totalPaidCents }})
            </div>
          </div>
          <div
            v-if="commissionLedger.entries?.length"
            class="max-h-48 overflow-y-auto rounded-lg border border-slate-200"
          >
            <table class="w-full text-left font-mono text-[11px]">
              <thead class="bg-slate-50 text-slate-600">
                <tr>
                  <th class="px-2.5 py-1.5">Tipe</th>
                  <th class="px-2.5 py-1.5">Pelanggan</th>
                  <th class="px-2.5 py-1.5">Komisi</th>
                  <th class="px-2.5 py-1.5">Status</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-200">
                <tr v-for="e in commissionLedger.entries" :key="e.id">
                  <td class="px-2.5 py-1.5">{{ e.entryType }}</td>
                  <td class="px-2.5 py-1.5">{{ e.customerEmail }}</td>
                  <td class="px-2.5 py-1.5">{{ e.commissionAmountCents }} {{ e.currency }}</td>
                  <td class="px-2.5 py-1.5">{{ e.status }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <div
          v-if="issuedLicense"
          class="mx-4 mb-6 rounded-lg border border-emerald-200 bg-emerald-50 p-4 text-xs text-emerald-900 sm:mx-6"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="font-bold">Lisensi berhasil diterbitkan!</span>
            <AppButton variant="secondary" size="sm" @click="copyText(issuedLicense.licenseKey)">
              Salin
            </AppButton>
          </div>
          <p class="mt-2 font-mono text-sm font-bold">{{ issuedLicense.licenseKey }}</p>
        </div>
      </div>
    </div>
  </section>
</template>
