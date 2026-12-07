<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../lib/api";

const props = withDefaults(
  defineProps<{
    appId: string;
    resellers: any[];
    domains: any[];
    section?: "all" | "resellers" | "domains";
  }>(),
  { section: "all" }
);

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const resName = ref("");
const resEmail = ref("");
const resSeats = ref(25);
const resStatus = ref("");
const creatingReseller = ref(false);
const deletingResellerId = ref<string | null>(null);

const domName = ref("");
const domStatus = ref("");
const registeringDomain = ref(false);
const verifyingDomainId = ref<string | null>(null);
const deletingDomainId = ref<string | null>(null);

const issueTargetId = ref("");
const issueCustomerEmail = ref("");
const issueResellerStatus = ref("");
const issuingReseller = ref(false);

async function createReseller() {
  creatingReseller.value = true;
  resStatus.value = "Menyimpan...";
  try {
    const data = await apiJson<any>("/v1/reseller/orgs", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: resName.value.trim(),
        contactEmail: resEmail.value.trim(),
        allocatedSeats: resSeats.value,
      }),
    });
    resStatus.value = `Ditambahkan: ${data.name}`;
    resName.value = "";
    resEmail.value = "";
    emit("toast", `Reseller ${data.name} ditambahkan`);
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, "Gagal membuat reseller");
    resStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    creatingReseller.value = false;
  }
}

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

async function registerDomain() {
  registeringDomain.value = true;
  domStatus.value = "Mendaftarkan...";
  try {
    const data = await apiJson<any>("/v1/domains", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ appId: props.appId, domain: domName.value.trim() }),
    });
    domStatus.value = `TXT: ${data.txtRecord}`;
    domName.value = "";
    emit("toast", "Domain didaftarkan — tambahkan TXT record");
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, "Gagal mendaftarkan domain");
    domStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    registeringDomain.value = false;
  }
}

async function verifyDomain(domainId: string) {
  verifyingDomainId.value = domainId;
  domStatus.value = "Memverifikasi DNS TXT...";
  try {
    const data = await apiJson<any>(`/v1/domains/${encodeURIComponent(domainId)}/verify`, {
      method: "POST",
    });
    domStatus.value = data.verified
      ? `Terverifikasi: ${data.domain}`
      : `Belum ditemukan TXT (${data.expectedTxt || "cek DNS"})`;
    emit("toast", domStatus.value, data.verified ? "success" : "error");
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, "Gagal memverifikasi DNS");
    domStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    verifyingDomainId.value = null;
  }
}

