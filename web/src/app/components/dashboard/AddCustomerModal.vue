<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, extractApiError } from "../../lib/api";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import BottomSheet from "../common/BottomSheet.vue";

const props = defineProps<{
  open: boolean;
  appId: string;
}>();

const { t } = useI18n();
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
    emit("toast", t("customers.added"));
    emit("created", res?.id);
    emit("close");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("customers.addFail")), "error");
  } finally {
    creating.value = false;
  }
}
</script>

<template>
  <BottomSheet :open="open" :title="t('customers.addTitle')" maxWidth="lg" @close="emit('close')">
    <form @submit.prevent="submit" class="space-y-4 p-5 text-sm">
      <AppInput
        id="cus-email"
        v-model="newEmail"
        type="email"
        :label="t('customers.emailPrimary')"
        placeholder="budi@acme.id"
        required
      />
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppInput
          id="cus-ext"
          v-model="newExternalId"
          :label="t('customers.appUserId')"
          placeholder="usr_9921"
          mono
        />
        <AppInput
          id="cus-name"
          v-model="newName"
          :label="t('customers.nameOpt')"
          placeholder="Budi Santoso"
        />
      </div>
      <div class="flex justify-end gap-2 pt-2">
        <AppButton variant="secondary" @click="emit('close')">{{
          t("customers.cancel")
        }}</AppButton>
        <AppButton type="submit" variant="accent" :loading="creating">{{
          t("customers.addBtn")
        }}</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
