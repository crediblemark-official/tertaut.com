<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import BottomSheet from "../common/BottomSheet.vue";

const props = defineProps<{
  open: boolean;
  appId: string;
}>();

const emit = defineEmits<{
  close: [];
  created: [id?: string];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const newEmail = ref("");
const newExternalId = ref("");
const newName = ref("");
const creating = ref(false);

async function submit() {
  if (!newEmail.value.trim()) return;
  creating.value = true;
  try {
    const res = await apiJson<{ id: string }>(
      `/v1/products/${encodeURIComponent(props.appId)}/customers`,
      {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          email: newEmail.value.trim(),
          externalUserId: newExternalId.value.trim() || undefined,
          name: newName.value.trim() || undefined,
        }),
      }
    );
    newEmail.value = "";
    newExternalId.value = "";
    newName.value = "";
    emit("toast", "Customer ditambahkan");
    emit("created", res?.id);
    emit("close");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menyimpan customer"), "error");
  } finally {
    creating.value = false;
  }
}
</script>

<template>
  <BottomSheet :open="open" title="Tambah Pelanggan" maxWidth="lg" @close="emit('close')">
    <form @submit.prevent="submit" class="space-y-4 p-5 text-sm">
      <AppInput
        id="cus-email"
        v-model="newEmail"
        type="email"
        label="Email Pelanggan (Utama)"
        placeholder="budi@acme.id"
        required
      />
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppInput
          id="cus-ext"
          v-model="newExternalId"
          label="App User ID (Opsional)"
          placeholder="usr_9921"
          mono
        />
        <AppInput
          id="cus-name"
          v-model="newName"
          label="Nama (Opsional)"
          placeholder="Budi Santoso"
        />
      </div>
      <div class="flex justify-end gap-2 pt-2">
        <AppButton variant="secondary" @click="emit('close')">Batal</AppButton>
        <AppButton type="submit" variant="accent" :loading="creating">Tambah</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
