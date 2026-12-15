<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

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
  resStatus.value = t("resellerSub.addForm.saving");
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
    resStatus.value = t("resellerSub.addForm.addedStatus", { name: data.name });
    resName.value = "";
    resEmail.value = "";
    emit("created", data.resellerApiKey || "");
    emit("toast", t("resellerSub.addForm.addedToast", { name: data.name }));
    emit("refresh");
    emit("close");
  } catch (e: any) {
    const msg = extractApiError(e?.message, t("resellerSub.addForm.createError"));
    resStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    creating.value = false;
  }
}
</script>

<template>
  <BottomSheet
    :open="open"
    :title="t('resellerSub.addForm.title')"
    maxWidth="lg"
    @close="emit('close')"
  >
    <form @submit.prevent="createReseller" class="space-y-4 p-5 text-sm">
      <AppInput
        id="reseller-name"
        v-model="resName"
        :label="t('resellerSub.addForm.nameLabel')"
        :placeholder="t('resellerSub.addForm.namePlaceholder')"
        required
      />
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
        <div class="sm:col-span-2">
          <AppInput
            id="reseller-email"
            v-model="resEmail"
            type="email"
            :label="t('resellerSub.addForm.emailLabel')"
            :placeholder="t('resellerSub.addForm.emailPlaceholder')"
            required
          />
        </div>
        <AppInput
          id="reseller-seats"
          v-model="resSeats"
          type="number"
          :label="t('resellerSub.addForm.seatsLabel')"
          mono
        />
      </div>
      <p
        v-if="resStatus"
        role="status"
        class="rounded-none border border-slate-200 bg-slate-50 px-3 py-2 text-xs text-slate-700"
      >
        {{ resStatus }}
      </p>
      <div class="flex justify-end gap-2 pt-2">
        <AppButton variant="secondary" @click="emit('close')">{{
          t("resellerSub.addForm.cancel")
        }}</AppButton>
        <AppButton type="submit" :loading="creating">{{
          t("resellerSub.addForm.submit")
        }}</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
