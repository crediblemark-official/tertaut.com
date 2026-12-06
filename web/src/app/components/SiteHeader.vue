<template>
  <header class="sticky top-0 z-30 border-b border-slate-200/80 bg-[#FAF8F5]/90 backdrop-blur">
    <div class="mx-auto flex max-w-6xl items-center justify-between px-4 py-3.5 sm:px-6">
      <a href="/" class="flex items-center gap-2.5 font-semibold tracking-tight text-slate-900">
        <span
          class="flex h-7 w-7 items-center justify-center rounded-md bg-slate-900 text-xs font-bold text-amber-400"
        >
          T
        </span>
        <span>Tertaut</span>
        <span
          class="rounded border border-amber-300/70 bg-amber-50 px-1.5 py-0.5 font-mono text-[10px] font-medium text-amber-800"
        >
          v3.0
        </span>
      </a>

      <nav class="hidden items-center gap-6 text-sm font-medium text-slate-600 md:flex">
        <a href="/pricing/" class="transition hover:text-slate-900">Harga</a>
        <a href="/tools/" class="transition hover:text-slate-900">Dev Tools</a>
        <a href="/portal/" class="transition hover:text-slate-900">Customer Portal</a>
      </nav>

      <div class="flex items-center gap-3">
        <a href="/login/" class="text-sm font-medium text-slate-700 hover:text-slate-900">
          Masuk
        </a>
        <a
          href="/dashboard/"
          class="rounded-lg bg-slate-900 px-3.5 py-2 text-sm font-semibold text-white transition hover:bg-slate-800"
        >
          Dashboard
        </a>
      </div>
    </div>
  </header>
</template>
