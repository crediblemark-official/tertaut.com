# Tertaut v3.0 — Unified Licensing, Entitlement & MoR Connector

**"10 menit pasang, jalan offline tanpa server dengan Ed25519, terhubung otomatis ke Mayar/Xendit/Stripe/Polar/Paddle/Creem, tanpa jebakan kuota API."**

---

## 8 Fitur Lisensi Inti di Tertaut

1. **Multi-Model Lisensi:** Mendukung _Node-Locked_ (batas perangkat tetap), _Floating / Concurrent_ (batas pemakai bersamaan dengan _heartbeat_), _Perpetual + Maintenance Expiry_ (beli putus dengan batas pembaruan versi), serta _Subscription_ & _Trial_ berbatas waktu.
2. **Validasi _Offline_ & _Air-Gapped_ (Ed25519):** Verifikasi kunci lokal dalam `<1 ms` tanpa internet menggunakan _signed lease_ **Ed25519**, lengkap dengan _grace period_ dan aktivasi berbasis file/QR (`TAUT-REQ` / `TAUT-RES`) untuk lingkungan tanpa jaringan.
3. **Smart HWID, Domain & Device Binding:** Mengikat lisensi ke _hardware fingerprint_ (desktop Windows/macOS/Linux), _domain/server-ID_ (web _self-hosted_ & _game server_), atau `ANDROID_ID` (APK B2B/POS), plus deteksi _virtual machine_ opsional (`detect_virtual_machine`).
4. **Feature Flags & Entitlements:** Mengatur modul atau fitur spesifik apa saja yang terbuka pada suatu paket (misalnya `ai_pro`, `export_4k`, `max_seats`) langsung dari konfigurasi lisensi.
5. **Local-First Usage Metering:** Mencatat dan membatasi kuota pemakaian berbasis konsumsi (misalnya jumlah _render_, _inference_ AI, atau ekspor) secara lokal dan menyinkronkannya secara _batch_ saat online.
6. **Self-Serve HWID Reset (Portal Pelanggan):** Halaman khusus (`/portal`) bagi pembeli untuk melihat perangkat yang sedang terhubung dan melepaskan (_deactivate_) perangkat lama secara mandiri.
7. **License-Gated Package Proxy:** Mengubah kunci lisensi menjadi token autentikasi (`/proxy/{ecosystem}/{app_id}/*`) untuk mengunduh paket privat (`npm`, `Composer`, `Cargo`, `Docker`, atau repo GitHub _private_).
8. **Otomatisasi Penerbitan & Pencabutan (`Revoke`):** Terbit otomatis lewat _Checkout_ Tertaut (`/pay/`), _Webhook_ (Mayar/Xendit/Midtrans/Stripe/Polar/Paddle/Creem), atau _Server API_ (`POST /v1/licenses/issue`), serta otomatis tercabut saat terjadi _refund_, _chargeback_, atau langganan berakhir.

---

## Dokumentasi Cepat

- [Panduan Fitur & Integrasi Developer](/guide/developer-guide)
- [Server-to-Server & Control Plane API](/api/server-to-server)
- [Ekosistem SDK (Rust, Tauri, TS, Python, JVM, C++, Go, C#, Swift)](/api/sdk)
