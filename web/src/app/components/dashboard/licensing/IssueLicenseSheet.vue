<script setup lang="ts">
import AppIcon from "../../AppIcon.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

defineProps<{
  open: boolean;
  email: string;
  licenseType: string;
  seats: number;
  expiryDays?: number;
  domain: string;
  issuing: boolean;
}>();

const emit = defineEmits<{
  close: [];
  submit: [];
  "update:email": [v: string];
  "update:licenseType": [v: string];
  "update:seats": [v: number];
  "update:expiryDays": [v: number | undefined];
  "update:domain": [v: string];
}>();
</script>

<template>
  <BottomSheet :open="open" title="Terbitkan Lisensi Baru" @close="emit('close')">
    <form @submit.prevent="emit('submit')" class="divide-y divide-slate-200">
      <div class="space-y-4 p-5">
        <AppInput
          id="iss-modal-email"
          :modelValue="email"
          @update:modelValue="(v) => emit('update:email', v)"
          type="email"
          label="Email Pembeli"
          placeholder="pembeli@perusahaan.co.id"
          required
        />

        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppInput
            id="iss-modal-seats"
            :modelValue="seats"
            @update:modelValue="(v) => emit('update:seats', Math.max(1, Number(v) || 1))"
            type="number"
            label="Max Seats"
            mono
          />
          <AppInput
            id="iss-modal-exp"
            :modelValue="expiryDays ?? ''"
            @update:modelValue="(v) => emit('update:expiryDays', v ? Number(v) : undefined)"
            type="number"
            label="Kadaluwarsa (Hari)"
            placeholder="Perpetual"
            mono
          />
        </div>

        <details class="border border-slate-300 bg-slate-50 px-3 py-2">
          <summary
            class="cursor-pointer font-mono text-[11px] font-bold uppercase tracking-wider text-slate-700"
          >
            Opsi Lanjutan (Model &amp; Domain)
          </summary>
          <div class="mt-3 grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div class="space-y-1.5">
              <label
                for="iss-modal-type"
                class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
              >
                Model Lisensi
              </label>
              <select
                id="iss-modal-type"
                :value="licenseType"
                @change="(e) => emit('update:licenseType', (e.target as HTMLSelectElement).value)"
                class="min-h-[44px] w-full rounded-none border-[1.5px] border-slate-950 bg-surface px-3 font-mono text-xs text-slate-950 focus:bg-amber-50/40 focus:outline-none"
              >
                <option value="node_locked">node_locked (Default)</option>
                <option value="floating">floating</option>
                <option value="perpetual_fallback">perpetual_fallback</option>
                <option value="domain_bound">domain_bound</option>
                <option value="server_bound">server_bound</option>
                <option value="hardware_feature">hardware_feature</option>
              </select>
            </div>
            <AppInput
              id="iss-modal-dom"
              :modelValue="domain"
              @update:modelValue="(v) => emit('update:domain', v)"
              label="Domain Binding"
              placeholder="app.klien.com"
              mono
            />
          </div>
        </details>
      </div>

      <div class="flex items-center justify-end gap-2 bg-slate-50 px-5 py-3">
        <AppButton variant="secondary" size="sm" @click="emit('close')">Batal</AppButton>
        <AppButton variant="accent" size="sm" type="submit" :loading="issuing">
          <AppIcon name="plus" :size="14" />
          <span>Terbitkan Lisensi</span>
        </AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
