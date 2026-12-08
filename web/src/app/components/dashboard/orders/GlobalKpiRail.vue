<script setup lang="ts">
import { formatCurrency } from "../../../lib/api";
import TelemetryStrip, { type TelemetryCell } from "../../common/TelemetryStrip.vue";

defineProps<{
  productsCount: number;
  totalActive: number;
  activeConnectorsCount: number;
  activeConnectorsText: string;
  availableCents: number;
}>();

const emit = defineEmits<{
  goPayout: [];
}>();
</script>

<template>
  <TelemetryStrip
    :items="
      [
        {
          id: 'products',
          idx: '01',
          icon: 'layers',
          label: 'Total Produk',
          value: String(productsCount),
          sub: '// Ed25519 keypair per produk',
        },
        {
          id: 'licenses',
          idx: '02',
          icon: 'key',
          label: 'Lisensi Aktif',
          value: String(totalActive),
          sub: '// Siap verifikasi offline',
          subClass: 'font-medium text-emerald-700',
        },
        {
          id: 'connectors',
          idx: '03',
          icon: 'plug',
          label: 'Konektor Aktif',
          value: String(activeConnectorsCount),
          sub: `// ${activeConnectorsText}`,
        },
        {
          id: 'payout',
          idx: '04',
          icon: 'landmark',
          label: 'Saldo Siap Cair',
          value: formatCurrency(availableCents, 'IDR'),
          valueClass: 'text-amber-700',
          sub: '// Settlement & penarikan →',
          clickable: true,
        },
      ] satisfies TelemetryCell[]
    "
    @select="(id) => id === 'payout' && emit('goPayout')"
  />
</template>
