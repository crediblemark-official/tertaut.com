<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AddResellerForm from "./AddResellerForm.vue";

const props = defineProps<{
  appId: string;
  resellers: any[];
}>();

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const createdResellerKey = ref("");
const deletingResellerId = ref<string | null>(null);
const issueTargetId = ref("");
const issueCustomerEmail = ref("");
const issueResellerStatus = ref("");
const issuingReseller = ref(false);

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
</script>

<template>
  <div class="divide-y divide-slate-200 bg-surface">
    <div
      class="flex snap-x snap-mandatory overflow-x-auto divide-x divide-slate-200 sm:grid sm:grid-cols-3 sm:overflow-visible"
    >
      <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-slate-600">
          Mitra Reseller
        </div>
        <div class="mt-1 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ resellers.length }}
        </div>
        <div class="mt-0.5 text-xs text-slate-600">Distributor &amp; partner B2B</div>
      </div>
      <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-slate-600">
          Total Alokasi Seat
        </div>
        <div class="mt-1 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ totalAllocatedSeats }}
        </div>
        <div class="mt-0.5 text-xs text-slate-600">Kuota delegasi tersedia</div>
      </div>
      <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-slate-600">
          Seat Terpakai
        </div>
        <div class="mt-1 font-mono text-2xl font-extrabold tabular-nums text-emerald-700">
          {{ totalUsedSeats }}
        </div>
        <div class="mt-0.5 text-xs text-slate-600">Diterbitkan ke klien akhir</div>
      </div>
    </div>

    <div class="grid divide-y divide-slate-200 lg:grid-cols-12 lg:divide-x lg:divide-y-0">
      <AddResellerForm
        @created="(k) => (createdResellerKey = k)"
        @refresh="emit('refresh')"
        @toast="(m, v) => emit('toast', m, v)"
      />

      <section class="space-y-4 p-4 lg:col-span-7 lg:p-6">
        <div>
          <h2 class="text-sm font-bold text-slate-950">Daftar Mitra ({{ resellers.length }})</h2>
          <p class="mt-0.5 text-xs text-slate-600">
            Pantau utilisasi kuota dan terbitkan lisensi atas nama mitra.
          </p>
        </div>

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

        <ul v-else class="divide-y divide-slate-200 border-y border-slate-200">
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
  </div>
</template>
