<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import AppIcon from "../../AppIcon.vue";

const { t } = useI18n();
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";

const props = defineProps<{
  appId: string;
  publicKey: string;
  license: any | null;
  activations: any[];
  loadingActivations: boolean;
  revoking: boolean;
  unlinkingActId: string | null;
}>();

const emit = defineEmits<{
  close: [];
  revoke: [id: string];
  reactivate: [id: string];
  unlink: [licenseId: string, activationId: string];
  copyJson: [json: string];
}>();

const confirmRevoke = ref(false);

const inspectorPayload = computed(() => {
  const lic = props.license;
  if (!lic) return "";
  return JSON.stringify(
    {
      app_id: props.appId,
      license_key: lic.licenseKey,
      license_type: lic.licenseType,
      max_seats: lic.maxSeats,
      active_seats: lic.activeSeats ?? props.activations.length,
      status: lic.status,
      domain_binding: lic.domainBinding || null,
      public_key: props.publicKey || "ed25519_key",
      exp: lic.expiresAt || null,
    },
    null,
    2
  );
});
</script>

<template>
  <div class="min-w-0">
    <div v-if="license" class="divide-y-2 divide-slate-950">
      <div
        class="flex min-h-[44px] flex-wrap items-center justify-between gap-2 border-b border-slate-950 bg-slate-50 px-4 py-2 lg:px-5"
      >
        <div class="min-w-0 truncate font-mono text-xs font-extrabold text-slate-950">
          {{ license.licenseKey }}
        </div>
        <div class="flex shrink-0 items-center gap-1.5">
          <template v-if="license.status === 'ACTIVE'">
            <div v-if="confirmRevoke" class="flex items-center gap-1">
              <AppButton
                variant="danger"
                size="sm"
                class="!min-h-0 !h-[26px] !px-2.5 !py-0 text-[11px]"
                :loading="revoking"
                @click="
                  confirmRevoke = false;
                  emit('revoke', license.id);
                "
              >
                {{ t("licInspector.sure") }}
              </AppButton>
              <AppButton
                variant="secondary"
                size="sm"
                class="!min-h-0 !h-[26px] !px-2.5 !py-0 text-[11px]"
                @click="confirmRevoke = false"
              >
                {{ t("licInspector.cancel") }}
              </AppButton>
            </div>
            <AppButton
              v-else
              variant="secondary"
              size="sm"
              class="!min-h-0 !h-[26px] !px-2.5 !py-0 text-[11px]"
              @click="confirmRevoke = true"
            >
              <span class="text-rose-700">Revoke</span>
            </AppButton>
          </template>
          <AppButton
            v-else
            variant="secondary"
            size="sm"
            class="!min-h-0 !h-[26px] !px-2.5 !py-0 text-[11px]"
            :loading="revoking"
            @click="emit('reactivate', license.id)"
          >
            {{ t("licInspector.activate") }}
          </AppButton>
          <AppButton
            variant="ghost"
            size="sm"
            class="!min-h-0 !h-[26px] !px-1.5 !py-0"
            :aria-label="t('licInspector.closeAria')"
            :title="t('licInspector.closeTitle')"
            @click="emit('close')"
          >
            <AppIcon name="close" :size="14" />
          </AppButton>
        </div>
      </div>

      <div class="min-h-[96px] divide-y divide-slate-200">
        <div class="flex h-12 items-center justify-between gap-2 px-5">
          <span class="truncate text-xs font-semibold text-slate-950">
            {{ license.customerEmail }} · {{ activations.length }}/{{ license.maxSeats }} seats
          </span>
          <span class="font-mono text-[10px] font-bold uppercase tracking-wider text-slate-500">
            HWID
          </span>
        </div>
        <div v-if="loadingActivations" class="flex h-12 items-center px-5 text-xs text-slate-600">
          {{ t("licInspector.loadingAct") }}
        </div>
        <div
          v-else-if="activations.length === 0"
          class="flex h-12 items-center px-5 text-xs text-slate-600"
        >
          {{ t("licInspector.noDevices") }}
        </div>
        <ul v-else class="divide-y divide-slate-200 bg-surface">
          <li
            v-for="act in activations"
            :key="act.id"
            class="flex h-12 items-center justify-between gap-2 px-5 text-xs"
          >
            <div class="min-w-0 truncate">
              <span class="font-semibold text-slate-900">
                {{ act.deviceName || t("licInspector.defaultDevice") }}
              </span>
              <span class="ml-2 font-mono text-[11px] text-slate-500">{{ act.hwidHash }}</span>
            </div>
            <AppButton
              variant="ghost"
              size="sm"
              class="!min-h-[36px] !px-2.5 !py-0 sm:!min-h-0 sm:!h-[26px]"
              :disabled="unlinkingActId === act.id"
              @click="emit('unlink', license.id, act.id)"
            >
              <span class="text-rose-700">{{ t("licInspector.unlink") }}</span>
            </AppButton>
          </li>
        </ul>
      </div>

      <div>
        <div
          class="flex h-12 items-center justify-between border-b-2 border-slate-950 bg-surface px-5"
        >
          <span class="font-mono text-[10px] font-bold uppercase tracking-wider text-slate-600">
            {{ t("licInspector.metadataTitle") }}
          </span>
          <AppButton
            variant="secondary"
            size="sm"
            class="min-h-[28px] sm:min-h-[28px] px-2.5"
            @click="emit('copyJson', inspectorPayload)"
          >
            {{ t("licInspector.copyJson") }}
          </AppButton>
        </div>
        <div class="overflow-hidden bg-slate-950">
          <pre class="overflow-x-auto p-4 font-mono text-[11.5px] leading-relaxed text-emerald-400"
            >{{ inspectorPayload }}
    </pre>
        </div>
      </div>
    </div>
  </div>
</template>
