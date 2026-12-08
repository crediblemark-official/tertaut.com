<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  close: [];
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
    emit("close");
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
  <BottomSheet :open="open" title="Tambah Mitra Reseller" maxWidth="lg" @close="emit('close')">
    <form @submit.prevent="createReseller" class="space-y-4 p-5 text-sm">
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
      <p
        v-if="resStatus"
        role="status"
        class="rounded-none border border-slate-200 bg-slate-50 px-3 py-2 text-xs text-slate-700"
      >
        {{ resStatus }}
      </p>
      <div class="flex justify-end gap-2 pt-2">
        <AppButton variant="secondary" @click="emit('close')">Batal</AppButton>
        <AppButton type="submit" :loading="creating">Tambah</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
