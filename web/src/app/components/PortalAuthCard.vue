<script setup lang="ts">
import { useI18n } from "../composables/useI18n";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";

const { locale, t } = useI18n();

defineProps<{
  step: "request" | "verify";
  email: string;
  token: string;
  loading: boolean;
}>();

const emit = defineEmits<{
  "update:email": [val: string];
  "update:token": [val: string];
  requestLink: [];
  verify: [];
  changeEmail: [];
}>();
</script>

<template>
  <div
    v-if="step === 'request'"
    class="grid divide-y-2 divide-slate-950 md:grid-cols-12 md:divide-x-2 md:divide-y-0"
  >
    <form @submit.prevent="emit('requestLink')" class="space-y-4 px-4 py-8 sm:px-6 md:col-span-7">
      <AppInput
        id="portal-email"
        :modelValue="email"
        @update:modelValue="emit('update:email', $event)"
        type="email"
        :label="t('portal.emailLabel')"
        :placeholder="locale === 'en' ? 'name@company.com' : 'nama@perusahaan.com'"
        required
      />
      <AppButton type="submit" class="w-full sm:w-auto" :loading="loading">
        {{ t("portal.sendMagicLink") }}
      </AppButton>
    </form>

    <div class="bg-slate-50 px-4 py-8 sm:px-6 md:col-span-5">
      <p class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
        {{ t("portal.guideTitle") }}
      </p>
      <ul class="mt-3 space-y-2.5 text-xs leading-relaxed text-slate-600">
        <li class="flex items-start gap-2">
          <span class="mt-0.5 font-mono font-bold text-amber-700">01</span>
          <span>{{ t("portal.guideItem1") }}</span>
        </li>
        <li class="flex items-start gap-2">
          <span class="mt-0.5 font-mono font-bold text-amber-700">02</span>
          <span>{{ t("portal.guideItem2") }}</span>
        </li>
        <li class="flex items-start gap-2">
          <span class="mt-0.5 font-mono font-bold text-amber-700">03</span>
          <span>{{ t("portal.guideItem3") }}</span>
        </li>
      </ul>
    </div>
  </div>

  <form v-else @submit.prevent="emit('verify')" class="max-w-lg space-y-4 px-4 py-8 sm:px-6">
    <p class="text-xs leading-relaxed text-slate-600">
      {{ t("portal.verifyHint") }}
    </p>
    <AppInput
      id="portal-token"
      :modelValue="token"
      @update:modelValue="emit('update:token', $event)"
      :label="t('portal.tokenLabel')"
      mono
      required
    />
    <div class="flex flex-col gap-2.5 sm:flex-row sm:flex-wrap sm:items-center sm:gap-3">
      <AppButton type="submit" class="w-full sm:w-auto" :loading="loading">
        {{ t("portal.verify") }}
      </AppButton>
      <AppButton
        type="button"
        variant="secondary"
        class="w-full sm:w-auto"
        :disabled="loading || !email"
        @click="emit('requestLink')"
      >
        {{ t("portal.resendLink") }}
      </AppButton>
      <AppButton
        type="button"
        variant="secondary"
        class="w-full sm:w-auto"
        @click="emit('changeEmail')"
      >
        {{ t("portal.changeEmail") }}
      </AppButton>
    </div>
  </form>
</template>
