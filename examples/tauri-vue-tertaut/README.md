# Tertaut Tauri v2 + Vue 3 Full-Feature Example

Contoh aplikasi desktop Tauri v2 + Vue 3 yang terintegrasi penuh dengan `tauri-plugin-tertaut`:

- **Runtime Config & Public Key:** Membaca `TERTAUT_SERVER_URL`, `TERTAUT_PRODUCT_ID` (default: `app_demo_desktop`), dan `TERTAUT_PUBLIC_KEY_B64` (otomatis mengambil public key dari `/v1/products/:id/public-key` untuk preview).
- **Hardware Fingerprint (HWID):** Menampilkan `primaryHash` dan sinyal perangkat (`osFamily`, `cpuId`, `diskSerial`).
- **Aktivasi & Verifikasi Ed25519 Offline:** Aktivasi lisensi (`TT-DEMO-9012-A1B2` dari `bun run db:seed`), verifikasi offline, grace period, dan entitlement gate `pro_dsp`.
- **Usage Metering:** Antrean offline `trackUsage()` dan sinkronisasi `syncUsage()` ke `/v1/metering/sync`.
- **Floating Seat & Auto-Updater:** Heartbeat/release kursi floating dan cek rilis terbaru (`/v1/releases/check`).
- **Dwi-Bahasa (`ID | EN`):** Switcher bahasa instan di header.

## Cara Menjalankan dengan Data Seed Demo

1. Di root repo Tertaut, jalankan migrasi + seed demo + server:
   ```bash
   bun run db:seed
   bun run dev:server
   ```
2. Ambil `publicKeyB64` untuk `app_demo_desktop`:
   ```bash
   curl -s http://localhost:3000/v1/products/app_demo_desktop/public-key
   ```
3. Jalankan aplikasi Tauri:
   ```bash
   cd examples/tauri-vue-tertaut
   bun install
   TERTAUT_PUBLIC_KEY_B64="<publicKeyB64>" bun run tauri dev
   ```
4. Uji aktivasi menggunakan kunci demo dari seed:
   - `TT-DEMO-9012-A1B2` (node-locked)
   - `TT-TEST-8841-C3D4` (floating)
