# Tertaut v3.0 — Unified Licensing, Entitlement & MoR Connector

**"10 menit pasang, jalan offline tanpa server dengan Ed25519, terhubung ke webhook Midtrans/Xendit/Mayar/Stripe/Polar/Paddle/Creem (checkout langsung untuk Xendit/Mayar/Stripe), tanpa jebakan kuota API."**

---

## Fitur Utama Tertaut v3.0

1. **Kartu Kredensial Developer Terpadu:** Semua identitas produk (**App ID**, **Ed25519 Public Key**, dan **S2S Secret API Key**) ada di tab **Ringkasan** workspace produk — lengkap dengan rotasi API Key (`POST /v1/products/{app_id}/rotate-api-key`), tombol **Salin `.env`**, dan **SDK Quickstart** interaktif.
2. **Multi-Model Lisensi & Kupon Harga:** Mendukung _Node-Locked_ (batas perangkat tetap), _Floating / Concurrent_ (batas pemakai bersamaan dengan _heartbeat_), _Perpetual + Maintenance Expiry_, _Subscription_, serta manajemen paket harga bertingkat (**Multi-Plan Pricing**) & **Kupon Diskon** untuk Hosted Checkout (`/pay/?app={app_id}`).
3. **Validasi _Offline_ & _Air-Gapped_ (Ed25519):** Verifikasi kunci lokal dalam `<1 ms` tanpa internet menggunakan _signed lease_ **Ed25519**, lengkap dengan _grace period_ dan pertukaran challenge _air-gap_ (`TAUT-REQ` / `TAUT-RES`) untuk jaringan terisolasi.
4. **Releases & Updater (Maintenance-Gated):** Publikasikan rilis installer (`version`, `platform`, `artifactUrl`, `sha256`, changelog) dan lindungi akses pembaruan versi otomatis (`GET /v1/releases/{app_id}/check`) hanya bagi lisensi yang masa maintenance-nya masih aktif.
5. **Smart HWID, Domain & Device Binding:** Mengikat lisensi ke _hardware fingerprint_ (`blake3` CPU/motherboard/machine-id dengan toleransi drift), _domain/server-ID_, atau `ANDROID_ID`, dengan opsi deteksi _virtual machine_.
6. **Local-First Usage Metering & Prepaid Credit Wallets:** Mencatat kuota pemakaian secara lokal (`/v1/metering/sync`) serta mendukung saldo kredit prabayar (`topup` / `debit`) untuk fitur AI atau konsumsi API.
7. **Self-Serve Customer Portal & Package Proxy:** Halaman pembeli (`/portal/`) untuk manajemen perangkat & **Reset HWID** mandiri, serta _License-Gated Package Proxy_ (`/proxy/{ecosystem}/{app_id}/*`) untuk repo `npm`, `Composer`, `Cargo`, `Docker`, atau GitHub _private_.
8. **Dual-Track MoR & Outbound Webhooks:** Otomatis menerbitkan dan mencabut lisensi dari webhook pembayaran (`/v1/webhooks/{provider}/{app_id}`) serta mengirim notifikasi event real-time ke server Anda via **Outbound Webhook** bertanda tangan HMAC-SHA256.

---

## Dokumentasi Cepat

- [Panduan Mulai Cepat (Getting Started)](/docs/guide/getting-started/)
- [Panduan Fitur & Arsitektur Developer](/docs/guide/developer-guide/)
- [Konfigurasi Environment (.env)](/docs/guide/environment/)
- [Server-to-Server & Control Plane API](/docs/api/server-to-server/)
- [Ekosistem SDK (Rust, Tauri, TS, Python, JVM, C++, Go, C#, Swift)](/docs/api/sdk/)
- [Hosted Checkout & Sandbox Simulator](/docs/reference/demo-checkout/)
