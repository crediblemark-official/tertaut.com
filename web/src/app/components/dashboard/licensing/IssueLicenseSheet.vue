<script setup lang="ts">
import AppIcon from "../../AppIcon.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

defineProps<{
  open: boolean;
  email: string;
  seats: number;
  expiryDays?: number;
  issuing: boolean;
}>();

const emit = defineEmits<{
  close: [];
  submit: [];
  "update:email": [v: string];
  "update:seats": [v: number];
  "update:expiryDays": [v: number | undefined];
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
