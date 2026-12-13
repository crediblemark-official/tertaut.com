# Licensing & Offline Ed25519

Tertaut menyediakan engine lisensi kriptografis berbasis **Ed25519** untuk aplikasi desktop, CLI, plugin audio/IDE, self-hosted server, hingga lingkungan air-gapped.

---

## 1. Matriks 6 Tipe Lisensi

| Tipe (`licenseType`)     | Bahasa Sederhana (Untuk Pengguna / Tim)                                                      | Istilah Teknis & Cara Kerja                                                                                       |
| :----------------------- | :------------------------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------------------------------- |
| **`node_locked`**        | **Kunci per perangkat:** 1 lisensi hanya aktif di laptop/PC tertentu (mis. maksimal 2–3).    | Terikat ke sidik jari perangkat/HWID (`SHA-256` `hwid_<32 hex>`, fallback BLAKE3 legacy) hingga batas `maxSeats`. |
| **`floating`**           | **Dipakai bergantian:** Cocok untuk tim; jika 1 orang menutup aplikasi, jatahnya bebas lagi. | Batas pemakaian bersamaan (_concurrent seat_); klien mengirim `/v1/licenses/floating/heartbeat` & `/release`.     |
| **`perpetual_fallback`** | **Pakai selamanya:** Meski langganan habis, versi lama tetap bisa dipakai terus.             | Tetap aktif selamanya untuk versi yang dirilis sebelum tanggal `maintenance_expires_at`.                          |
| **`domain_bound`**       | **Khusus 1 website:** Lisensi hanya berlaku di alamat domain tertentu.                       | Terikat ke hostname/domain produksi (`example.com`) lewat pengecekan `currentDomain`.                             |
| **`server_bound`**       | **Khusus 1 server:** Aplikasi hanya boleh berjalan di mesin/VPS yang didaftarkan.            | Terikat ke sidik jari mesin atau container server.                                                                |
| **`hardware_feature`**   | **Kunci modul perangkat keras:** Membuka fitur tertentu hanya di perangkat keras khusus.     | Mengikat aktivasi ke identitas perangkat keras spesifik dan _feature flags_.                                      |

> **Catatan istilah:** **HWID** (_Hardware ID_) adalah kode sidik jari unik perangkat yang dibuat dari identitas mesin (sudah di-hash, jadi data asli perangkat tidak disimpan). **Signed Lease** adalah file/token izin pakai yang sudah ditandatangani digital (**Ed25519**) agar aplikasi bisa mengecek keasliannya tanpa internet.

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
