<script setup lang="ts">
import BrandLogo from "./BrandLogo.vue";
</script>

<template>
  <footer class="border-t border-slate-200 bg-surface">
    <div
      class="mx-auto flex max-w-6xl flex-col justify-between gap-6 px-4 py-10 text-sm text-slate-600 sm:flex-row sm:items-center sm:px-6"
    >
      <div>
        <a href="/" class="inline-flex items-center transition-opacity hover:opacity-85">
          <BrandLogo :size="26" />
        </a>
        <p class="mt-2 text-xs text-slate-600">
          Software Licensing, Entitlement &amp; Payment Automation.
        </p>
        <p class="mt-2 font-mono text-[11px] text-slate-600">
          © {{ new Date().getFullYear() }} Tertaut. All rights reserved.
        </p>
      </div>
      <div class="flex flex-wrap gap-6 text-xs font-semibold text-slate-700">
        <a href="/pricing/" class="min-h-[44px] inline-flex items-center hover:text-slate-950">
          Harga
        </a>
        <a href="/tools/" class="min-h-[44px] inline-flex items-center hover:text-slate-950">
          Ed25519 Inspector
        </a>
        <a href="/portal/" class="min-h-[44px] inline-flex items-center hover:text-slate-950">
          Customer Portal
        </a>
        <a
          href="/dashboard/products"
          class="min-h-[44px] inline-flex items-center hover:text-slate-950"
        >
          Vendor Dashboard
        </a>
      </div>
    </div>
  </footer>
</template>
