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
  <div class="grid gap-6 md:grid-cols-2">
    <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-4">
      <h2 class="text-base font-semibold text-slate-900">
        Reseller Multi-Tier ({{ resellers.length }})
      </h2>
      <form @submit.prevent="createReseller" class="space-y-2">
        <input
          v-model="resName"
          required
          placeholder="Nama Mitra / Distributor"
          class="w-full rounded-lg border border-slate-300 px-3 py-1.5 text-xs"
        />
        <div class="flex gap-2">
          <input
            v-model="resEmail"
            type="email"
            required
            placeholder="mitra@email.com"
            class="flex-1 rounded-lg border border-slate-300 px-3 py-1.5 text-xs"
          />
          <input
            v-model.number="resSeats"
            type="number"
            min="1"
            class="w-20 rounded-lg border border-slate-300 px-3 py-1.5 text-xs"
          />
          <button
            type="submit"
            class="rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-semibold text-white"
          >
            Tambah
          </button>
        </div>
        <p v-if="resStatus" class="text-xs text-slate-600">{{ resStatus }}</p>
      </form>
      <ul class="space-y-2 text-xs">
        <li v-for="r in resellers" :key="r.id" class="space-y-2 rounded bg-slate-50 p-2">
          <div class="flex items-center justify-between">
            <span>{{ r.name }} (Tier {{ r.tierLevel }})</span>
            <div class="flex items-center gap-2">
              <span class="font-mono">{{ r.usedSeats }}/{{ r.allocatedSeats }} seats</span>
              <button
                @click="issueTargetId = issueTargetId === r.id ? '' : r.id"
                class="rounded border border-slate-300 bg-white px-2 py-0.5 text-[11px] font-medium text-slate-700 hover:bg-slate-100"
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
              class="flex-1 rounded border border-slate-300 bg-white px-2 py-1 text-xs"
            />
            <button
              type="submit"
              class="rounded bg-amber-600 px-2.5 py-1 text-[11px] font-semibold text-white"
            >
              Kirim
            </button>
          </form>
        </li>
      </ul>
      <p v-if="issueResellerStatus" class="font-mono text-xs text-amber-700">
        {{ issueResellerStatus }}
      </p>
    </div>

    <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-4">
      <h2 class="text-base font-semibold text-slate-900">Custom Domains ({{ domains.length }})</h2>
      <form @submit.prevent="registerDomain" class="space-y-2">
        <div class="flex gap-2">
          <input
            v-model="domName"
            required
            placeholder="portal.domainanda.com"
            class="flex-1 rounded-lg border border-slate-300 px-3 py-1.5 text-xs"
          />
          <button
            type="submit"
            class="rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-semibold text-white"
          >
            Daftarkan
          </button>
        </div>
        <p v-if="domStatus" class="break-all font-mono text-[11px] text-amber-700">
          {{ domStatus }}
        </p>
      </form>
      <ul class="space-y-2 text-xs">
        <li
          v-for="d in domains"
          :key="d.id"
          class="flex items-center justify-between rounded bg-slate-50 p-2"
        >
          <span>{{ d.domain }}</span>
          <div class="flex items-center gap-2">
            <span :class="d.verified ? 'text-emerald-700' : 'text-amber-700'">{{
              d.verified ? "Verified" : "Pending DNS"
            }}</span>
            <button
              v-if="!d.verified"
              @click="verifyDomain(d.id)"
              class="rounded border border-slate-300 bg-white px-2 py-0.5 text-[11px] font-medium text-slate-700 hover:bg-slate-100"
            >
              Cek DNS
            </button>
          </div>
        </li>
      </ul>
    </div>
  </div>
</template>
