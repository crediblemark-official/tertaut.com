<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import TelemetryStrip, { type TelemetryCell } from "../../common/TelemetryStrip.vue";
import AddResellerForm from "./AddResellerForm.vue";
import ResellerCommissionPanel from "./ResellerCommissionPanel.vue";

const props = defineProps<{
  appId: string;
  resellers: any[];
}>();

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const createdResellerKey = ref("");
const showAddModal = ref(false);
const deletingResellerId = ref<string | null>(null);
const issueTargetId = ref("");
const issueCustomerEmail = ref("");
const issueResellerStatus = ref("");
const issuingReseller = ref(false);
const commissionTargetId = ref("");
const commissionLedger = ref<any>(null);
const loadingCommissions = ref(false);
const payoutAmount = ref("");
const payoutCurrency = ref("IDR");
const payingCommission = ref(false);

const totalAllocatedSeats = computed(() =>
  props.resellers.reduce((acc, r) => acc + Number(r.allocatedSeats || 0), 0)
);
const totalUsedSeats = computed(() =>
  props.resellers.reduce((acc, r) => acc + Number(r.usedSeats || 0), 0)
);

async function deleteReseller(id: string) {
  deletingResellerId.value = id;
  try {
    await apiJson(`/v1/reseller/orgs/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "Reseller dihapus");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus reseller"), "error");
  } finally {
    deletingResellerId.value = null;
  }
}

async function issueResellerLicense(resellerId: string) {
  issuingReseller.value = true;
  issueResellerStatus.value = "Menerbitkan...";
  try {
    const data = await apiJson<any>(`/v1/reseller/orgs/${encodeURIComponent(resellerId)}/issue`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: issueCustomerEmail.value.trim(),
        maxSeats: 1,
      }),
    });
    issueResellerStatus.value = `Terbit: ${data.license?.licenseKey}`;
    issueCustomerEmail.value = "";
    issueTargetId.value = "";
    emit("toast", issueResellerStatus.value);
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, "Gagal menerbitkan seat");
    issueResellerStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    issuingReseller.value = false;
  }
}

async function toggleCommissionLedger(resellerId: string) {
  if (commissionTargetId.value === resellerId) {
    commissionTargetId.value = "";
    commissionLedger.value = null;
    return;
  }
  commissionTargetId.value = resellerId;
  loadingCommissions.value = true;
  try {
    commissionLedger.value = await apiJson<any>(
      `/v1/reseller/orgs/${encodeURIComponent(resellerId)}/commissions`
    );
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memuat komisi"), "error");
  } finally {
    loadingCommissions.value = false;
  }
}

async function submitCommissionPayout(resellerId: string) {
  const amt = Number(payoutAmount.value);
  if (!Number.isFinite(amt) || amt <= 0) {
    emit("toast", "Nominal payout harus > 0", "error");
    return;
  }
  payingCommission.value = true;
  try {
    await apiJson(`/v1/reseller/orgs/${encodeURIComponent(resellerId)}/payout`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        amountCents: Math.round(amt),
        currency: payoutCurrency.value,
      }),
    });
    payoutAmount.value = "";
    emit("toast", "Payout komisi reseller dicatat");
    commissionLedger.value = await apiJson<any>(
      `/v1/reseller/orgs/${encodeURIComponent(resellerId)}/commissions`
    );
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memproses payout komisi"), "error");
  } finally {
    payingCommission.value = false;
  }
}
</script>

<template>
  <div class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <TelemetryStrip
      :cols="3"
      :items="
        [
          {
            id: 'resellers',
            idx: '01',
            icon: 'users',
            label: 'Mitra Reseller',
            value: String(resellers.length),
            sub: '// Distributor & partner B2B',
          },
          {
            id: 'allocated',
            idx: '02',
            icon: 'layers',
            label: 'Total Alokasi Seat',
            value: String(totalAllocatedSeats),
            sub: '// Kuota delegasi tersedia',
          },
          {
            id: 'used',
            idx: '03',
            icon: 'key',
            label: 'Seat Terpakai',
            value: String(totalUsedSeats),
            valueClass: 'text-emerald-700',
            sub: '// Diterbitkan ke klien akhir',
          },
        ] satisfies TelemetryCell[]
      "
    />

    <div class="bg-surface">
      <div
        class="flex flex-wrap items-center justify-between gap-3 border-b border-slate-950 bg-slate-50 px-4 py-2.5 lg:px-5"
      >
        <h2 class="font-mono text-xs font-extrabold uppercase text-slate-950">
          Daftar Mitra ({{ resellers.length }})
        </h2>
        <AppButton size="sm" variant="accent" @click="showAddModal = true"
          >+ Tambah Mitra</AppButton
        >
      </div>

      <section class="space-y-4 p-4 lg:p-6">
        <div
          v-if="createdResellerKey"
          class="rounded-none border border-amber-200 bg-amber-50 p-3 text-xs text-slate-900"
        >
          <div class="flex flex-wrap items-center justify-between gap-2">
            <span class="font-bold">Reseller API Key (tampil 1x):</span>
            <AppButton variant="secondary" size="sm" @click="copyText(createdResellerKey)"
              >Salin</AppButton
            >
          </div>
          <code class="mt-1.5 block break-all font-mono text-xs text-slate-800">{{
            createdResellerKey
          }}</code>
        </div>

        <div
          v-if="resellers.length === 0"
          class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
        >
          Belum ada mitra reseller terdaftar.
        </div>

        <ul v-else class="divide-y divide-slate-200 border-y-2 border-slate-950">
          <li v-for="r in resellers" :key="r.id" class="space-y-2.5 py-3.5 text-xs">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <div>
                <div class="flex flex-wrap items-center gap-2">
                  <span class="font-bold text-slate-950">{{ r.name }}</span>
                  <AppBadge>Tier {{ r.tierLevel }}</AppBadge>
                  <AppBadge v-if="r.commissionBps !== undefined" tone="warning">
                    Komisi {{ (Number(r.commissionBps) / 100).toFixed(0) }}%
                  </AppBadge>
                </div>
                <p class="mt-0.5 text-xs text-slate-600">{{ r.contactEmail }}</p>
              </div>
              <div class="flex items-center gap-2">
                <span class="font-mono font-bold tabular-nums text-slate-800"
                  >{{ r.usedSeats }} / {{ r.allocatedSeats }}</span
                >
                <AppButton
                  variant="secondary"
                  size="sm"
                  @click="issueTargetId = issueTargetId === r.id ? '' : r.id"
                >
                  {{ issueTargetId === r.id ? "Tutup" : "Terbitkan" }}
                </AppButton>
                <AppButton variant="secondary" size="sm" @click="toggleCommissionLedger(r.id)">
                  {{ commissionTargetId === r.id ? "Tutup Komisi" : "Komisi" }}
                </AppButton>
                <AppButton
                  variant="ghost"
                  size="sm"
                  :disabled="deletingResellerId === r.id"
                  @click="deleteReseller(r.id)"
                >
                  <span class="text-rose-700">Hapus</span>
                </AppButton>
              </div>
            </div>
            <div class="h-1.5 w-full overflow-hidden rounded-full bg-slate-200">
              <div
                class="h-full rounded-full bg-amber-500"
                :style="{
                  width: `${r.allocatedSeats > 0 ? Math.min(100, Math.round((r.usedSeats / r.allocatedSeats) * 100)) : 0}%`,
                }"
              ></div>
            </div>
            <form
              v-if="issueTargetId === r.id"
              @submit.prevent="issueResellerLicense(r.id)"
              class="flex flex-wrap gap-2 pt-2"
            >
              <input
                v-model="issueCustomerEmail"
                type="email"
                required
                placeholder="Email klien akhir"
                class="min-h-[44px] flex-1 rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 text-sm focus:border-amber-600 focus:outline-none"
              />
              <AppButton type="submit" variant="accent" :loading="issuingReseller">Kirim</AppButton>
            </form>
            <ResellerCommissionPanel
              v-if="commissionTargetId === r.id"
              :loading="loadingCommissions"
              :ledger="commissionLedger"
              v-model:payoutCurrency="payoutCurrency"
              v-model:payoutAmount="payoutAmount"
              :paying="payingCommission"
              @submitPayout="submitCommissionPayout(r.id)"
            />
          </li>
        </ul>

        <p
          v-if="issueResellerStatus"
          role="status"
          class="rounded-none border border-amber-200 bg-amber-50 px-3 py-2 font-mono text-xs text-amber-900"
        >
          {{ issueResellerStatus }}
        </p>
      </section>
    </div>

    <AddResellerForm
      :open="showAddModal"
      @close="showAddModal = false"
      @created="(k) => (createdResellerKey = k)"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>
</template>
