<template>
  <footer class="border-t border-zinc-900/15 bg-white">
    <div
      class="mx-auto flex max-w-6xl flex-col justify-between gap-6 px-4 py-10 text-sm text-zinc-600 sm:flex-row sm:items-center sm:px-6"
    >
      <div>
        <p class="font-bold text-zinc-950">Tertaut</p>
        <p class="mt-1 text-xs">
          Software Licensing, Entitlement Management &amp; Dual-Track Billing Engine.
        </p>
        <p class="mt-2 font-mono text-[11px] text-zinc-400">
          © {{ new Date().getFullYear() }} Tertaut. All rights reserved.
        </p>
      </div>
      <div class="flex flex-wrap gap-6 text-xs font-semibold text-zinc-700">
        <a href="/pricing/" class="hover:text-zinc-950">Harga</a>
        <a href="/tools/" class="hover:text-zinc-950">Ed25519 Inspector</a>
        <a href="/portal/" class="hover:text-zinc-950">Customer Portal</a>
        <a href="/dashboard/products" class="hover:text-zinc-950">Vendor Dashboard</a>
      </div>
    </div>
  </footer>
</template>
