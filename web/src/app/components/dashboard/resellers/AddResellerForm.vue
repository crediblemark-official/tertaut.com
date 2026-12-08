<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

const emit = defineEmits<{
  created: [resellerApiKey: string];
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const resName = ref("");
const resEmail = ref("");
const resSeats = ref(25);
const resStatus = ref("");
const creating = ref(false);

async function createReseller() {
  creating.value = true;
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
    emit("created", data.resellerApiKey || "");
    emit("toast", `Reseller ${data.name} ditambahkan`);
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, "Gagal membuat reseller");
    resStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    creating.value = false;
  }
}
</script>

<template>
  <section class="space-y-4 p-4 lg:col-span-5 lg:p-6">
    <div>
      <h2 class="flex items-center gap-2 text-sm font-bold text-slate-950">
        <AppIcon name="users" :size="15" />
        <span>Tambah Mitra Reseller</span>
      </h2>
      <p class="mt-0.5 text-xs text-slate-600">Delegasikan kuota seat ke distributor eksternal.</p>
    </div>
    <form @submit.prevent="createReseller" class="space-y-3.5">
      <AppInput
        id="reseller-name"
        v-model="resName"
        label="Nama Mitra"
        placeholder="PT Integrator Nusantara"
        required
      />
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
        <div class="sm:col-span-2">
          <AppInput
            id="reseller-email"
            v-model="resEmail"
            type="email"
            label="Email Kontak"
            placeholder="mitra@perusahaan.id"
            required
          />
        </div>
        <AppInput id="reseller-seats" v-model="resSeats" type="number" label="Kuota Seat" mono />
      </div>
      <AppButton type="submit" block :loading="creating">Tambah</AppButton>
      <p
        v-if="resStatus"
        role="status"
        class="rounded-none border border-slate-200 bg-slate-50 px-3 py-2 text-xs text-slate-700"
      >
        {{ resStatus }}
      </p>
    </form>
  </section>
</template>
