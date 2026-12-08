<script setup lang="ts">
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";

defineProps<{
  appId: string;
  publicKey: string;
  viewMode: "live" | "test";
  displayApiKey: string;
  activeRevealedKey: string;
  confirmRotateApiKey: boolean;
  confirmRotateTestApiKey: boolean;
  rotatingApiKey: boolean;
  rotatingTestApiKey: boolean;
}>();

const emit = defineEmits<{
  copyEnv: [];
  copyAppId: [];
  copyPubKey: [];
  copyApiKey: [];
  rotateLive: [];
  cancelRotateLive: [];
  rotateTest: [];
  cancelRotateTest: [];
}>();
</script>

<template>
  <div class="divide-y divide-slate-200 border-b border-slate-200 bg-surface">
    <div class="flex flex-wrap items-center justify-between gap-3 bg-slate-50 px-4 py-3.5 lg:px-6">
      <div>
        <h2 class="flex items-center gap-2 text-sm font-bold text-slate-950">
          <AppIcon name="key" :size="15" />
          <span>Kredensial Developer</span>
        </h2>
        <p class="mt-0.5 text-xs text-slate-600">
          Identitas produk, public key offline client, dan secret S2S API key.
        </p>
      </div>
      <AppButton variant="secondary" size="sm" @click="emit('copyEnv')">Salin .env</AppButton>
    </div>

    <div
      class="flex flex-col gap-2 px-4 py-3.5 sm:flex-row sm:items-center sm:justify-between lg:px-6"
    >
      <div class="min-w-0">
        <div class="flex items-center gap-2">
          <span class="text-xs font-bold text-slate-950">App ID</span>
          <AppBadge>TERTAUT_APP_ID · PUBLIK</AppBadge>
        </div>
        <p class="mt-0.5 text-xs text-slate-600">Aman ditanam di aplikasi client atau checkout.</p>
      </div>
      <div class="flex shrink-0 items-center gap-2">
        <code
          class="rounded border border-slate-200 bg-slate-50 px-2.5 py-1.5 font-mono text-xs font-semibold text-slate-900"
        >
          {{ appId }}
        </code>
        <AppButton variant="secondary" size="sm" @click="emit('copyAppId')">Salin</AppButton>
      </div>
    </div>

    <div
      class="flex flex-col gap-2 px-4 py-3.5 sm:flex-row sm:items-center sm:justify-between lg:px-6"
    >
      <div class="min-w-0">
        <div class="flex items-center gap-2">
          <span class="text-xs font-bold text-slate-950">Ed25519 Public Key</span>
          <AppBadge tone="success">TERTAUT_PUBLIC_KEY · OFFLINE</AppBadge>
        </div>
        <p class="mt-0.5 text-xs text-slate-600">
          Ditanam di binary client untuk verifikasi &lt;1 ms.
        </p>
      </div>
      <div class="flex min-w-0 items-center gap-2 sm:max-w-md">
        <code
          class="min-w-0 truncate rounded border border-slate-200 bg-slate-50 px-2.5 py-1.5 font-mono text-xs text-slate-900"
          :title="publicKey"
        >
          {{ publicKey || "Memuat public key..." }}
        </code>
        <AppButton variant="secondary" size="sm" class="shrink-0" @click="emit('copyPubKey')">
          Salin
        </AppButton>
      </div>
    </div>

    <div class="space-y-2.5 px-4 py-3.5 lg:px-6">
      <div class="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <span class="text-xs font-bold text-slate-950">S2S Secret API Key</span>
            <AppBadge :tone="viewMode === 'test' ? 'info' : 'warning'">
              {{ viewMode === "test" ? "TERTAUT_API_KEY · TEST" : "TERTAUT_API_KEY · LIVE" }}
            </AppBadge>
          </div>
          <p class="mt-0.5 text-xs text-slate-600">
            {{
              viewMode === "test"
                ? "Gunakan di backend untuk uji coba tanpa memengaruhi saldo."
                : "Gunakan hanya di backend server produksi Anda."
            }}
          </p>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <code
            :class="
              activeRevealedKey
                ? 'border-amber-300 bg-amber-50 font-bold'
                : 'border-slate-200 bg-slate-50'
            "
            class="rounded border px-2.5 py-1.5 font-mono text-xs text-slate-900"
          >
            {{ displayApiKey }}
          </code>
          <AppButton
            v-if="activeRevealedKey"
            variant="accent"
            size="sm"
            @click="emit('copyApiKey')"
          >
            Salin
          </AppButton>
          <template v-if="viewMode === 'test'">
            <AppButton
              :variant="confirmRotateTestApiKey ? 'danger' : 'secondary'"
              size="sm"
              :loading="rotatingTestApiKey"
              @click="emit('rotateTest')"
            >
              {{ confirmRotateTestApiKey ? "Konfirmasi" : "Regenerate" }}
            </AppButton>
            <AppButton
              v-if="confirmRotateTestApiKey"
              variant="ghost"
              size="sm"
              @click="emit('cancelRotateTest')"
            >
              Batal
            </AppButton>
          </template>
          <template v-else>
            <AppButton
              :variant="confirmRotateApiKey ? 'danger' : 'secondary'"
              size="sm"
              :loading="rotatingApiKey"
              @click="emit('rotateLive')"
            >
              {{ confirmRotateApiKey ? "Konfirmasi" : "Regenerate" }}
            </AppButton>
            <AppButton
              v-if="confirmRotateApiKey"
              variant="ghost"
              size="sm"
              @click="emit('cancelRotateLive')"
            >
              Batal
            </AppButton>
          </template>
        </div>
      </div>

      <p
        v-if="
          (viewMode === 'live' && confirmRotateApiKey) ||
          (viewMode === 'test' && confirmRotateTestApiKey)
        "
        class="rounded-none border border-rose-200 bg-rose-50 px-3 py-2 text-xs font-medium text-rose-800"
      >
        Merotasi API Key akan langsung menonaktifkan key lama. Klik Konfirmasi untuk menerbitkan key
        baru.
      </p>
      <p
        v-else-if="activeRevealedKey"
        class="rounded-none border border-amber-200 bg-amber-50 px-3 py-2 text-xs font-medium text-amber-900"
      >
        API Key penuh hanya ditampilkan satu kali selama sesi aktif. Simpan ke `.env` backend Anda.
      </p>
    </div>
  </div>
</template>
