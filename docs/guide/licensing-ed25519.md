# Licensing & Offline Ed25519

Tertaut menyediakan engine lisensi kriptografis berbasis **Ed25519** untuk aplikasi desktop, CLI, plugin audio/IDE, self-hosted server, hingga lingkungan air-gapped.

---

## 1. Matriks 6 Tipe Lisensi

| Tipe (`licenseType`)     | Cocok Untuk                                               | Mekanisme Binding & Validasi                                                                |
| :----------------------- | :-------------------------------------------------------- | :------------------------------------------------------------------------------------------ |
| **`node_locked`**        | Aplikasi desktop (Tauri, Electron, macOS/Windows), plugin | Terikat ke HWID perangkat (`blake3` fingerprint) hingga batas `maxSeats`.                   |
| **`floating`**           | Tim / lab / enterprise dengan pemakaian bergantian        | Batas concurrent seat aktif; klien mengirim `/v1/licenses/floating/heartbeat` & `/release`. |
| **`perpetual_fallback`** | Model lisensi seumur hidup + masa update berbayar         | Lisensi tetap aktif selamanya untuk versi yang dirilis sebelum `maintenance_expires_at`.    |
| **`domain_bound`**       | SaaS self-hosted, WordPress/CMS plugin, tema web          | Terikat ke hostname/domain produksi (`example.com`).                                        |
| **`server_bound`**       | Backend on-premise, Docker/VM appliance, agent server     | Terikat ke fingerprint mesin/container server.                                              |
| **`hardware_feature`**   | Software berbasis dongle/hardware/GPU atau modul khusus   | Mengikat aktivasi ke identitas perangkat keras spesifik dan feature flags.                  |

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

---

## 5. Self-Serve Portal & Package Proxy

- **Customer Portal (`/portal/`):** Pembeli dapat login via _magic link_ untuk melihat lisensi mereka dan melakukan **Reset HWID** mandiri.
- **Package Proxy (`/proxy/{ecosystem}/{app_id}/*`):** Gerbang distribusi privat untuk `npm`, `Composer`, `Cargo`, `Docker`, atau `GitHub` yang hanya terbuka bagi pemegang lisensi aktif.
