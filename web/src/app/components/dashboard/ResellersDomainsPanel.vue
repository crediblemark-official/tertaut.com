<script setup lang="ts">
import { ref } from "vue";

const props = defineProps<{
  appId: string;
  resellers: any[];
  domains: any[];
}>();

const emit = defineEmits<{ refresh: [] }>();

const resName = ref("");
const resEmail = ref("");
const resSeats = ref(25);
const resStatus = ref("");

const domName = ref("");
const domStatus = ref("");
const issueTargetId = ref("");
const issueCustomerEmail = ref("");
const issueResellerStatus = ref("");

async function createReseller() {
  resStatus.value = "Menyimpan...";
  try {
    const res = await fetch("/v1/reseller/orgs", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: resName.value,
        contactEmail: resEmail.value,
        allocatedSeats: resSeats.value,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal membuat reseller");
    resStatus.value = `Ditambahkan: ${data.name}`;
    resName.value = "";
    resEmail.value = "";
    emit("refresh");
  } catch (e: any) {
    resStatus.value = e.message;
  }
}

async function registerDomain() {
  domStatus.value = "Mendaftarkan...";
  try {
    const res = await fetch("/v1/domains", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ appId: props.appId, domain: domName.value }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal mendaftarkan domain");
    domStatus.value = `TXT: ${data.txtRecord}`;
    domName.value = "";
    emit("refresh");
  } catch (e: any) {
    domStatus.value = e.message;
  }
}

async function verifyDomain(domainId: string) {
  domStatus.value = "Memverifikasi DNS TXT...";
  const res = await fetch(`/v1/domains/${encodeURIComponent(domainId)}/verify`, { method: "POST" });
  const data = await res.json();
  domStatus.value = data.verified
    ? `Terverifikasi: ${data.domain}`
    : `Belum ditemukan TXT (${data.expectedTxt || "cek DNS"})`;
  emit("refresh");
}

async function issueResellerLicense(resellerId: string) {
  issueResellerStatus.value = "Menerbitkan...";
  try {
    const res = await fetch(`/v1/reseller/orgs/${encodeURIComponent(resellerId)}/issue`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: issueCustomerEmail.value,
        maxSeats: 1,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal menerbitkan seat");
    issueResellerStatus.value = `Terbit: ${data.license?.licenseKey}`;
    issueCustomerEmail.value = "";
    issueTargetId.value = "";
    emit("refresh");
  } catch (e: any) {
    issueResellerStatus.value = e.message;
  }
}
</script>

<template>
  <div class="grid gap-10 lg:grid-cols-2">
    <section class="space-y-4">
      <div>
        <h2 class="text-sm font-semibold text-slate-900">
          Reseller Multi-Tier ({{ resellers.length }})
        </h2>
        <p class="mt-0.5 text-xs text-slate-500">
          Delegasikan kuota seat ke distributor atau mitra integrator.
        </p>
      </div>
      <form @submit.prevent="createReseller" class="space-y-2.5">
        <input
          v-model="resName"
          required
          placeholder="Nama Mitra / Distributor"
          class="min-h-[44px] w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
        />
        <div class="flex flex-wrap gap-2">
          <input
            v-model="resEmail"
            type="email"
            required
            placeholder="mitra@email.com"
            class="min-h-[44px] flex-1 rounded-lg border border-slate-300 bg-white px-3 text-sm"
          />
          <input
            v-model.number="resSeats"
            type="number"
            min="1"
            class="min-h-[44px] w-24 rounded-lg border border-slate-300 bg-white px-3 text-sm"
          />
          <button
            type="submit"
            class="min-h-[44px] rounded-lg bg-slate-900 px-4 text-sm font-semibold text-white"
          >
            Tambah
          </button>
        </div>
        <p role="status" aria-live="polite" v-if="resStatus" class="text-xs text-slate-600">
          {{ resStatus }}
        </p>
      </form>

      <div
        v-if="resellers.length"
        class="divide-y divide-slate-200 rounded-lg border border-slate-200 bg-white"
      >
        <div v-for="r in resellers" :key="r.id" class="space-y-2 px-4 py-3 text-xs">
          <div class="flex items-center justify-between gap-2">
            <span class="font-medium text-slate-900">{{ r.name }} (Tier {{ r.tierLevel }})</span>
            <div class="flex items-center gap-2">
              <span class="font-mono text-slate-600"
                >{{ r.usedSeats }}/{{ r.allocatedSeats }} seats</span
              >
              <button
                @click="issueTargetId = issueTargetId === r.id ? '' : r.id"
                class="min-h-[34px] rounded border border-slate-300 bg-white px-2.5 font-medium text-slate-700 hover:bg-slate-50"
              >
                Terbitkan Seat
              </button>
            </div>
          </div>
          <form
            v-if="issueTargetId === r.id"
            @submit.prevent="issueResellerLicense(r.id)"
            class="flex gap-2"
          >
            <input
              v-model="issueCustomerEmail"
              type="email"
              required
              placeholder="client@domain.com"
              class="min-h-[38px] flex-1 rounded border border-slate-300 px-2.5 text-xs"
            />
            <button
              type="submit"
              class="min-h-[38px] rounded bg-amber-600 px-3 text-xs font-semibold text-white"
            >
              Kirim
            </button>
          </form>
        </div>
      </div>
      <p
        role="status"
        aria-live="polite"
        v-if="issueResellerStatus"
        class="font-mono text-xs text-amber-700"
      >
        {{ issueResellerStatus }}
      </p>
    </section>

    <section class="space-y-4">
      <div>
        <h2 class="text-sm font-semibold text-slate-900">Custom Domains ({{ domains.length }})</h2>
        <p class="mt-0.5 text-xs text-slate-500">
          White-label Customer Portal di domain Anda sendiri tanpa biaya tambahan.
        </p>
      </div>
      <form @submit.prevent="registerDomain" class="space-y-2.5">
        <div class="flex gap-2">
          <input
            v-model="domName"
            required
            placeholder="portal.domainanda.com"
            class="min-h-[44px] flex-1 rounded-lg border border-slate-300 bg-white px-3 text-sm"
          />
          <button
            type="submit"
            class="min-h-[44px] rounded-lg bg-slate-900 px-4 text-sm font-semibold text-white"
          >
            Daftarkan
          </button>
        </div>
        <p
          role="status"
          aria-live="polite"
          v-if="domStatus"
          class="break-all font-mono text-xs text-amber-700"
        >
          {{ domStatus }}
        </p>
      </form>

      <div
        v-if="domains.length"
        class="divide-y divide-slate-200 rounded-lg border border-slate-200 bg-white"
      >
        <div
          v-for="d in domains"
          :key="d.id"
          class="flex items-center justify-between px-4 py-3 text-xs"
        >
          <span class="font-mono text-slate-900">{{ d.domain }}</span>
          <div class="flex items-center gap-2">
            <span :class="d.verified ? 'text-emerald-700 font-semibold' : 'text-amber-700'">
              {{ d.verified ? "Verified" : "Pending DNS" }}
            </span>
            <button
              v-if="!d.verified"
              @click="verifyDomain(d.id)"
              class="min-h-[34px] rounded border border-slate-300 bg-white px-2.5 font-medium text-slate-700 hover:bg-slate-50"
            >
              Cek DNS
            </button>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>
