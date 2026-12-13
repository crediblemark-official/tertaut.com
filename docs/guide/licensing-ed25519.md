# Licensing & Offline Ed25519

Tertaut menyediakan engine lisensi kriptografis berbasis **Ed25519** untuk aplikasi desktop, CLI, plugin audio/IDE, self-hosted server, hingga lingkungan air-gapped.

---

## 1. 6 Tipe Lisensi Tertaut

**`node_locked` (Kunci per perangkat):** Model ini mengunci 1 lisensi agar hanya bisa aktif di laptop atau PC tertentu (misalnya maksimal 2 hingga 3 perangkat per pembeli). Secara teknis, aktivasi perangkat diikat ke sidik jari perangkat atau HWID (`SHA-256` dengan format `hwid_<32 hex>`, serta fallback BLAKE3 legacy) hingga batas `maxSeats` terpenuhi.

**`floating` (Dipakai bergantian):** Model ini cocok untuk tim atau kantor karena beberapa orang bisa berbagi satu lisensi secara bergantian: jika satu orang menutup aplikasi, jatah pemakaiannya langsung bebas untuk rekan kerja lain. Secara teknis, sistem membatasi jumlah pemakaian bersamaan (_concurrent seat_), sementara aplikasi klien mengirim sinyal rutin ke `/v1/licenses/floating/heartbeat` dan melepas jatah lewat `/release`.

**`perpetual_fallback` (Pakai selamanya untuk versi lama):** Pengguna tetap bisa memakai versi aplikasi yang sudah dibeli meskipun masa langganan pembaruannya berakhir, hanya saja tidak mendapat pembaruan fitur baru setelah itu. Secara teknis, lisensi tetap aktif selamanya untuk versi aplikasi yang dirilis sebelum tanggal `maintenance_expires_at`.

**`domain_bound` (Khusus 1 website):** Lisensi hanya berlaku di alamat situs atau domain tertentu yang didaftarkan, misalnya untuk tema web, plugin CMS, atau aplikasi web self-hosted. Secara teknis, verifikasi memeriksa kecocokan hostname atau domain produksi (`example.com`) melalui parameter `currentDomain`.

**`server_bound` (Khusus 1 server):** Aplikasi hanya diizinkan berjalan di mesin fisik, VPS, atau container server yang sudah didaftarkan. Secara teknis, lisensi diikat ke sidik jari mesin atau identitas container server agar tidak disalin ke server lain tanpa izin.

**`hardware_feature` (Kunci modul perangkat keras):** Model ini membuka fitur atau modul tertentu hanya ketika aplikasi mendeteksi perangkat keras khusus yang terhubung atau terdaftar. Secara teknis, aktivasi mengikat identitas perangkat keras spesifik dengan _feature flags_ di dalam lisensi.

> **Catatan istilah:** **HWID** (_Hardware ID_) adalah kode sidik jari unik perangkat yang dibuat dari identitas mesin (sudah di-hash, jadi data asli perangkat tidak disimpan). **Signed Lease** adalah file atau token izin pakai yang sudah ditandatangani digital (**Ed25519**) agar aplikasi bisa mengecek keasliannya tanpa internet.

---

## 2. Alur Aktivasi & Verifikasi Offline (`<1 ms`)

1. **Aktivasi Online (`POST /v1/licenses/activate`):**
   Client mengirim `licenseKey` dan `hwidHash`. Server memvalidasi kuota seat dan mengembalikan `signedLease` bertanda tangan **Ed25519**.
2. **Verifikasi Lokal (`<1 ms`):**
   SDK di client memverifikasi `signedLease` menggunakan `TERTAUT_PUBLIC_KEY` secara _in-memory_ tanpa koneksi internet (mendukung _grace period_ saat offline).
3. **Air-Gapped (`POST /v1/licenses/airgap/exchange`):**
   Untuk jaringan terisolasi, mesin offline menghasilkan token challenge `TAUT-REQ`, ditukar di mesin online/portal menjadi `TAUT-RES` bertanda tangan Ed25519, lalu diimpor kembali.

```bash
curl -X POST "$TERTAUT_BASE_URL/v1/licenses/activate" \
  -H "Content-Type: application/json" \
  -d '{
    "licenseKey": "TT-LIVE-XXXX-XXXX",
    "hwidHash": "hwid_macbook_01",
    "deviceName": "Workstation-01",
    "format": "json"
  }'
```

---

## 3. Penerbitan Terprogram (S2S)

Jika backend Anda menerbitkan lisensi di luar Hosted Checkout, gunakan `POST /v1/licenses/issue`:

```bash
curl -X POST "$TERTAUT_BASE_URL/v1/licenses/issue" \
  -H "x-tertaut-api-key: $TERTAUT_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "appId": "'"$TERTAUT_APP_ID"'",
    "customerEmail": "pembeli@mail.com",
    "licenseType": "node_locked",
    "maxSeats": 2
  }'
```

---

## 4. Releases & Updater (Maintenance-Gated)

Unggah metadata rilis (`version`, `platform`, `artifactUrl`, `sha256`, `requiresActiveMaintenance`) dari **Dashboard → Releases & Updater**. Aplikasi klien mengecek update lewat:

```http
GET /v1/releases/{app_id}/check?platform=macos&currentVersion=1.0.0&licenseKey=TT-LIVE-XXXX
```

Jika `requiresActiveMaintenance` aktif, server memastikan status lisensi `ACTIVE` dan masa maintenance belum habis sebelum memberikan URL unduhan.

### Contoh Integrasi `domain_bound` & `perpetual_fallback`

```ts
import { verifyEd25519LeaseOffline } from "@tertaut/sdk";

// 1. domain_bound (Web Self-Hosted / CMS / On-Premise)
const domainRes = await verifyEd25519LeaseOffline(lease, {
  publicKeyB64: process.env.TERTAUT_PUBKEY!,
  currentDomain: new URL(request.url).hostname,
});

// 2. perpetual_fallback (Cek batas maintenance update)
const canReceiveUpdates =
  !domainRes.payload?.maintenance_expires_at ||
  Date.now() <= Date.parse(domainRes.payload.maintenance_expires_at);
```

---

## 5. Self-Serve Portal & Package Proxy

- **Customer Portal (`/portal/`):** Pembeli dapat login via _magic link_ untuk melihat lisensi, melepas HWID (**Reset HWID**), melihat riwayat transaksi/struk, serta mengunduh rilis produk untuk lisensi aktif.
- **Package Proxy (`/proxy/{ecosystem}/{app_id}/*`):** Gerbang distribusi privat untuk `npm`, `Composer`, `Cargo`, `Docker`, atau `GitHub` yang hanya terbuka bagi pemegang lisensi aktif.