async function deleteDomain(domainId: string) {
  deletingDomainId.value = domainId;
  try {
    await apiJson(`/v1/domains/${encodeURIComponent(domainId)}`, { method: "DELETE" });
    emit("toast", "Custom domain dihapus");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus domain"), "error");
  } finally {
    deletingDomainId.value = null;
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

async function copyTxt(txt: string) {
  if (await copyText(txt)) {
    emit("toast", "TXT verification record disalin");
  }
}
</script>

<template>
  <div :class="section === 'all' ? 'grid gap-8 lg:grid-cols-2' : 'max-w-3xl'">
    <section v-if="section === 'all' || section === 'resellers'" class="brutal-card space-y-4 p-5">
      <div class="border-b border-zinc-900/15 pb-3">
        <h2 class="text-sm font-bold text-zinc-950">
          Reseller Multi-Tier ({{ resellers.length }})
        </h2>
        <p class="mt-0.5 text-xs text-zinc-600">
          Delegasikan kuota seat ke distributor atau mitra integrator.
        </p>
      </div>
      <form @submit.prevent="createReseller" class="space-y-2.5">
        <input
          v-model="resName"
          required
          placeholder="Nama Mitra / Distributor"
          class="brutal-input min-h-[44px]"
        />
        <div class="flex flex-wrap gap-2">
          <input
            v-model="resEmail"
            type="email"
            required
            placeholder="mitra@email.com"
            class="brutal-input min-h-[44px] flex-1"
          />
          <input
            v-model.number="resSeats"
            type="number"
            min="1"
            aria-label="Alokasi seat"
            class="brutal-input min-h-[44px] w-24 font-mono"
          />
          <button type="submit" :disabled="creatingReseller" class="brutal-btn min-h-[44px]">
            {{ creatingReseller ? "Menyimpan..." : "Tambah" }}
          </button>
        </div>
        <p role="status" aria-live="polite" v-if="resStatus" class="text-xs text-zinc-600">
          {{ resStatus }}
        </p>
      </form>

      <div v-if="resellers.length" class="divide-y divide-zinc-900/15 border border-zinc-900/20">
        <div v-for="r in resellers" :key="r.id" class="space-y-2 px-3.5 py-3 text-xs">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <span class="font-semibold text-zinc-950">{{ r.name }} (Tier {{ r.tierLevel }})</span>
            <div class="flex items-center gap-2">
              <span class="font-mono text-zinc-600"
                >{{ r.usedSeats }}/{{ r.allocatedSeats }} seats</span
              >
              <button
                type="button"
                @click="issueTargetId = issueTargetId === r.id ? '' : r.id"
                class="brutal-btn-secondary min-h-[36px] px-2.5 py-1"
              >
                Terbitkan Seat
              </button>
              <button
                type="button"
                :disabled="deletingResellerId === r.id"
                @click="deleteReseller(r.id)"
                class="text-xs font-semibold text-rose-600 hover:underline"
              >
                Hapus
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
              class="brutal-input flex-1"
            />
            <button type="submit" :disabled="issuingReseller" class="brutal-btn-amber">
              {{ issuingReseller ? "Mengirim..." : "Kirim" }}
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

    <section v-if="section === 'all' || section === 'domains'" class="brutal-card space-y-4 p-5">
      <div class="border-b border-zinc-900/15 pb-3">
        <h2 class="text-sm font-bold text-zinc-950">Custom Domains ({{ domains.length }})</h2>
        <p class="mt-0.5 text-xs text-zinc-600">
          White-label Customer Portal di domain Anda sendiri tanpa biaya tambahan.
        </p>
      </div>
      <form @submit.prevent="registerDomain" class="space-y-2.5">
        <div class="flex gap-2">
          <input
            v-model="domName"
            required
            placeholder="portal.domainanda.com"
            class="brutal-input min-h-[44px] flex-1 font-mono"
          />
          <button type="submit" :disabled="registeringDomain" class="brutal-btn min-h-[44px]">
            {{ registeringDomain ? "Menyimpan..." : "Daftarkan" }}
          </button>
        </div>
        <p
          role="status"
          aria-live="polite"
          v-if="domStatus"
          class="break-all font-mono text-xs text-amber-800"
        >
          {{ domStatus }}
        </p>
      </form>

      <div v-if="domains.length" class="divide-y divide-zinc-900/15 border border-zinc-900/20">
        <div v-for="d in domains" :key="d.id" class="space-y-2 px-3.5 py-3 text-xs">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <span class="font-mono font-semibold text-zinc-950">{{ d.domain }}</span>
            <div class="flex items-center gap-2">
              <span
                class="border px-1.5 py-0.5 font-mono text-[10px] font-bold"
                :class="
                  d.verified
                    ? 'border-zinc-950 bg-emerald-200 text-zinc-950'
                    : 'border-zinc-950 bg-amber-200 text-zinc-950'
                "
              >
                {{ d.verified ? "VERIFIED" : "PENDING DNS" }}
              </span>
              <button
                v-if="!d.verified"
                type="button"
                :disabled="verifyingDomainId === d.id"
                @click="verifyDomain(d.id)"
                class="brutal-btn-secondary min-h-[36px] px-2.5 py-1"
              >
                {{ verifyingDomainId === d.id ? "Mengecek..." : "Cek DNS" }}
              </button>
              <button
                type="button"
                :disabled="deletingDomainId === d.id"
                @click="deleteDomain(d.id)"
                class="text-xs font-semibold text-rose-600 hover:underline"
              >
                Hapus
              </button>
            </div>
          </div>
          <div
            v-if="!d.verified && d.verificationToken"
            class="flex items-center justify-between gap-2 bg-zinc-50 px-2.5 py-1.5 font-mono text-[11px] text-zinc-700"
          >
            <span class="truncate">TXT: {{ d.verificationToken }}</span>
            <button
              type="button"
              @click="copyTxt(d.verificationToken)"
              class="shrink-0 font-semibold underline"
            >
              Salin
            </button>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>
