# **Blueprint SaaS Software Licensing (Tertaut)**

Arsitektur Produk, Model Bisnis, Strategi Go-To-Market, dan Analisis Kompetitif

# **1\. Ringkasan Eksekutif & Positioning**

- **Nama Konsep:** Tertaut (Working Title)
- **Kategori:** Software Licensing, Entitlement Management, & Usage Metering SaaS untuk Independent Software Vendors (ISV) dan Pengembang Perangkat Lunak Modern.
- **Target Pasar Utama (Wedge):** Pengembang dan B2B ISV aplikasi desktop modern (Rust, Tauri, Electron, Swift), kreator plugin profesional (Audio VST3/AU, CAD, 3D), serta penyedia solusi AI on-premise yang memerlukan proteksi lisensi tangguh tanpa hambatan biaya awal yang memberatkan (\$100 hingga \$750 per bulan).
- **Proposisi Nilai Inti:** _"10 menit pasang, jalan offline tanpa server dengan Ed25519, terhubung otomatis ke Stripe/Polar/Paddle, tanpa jebakan kuota API atau paywall fitur dasar."_

Tertaut dirancang untuk mengatasi kesenjangan struktural pada pasar manajemen lisensi perangkat lunak saat ini: solusi legacy yang terlalu mahal dan kaku untuk tim kecil/menengah, serta gateway pembayaran modern yang hanya menyediakan string lisensi statis tanpa mekanisme verifikasi kriptografis, fingerprinting perangkat keras, maupun penanganan lingkungan offline.

# **2\. Model Bisnis & Struktur Harga (Pricing Wedge)**

## **2.1 Model Monetisasi**

Model monetisasi Tertaut berpusat pada skema **B2B SaaS berbasis langganan bulanan dan tahunan**, di mana metrik penagihan dihitung murni berdasarkan **Active Activations** (jumlah perangkat terverifikasi yang aktif). Pendekatan ini secara sadar menolak pembatasan kuota _API calls_ yang sering menjadi biaya tak terduga (misalnya batas 10.000 panggilan pada paket Starter milik LicenseSpring). Selain itu, Tertaut menyediakan _Free Production Tier_ permanen untuk menggerakkan mesin akuisisi berbasis produk (_Product-Led Growth_).

## **2.2 Struktur Paket**

- **Free (Produksi) — \$0 / bulan**
  - Batas hingga 250 aktivasi aktif.
  - Diizinkan penuh untuk penggunaan produksi komersial.
  - Fitur verifikasi offline kriptografis Ed25519 lengkap, pengelolaan 1 produk, validasi nodelocked, dan webhook standar.
  - _Keunggulan:_ Mengungguli [Cryptlex](https://cryptlex.com/pricing) yang tidak memiliki tier gratis untuk produksi serta [Cryptolens/Devolens](https://authforge.cc/compare/cryptolens/) yang membatasi 10 _keys_.
- **Indie / Pro — \$29 / bulan**
  - Batas hingga 2.500 aktivasi aktif.
  - Panggilan API tanpa batas ketat (_unlimited API calls_ dengan ambang toleransi wajar).
  - Fitur _Floating License_ (concurrency leasing) dan _Local-First Usage Metering_.
  - Akses _White-Label Self-Serve Customer Portal_ bawaan untuk manajemen perangkat mandiri.
- **Scale — \$99 / bulan**
  - Batas hingga 15.000 aktivasi aktif.
  - Dukungan _Custom Domain_ gratis tanpa biaya tersembunyi (menghilangkan biaya _add-on_ sebesar \$995/tahun seperti pada [Keygen](https://keygen.sh/pricing/)).
  - Portal reseller multi-tier untuk distribusi pihak ketiga.
  - Generator lisensi lingkungan terisolasi (_Air-gapped Challenge-Response Generator_).
  - _Immutable audit log_ untuk kepatuhan tata kelola enterprise.
- **Enterprise — Mulai \$399 / bulan**
  - Aktivasi skala besar atau tanpa batas (_custom/unlimited activations_).
  - Integrasi Single Sign-On (SAML SSO / SCIM).
  - Opsi deployment _Dedicated Private Cloud_ atau _Self-Hosted On-Premise_ (kontainer Docker / Helm Charts).
  - Perjanjian Tingkat Layanan (SLA) uptime 99,99% dan _Dedicated Support Engineer_.
  - _Keunggulan:_ Alternatif yang jauh lebih efisien dibandingkan [Nalpeiron Zentitle](https://nalpeiron.com/pricing/) (\$600–\$2.400/bulan) maupun paket Business Plus [LicenseSpring](https://licensespring.com/pricing) (\$750/bulan).

## **2.3 Sumber Pendapatan Tambahan (Expansion Revenue)**

- **Tier Expansion Otomatis:** Peningkatan tier berbasis volume aktivasi secara dinamis seiring bertambahnya basis pengguna akhir vendor.
- **Lisensi Dedicated / Self-Hosted:** Biaya lisensi tahunan untuk instalasi on-premise di infrastruktur privat pelanggan enterprise.
- **Add-on Kepatuhan Khusus:** Modul kepatuhan tingkat lanjut seperti pemenuhan standar SOC 2, HIPAA data export, serta integrasi custom ERP.

# **3\. Fitur Inti & Arsitektur Produk**

## **3.1 Validasi Offline-First Berbasis Kriptografi Ed25519**

Setiap transaksi aktivasi menghasilkan _signed license lease_ berformat JSON/MessagePack yang ditandatangani secara kriptografis menggunakan algoritma kurva eliptis Ed25519 di sisi server Tertaut. SDK menyimpan berkas sewa (_lease_) ini secara lokal di media penyimpanan pengguna akhir.

- **Verifikasi Instan (\<1 ms):** Aplikasi client memvalidasi tanda tangan digital, tanggal kedaluwarsa, identitas perangkat keras, serta _feature flags_ secara deterministik tanpa membuka koneksi internet.
- **Grace Period Fleksibel:** Pengembang dapat mengatur interval toleransi offline (misalnya 7 hingga 30 hari) sebelum perangkat diwajibkan menyegarkan _lease_.
- **Mekanisme Air-Gapped:** Untuk mesin pabrik, studio kreatif terisolasi, atau server on-premise militer/kesehatan, Tertaut menyediakan alur aktivasi _challenge-response_ melalui pertukaran berkas offline terenkripsi atau pemindaian QR Code.

## **3.2 SDK Native Murni untuk Ekosistem Modern**

Menghindari ketergantungan wrapper C/C++ yang kompleks, berat, dan rawan kesalahan memori (_memory corruption_), Tertaut merilis SDK native murni:

- **Dukungan Bahasa:** Rust (`crate` resmi tanpa dependensi bloated), Tauri (plugin native), TypeScript/Node.js, Swift (macOS dan iOS), Go, Python, dan C\#/.NET.
- **Cross-Platform Hardware ID (HWID):** Algoritma sidik jari perangkat keras deterministik lintas OS (Windows, macOS, Linux) yang mengekstrak UUID motherboard, CPU identifier, dan komponen penyimpanan permanen dengan toleransi terhadap pembaruan berkala OS, pembaruan kernel driver, atau pergantian kartu ekspansi modular.

## **3.3 Local-First Usage Metering**

- Pencatatan kuota konsumsi fitur (seperti token eksekusi inference model AI lokal, durasi rendering GPU, atau batas ekspor dokumen) langsung di layer penyimpanan aman lokal.
- Saat koneksi internet tersedia, SDK secara asinkron melakukan sinkronisasi _batch_ terenkripsi ke server Tertaut untuk merekonsiliasi pemakaian tanpa mengganggu latensi operasi pengguna.

## **3.4 Konektor Billing & Merchant of Record (MoR) 1-Klik**

Tertaut menyediakan antarmuka konfigurasi webhook native dua arah untuk mengotomatisasi siklus hidup entitlement:

- **Integrasi Global & Regional:** Terhubung langsung ke Stripe, Polar.sh, Paddle, serta payment gateway regional seperti Xendit dan Midtrans.
- **Automasi Entitlement:**
  - Penerbitan dan pengiriman kunci secara otomatis segera setelah transaksi pembayaran sukses.
  - Pembaruan instan terhadap kuota atau kemampuan fitur ketika pengguna melakukan _upgrade_ atau _downgrade_.
  - Pencabutan hak akses (_revocation_) dan pemblokiran kunci secara otomatis bila terjadi _cancellation_, _refund_, atau _chargeback dispute_.

## **3.5 White-Label Self-Serve Customer & Reseller Portal**

- **Customer Portal:** Portal web mandiri berbasis autentikasi _Magic-Link_ yang memungkinkan pengguna akhir melihat perangkat yang sedang aktif, memindahkan lisensi, dan mereset kunci (melepas ikatan HWID) secara mandiri tanpa memerlukan intervensi tim dukungan teknis vendor.
- **Reseller Portal (Tier Scale/Enterprise):** Antarmuka multi-tier bagi mitra penjualan, integrator sistem, dan distributor untuk menerbitkan, mengalokasikan kuota, dan mengelola lisensi klien akhir di bawah sub-organisasi terkelola.

## **3.6 Migrator 1-Klik Tanpa Ganti Kunci**

Fitur migrasi data yang memungkinkan ISV mengimpor basis data lisensi lama dari penyedia pihak ketiga:

- **Kompatibilitas Penuh:** Mendukung impor langsung dari [Lemon Squeezy](https://www.creem.io/blog/polar-sh-vs-lemonsqueezy) (yang akan menghentikan pemrosesan transaksi pada 31 Maret 2027), Polar.sh, dan Keygen.
- **Zero Disruption:** Kunci lisensi lama yang telah berada di tangan ribuan pengguna akhir dipertahankan tanpa mengharuskan pengguna melakukan re-registrasi atau mengganti string lisensi mereka.

# **4\. Peta Keunggulan Kompetitif**

Tabel berikut menyajikan perbandingan analitis antara Tertaut dengan penyedia solusi lisensi dan platform monetisasi terkemuka:

| Dimensi Evaluasi                | Tertaut                       | Cryptlex                                                     | LicenseSpring                                                                                           | Keygen                         | Polar.sh / Lemon Squeezy                                                              |
| :------------------------------ | :---------------------------- | :----------------------------------------------------------- | :------------------------------------------------------------------------------------------------------ | :----------------------------- | :------------------------------------------------------------------------------------ |
| **Harga Masuk Dasar**           | Free (\$0) / Pro \$29/bln     | \$100/bln (tanpa free tier)                                  | \$199/bln (Starter)                                                                                     | \$100/bln (Tier Pro)           | Gratis \+ Biaya Transaksi (MoR)                                                       |
| **Free Tier Produksi**          | Ya (Hingga 250 aktivasi)      | Tidak ada ([Cryptlex Pricing](https://cryptlex.com/pricing)) | Tidak ada                                                                                               | Tidak ada                      | Ya (hanya pemrosesan bayar)                                                           |
| **Metrik Pembatasan**           | Aktivasi Perangkat Aktif      | Aktivasi & Floating Seats                                    | API Request (Maks 10.000)                                                                               | Request / Aktivasi Bersama     | Persentase Nilai Transaksi                                                            |
| **Dukungan SDK Native Rust**    | Ya (Crate native murni)       | Wrapper C/C++                                                | Tidak ada ([Software Advice](https://www.softwareadvice.com/license-management/licensespring-profile/)) | API HTTP mentah                | Tidak ada                                                                             |
| **Validasi Offline Ed25519**    | Ya (\<1 ms verifikasi)        | Terbatas (Format custom)                                     | Lisensi file offline                                                                                    | Ya (Kriptografi Ed25519)       | Tidak ada validasi offline native                                                     |
| **Hardware Fingerprinting**     | Ya (Tahan OS update)          | Ya                                                           | Ya                                                                                                      | Manual (Kirim payload)         | Tidak ada ([LicenseSeat vs Polar.sh](https://licenseseat.com/alternative-to-polarsh)) |
| **Self-Serve Customer Portal**  | Bawaan (Semua paket)          | Hanya paket \$300+/bln                                       | Lisensi enterprise add-on                                                                               | Tidak ada (Harus buat sendiri) | Portal penagihan standar                                                              |
| **White-Label & Custom Domain** | Termasuk di paket \$99/bln    | Paket skala tinggi                                           | Tersedia di tier \$750/bln                                                                              | Add-on seharga \$995/tahun     | Terbatas                                                                              |
| **Konektor Billing Native**     | Stripe, Polar, Paddle, Xendit | Webhook kustom manual                                        | Terbatas ke payment link                                                                                | Webhook kustom manual          | Terintegrasi langsung internal                                                        |

# **5\. Strategi Go-To-Market (GTM) & Pertahanan Bisnis (Moat)**

## **5.1 Penetrasi Berbasis Komunitas Niche (Community-Driven Wedge)**

- **Ekosistem Rust & Tauri:** Menjadi standar de facto manajemen lisensi bagi ekosistem Tauri dan Rust desktop yang sedang berkembang pesat sebagai alternatif Electron yang ringan. Tertaut akan menyediakan `crates.io` module siap pakai dengan integrasi 3 baris kode.
- **Komunitas Kreatif & Audio DSP:** Membangun dokumentasi rujukan dan contoh implementasi untuk framework plugin audio C++/JUCE dan Rust (VST3, AU, CLAP) serta plugin visual 3D (Blender, CAD) yang selama ini terbebani oleh solusi iLok yang rumit dan mahal bagi pengembang independen.
- **Contoh Boilerplate Produksi:** Merilis repositori open-source teruji (contoh: template "Tauri \+ SvelteKit \+ Tertaut \+ Stripe") yang dapat di-_clone_ dan siap digunakan dalam hitungan menit.

## **5.2 Strategi Engineering-as-Marketing**

- **Pustaka Open-Source HWID:** Mengembangkan dan merilis library fingerprinting mesin lintas platform (Windows, macOS, Linux) sebagai proyek open-source terpisah. Proyek ini akan menjadi corong akuisisi organik utama bagi pengembang yang mencari solusi di GitHub.
- **Free Developer Utilities:** Menyediakan aplikasi berbasis web gratis untuk memvalidasi algoritma kunci lisensi, generator EULA perangkat lunak komersial, dan alat pengujian implementasi challenge-response offline.

## **5.3 Pertahanan Bisnis Jangka Panjang (Defensible Moats)**

- **Switching Cost Alami yang Tinggi:** Ketika SDK lisensi Tertaut dikompilasi ke dalam biner perangkat lunak yang didistribusikan ke puluhan ribu mesin pengguna akhir, pengembang menghadapi risiko regresi dan hambatan operasional yang sangat tinggi untuk mengganti penyedia lisensi di masa depan.
- **Integrasi Jalur Data Kritis:** Posisi Tertaut di persimpangan antara lapisan penagihan (billing webhook), identifikasi perangkat (HWID registry), dan telemetri hak akses (_entitlement states_) menjadikannya infrastruktur inti operasional yang esensial bagi kelangsungan bisnis vendor.

# **6\. Breakdown Produk & Sektor yang Membutuhkan Sistem Lisensi**

Secara umum, setiap perangkat lunak yang tidak berjalan murni 100% di cloud vendor—atau yang mendistribusikan biner, modul, maupun kode sumber ke perangkat atau infrastruktur server pelanggan—memerlukan sistem lisensi dan manajemen _entitlement_. Berikut adalah 7 kategori pasar utama beserta karakteristik kebutuhannya:

## **6.1 Aplikasi Desktop Komersial (macOS, Windows, Linux)**

- **Contoh Produk:** Developer tools (GUI database, API client, Git client), aplikasi produktivitas dan catatan _local-first_, utilitas sistem operasi, serta aplikasi berbasis Rust/Tauri, Electron, Swift, dan C\#/.NET.
- **Kebutuhan Lisensi:** Skema _node-locked_ (pembatasan 2–3 perangkat aktif per pengguna), model lisensi _perpetual fallback_ dengan masa pembaruan 1 tahun (_maintenance/update expiry_), serta validasi _offline_ agar aplikasi tetap berfungsi penuh tanpa koneksi internet.

## **6.2 Plugin Kreatif, Audio, Video & CAD/3D**

- **Contoh Produk:** Plugin audio DAW (VST3, AU, AAX), _add-on_ Blender/Unreal Engine/Unity, plugin editing video dan visual (Photoshop, Premiere Pro, After Effects), serta add-in CAD/BIM (Excel, AutoCAD, Revit).
- **Kebutuhan Lisensi:** Validasi offline yang sangat ketat dengan pengikatan HWID (lingkungan studio kreatif sering terisolasi dari internet dan sangat rentan pembajakan biner), serta dukungan _floating license_ untuk penggunaan bersama di tim studio atau agensi.

## **6.3 Aplikasi AI Lokal / On-Premise & Agen Otomasi**

- **Contoh Produk:** Runner LLM lokal, aplikasi sintesis suara dan video AI berbasis akselerasi GPU lokal, coding assistant on-premise, serta perkakas otomasi alur kerja internal yang dieksekusi langsung di perangkat pengguna atau infrastruktur enterprise.
- **Kebutuhan Lisensi:** Pengukuran kuota lokal (_local-first usage metering_) untuk pencatatan konsumsi token inference, durasi rendering, atau ekspor data; mekanisme _feature gating_ (mengunci kapabilitas Pro/pemrosesan batch); serta lisensi berbasis alokasi _seat_ tim.

## **6.4 Software Enterprise On-Premise, Self-Hosted & Air-Gapped**

- **Contoh Produk:** Sistem ERP/CRM _self-hosted_, perangkat lunak sistem informasi rumah sakit dan peralatan medis, _cybersecurity appliance_, software analisis teknik sipil/manufaktur, serta sistem sektor publik dan pertahanan.
- **Kebutuhan Lisensi:** Aktivasi _air-gapped_ tanpa akses internet sama sekali (via mekanisme berkas atau QR _challenge-response_), server _floating license on-premise_ untuk konkurensi kursi (_concurrent seats_), serta portal reseller bertingkat untuk mitra integrator sistem.

## **6.5 CLI Tools, SDK, Library & Paket Komersial untuk Developer**

- **Contoh Produk:** Pustaka komponen UI komersial (React, Vue, Flutter, WPF), CLI productivity tools berbayar, kontainer Docker komersial, serta SDK mesin kalkulasi/grafis spesifik.
- **Kebutuhan Lisensi:** Verifikasi lisensi yang ramah lingkungan CI/CD (pemeriksaan saat fase _build-time_ maupun _runtime_), hak akses berbasis domain web atau registrasi organisasi, serta restriksi akses terhadap versi rilis tertentu.

## **6.6 Script, Mod, Game Server Add-on & Ekosistem Komunitas**

- **Contoh Produk:** Script server FiveM, plugin Minecraft/Roblox, tema dan plugin komersial WordPress atau Shopify, serta bot trading dan indikator finansial (MetaTrader/NinjaTrader).
- **Kebutuhan Lisensi:** Pengikatan kunci lisensi ke HWID, alamat IP, atau Server-ID untuk mencegah kebocoran redistribusi ilegal, manajemen langganan berulang otomatis via Stripe/Polar, dan pencabutan akses seketika saat terjadi _refund_ atau _chargeback_.

## **6.7 Software Embedded, IoT & Perangkat Keras (Hardware-Enabled Features)**

- **Contoh Produk:** Firmware mesin manufaktur/medis, kamera pengawas atau sensor IoT pintar, pengendali mesin CNC, serta sistem terminal kiosk dan POS di lapangan.
- **Kebutuhan Lisensi:** Model _feature-on-demand_ (mengaktifkan modul kapabilitas perangkat keras melalui kunci digital tanpa pergantian fisik), pengukuran pemakaian (_consumption metering_), dan ketersediaan SDK ultra-ringan dengan jejak memori minim untuk arsitektur ARM, RTOS, atau Linux embedded.

## **Prioritas Segmen Awal (Top 3 Wedge untuk Tertaut)**

- **Prioritas 1: Aplikasi Desktop Modern (Rust/Tauri/Electron/Swift) & AI Lokal** — Merupakan segmen dengan pertumbuhan tercepat yang saat ini belum terlayani secara optimal oleh vendor legacy yang mahal dan kaku.
- **Prioritas 2: Plugin Audio/Kreatif & Add-in** — Memiliki titik nyeri (_pain point_) tertinggi terhadap pembajakan digital serta ketergantungan mutlak pada validasi offline yang andal.
- **Prioritas 3: Script/Mod/Plugin Komersial** — Memiliki volume transaksi harian tinggi dan membutuhkan jembatan otomatis antara proses checkout (Stripe/Polar) dengan penegakan keamanan identitas perangkat (HWID/Server-ID) secara nyata.

# **7\. Skenario Penggunaan untuk Web & Android**

Sistem lisensi Tertaut dapat digunakan untuk aplikasi Web maupun Android, namun mekanisme validasi dan tujuannya berbeda dari aplikasi desktop:

## **A. Untuk Aplikasi Web**

### **1\. Web App Self-Hosted / On-Premise (Lisensi Penuh)**

- **Target produk:** Template/boilerplate SaaS komersial (Next.js, Laravel, PHP), tema/plugin WordPress, dan aplikasi web Docker yang di-install di server pembeli.
- **Mekanisme:** Validasi dilakukan di sisi backend (server) menggunakan domain binding (mengunci lisensi ke nama domain tertentu), server-ID, atau batas jumlah pengguna/seat aktif, termasuk verifikasi token Ed25519 atau panggilan API Tertaut dari server.

### **2\. Web SaaS Cloud Milik Sendiri (Entitlement & Metering Engine)**

- **Target produk:** Aplikasi SaaS multi-tenant yang berjalan di server vendor sendiri.
- **Mekanisme:** Tidak digunakan untuk anti-pembajakan, melainkan sebagai mesin pengatur paket & kuota (feature flags Free/Pro/Enterprise, batas anggota tim, dan usage metering) yang tersinkronisasi otomatis dengan Stripe, Polar, atau Xendit. Validasi wajib berjalan di backend (bukan di JavaScript frontend agar tidak di-bypass melalui DevTools).

## **B. Untuk Aplikasi Android**

### **1\. Aplikasi B2B, Kiosk/POS & Sideload (Sangat Cocok)**

- **Target produk:** Aplikasi kasir/POS, perangkat scanner gudang, tablet medis/lapangan, aplikasi enterprise internal, dan APK berbayar yang didistribusikan langsung di luar Play Store.
- **Mekanisme:** Menggunakan SDK Kotlin/Java untuk mengikat lisensi ke hardware identifier perangkat (ANDROID\_ID / Android Keystore) serta mendukung verifikasi token Ed25519 secara offline ketika koneksi internet di lapangan tidak stabil.

### **2\. Aplikasi Konsumen di Google Play Store (Batasan Kebijakan)**

- Kebijakan Google Play melarang penggunaan sistem license key eksternal untuk membuka fitur berbayar pada aplikasi konsumen umum (wajib memakai Google Play Billing).
- Pengecualian berlaku untuk skenario lisensi korporat B2B di mana perusahaan klien membeli kontrak di luar aplikasi dan pengguna cukup masuk/aktivasi akun di dalam APK.

# **8\. Strategi Ekosistem GitHub Publik, Open-Core & License-Gated Package Proxy**

## **A. Realitas Teknis Repo Publik di GitHub**

Jika 100% source code dipublikasikan di repo GitHub terbuka, sistem license key tidak dapat mencegah pembajakan secara teknis karena siapa pun dapat melakukan clone dan menghapus logika validasi lisensi dari kode sumber. File LICENSE (seperti Business Source License atau Proprietary) di GitHub berfungsi sebagai perlindungan hukum/DMCA, bukan perlindungan teknis.

## **B. 4 Pola Monetisasi Proyek Berbasis GitHub Publik**

- **1\. Pola Open-Core (Contoh: n8n, Cal.com, GitLab):** Repo GitHub publik hanya memuat versi Community/Core. Fitur Enterprise/Pro (SAML SSO, audit log, RBAC lanjutan) disimpan di repo private atau modul/kontainer terpisah yang aktif dengan license key valid.
- **2\. License-Gated Package Registry (Contoh: Laravel Nova, Spatie):** Repo dokumentasi/issue tracker tetap publik, tetapi paket kode aslinya di-host di private registry (npm, composer, cargo, pip, Docker registry). Pembeli menginstal paket memakai license key sebagai password/token akses.
- **3\. Open Wrapper \+ Compiled Binary Engine:** Bagian UI/CLI dibuka di GitHub publik untuk transparansi komunitas, sedangkan mesin inti didistribusikan sebagai binary terkompilasi (Rust, Go, C++, WebAssembly) dengan verifikasi token Ed25519 di dalamnya.
- **4\. Cloud-Connected Services:** Kode aplikasi dibuka di GitHub, namun layanan bernilai tinggi yang membutuhkan server (cloud sync, AI inference credits, relay server, auto-updater) hanya berjalan dengan license/API key aktif.

## **C. Fitur Pembeda Tertaut: Private Repo & Package Proxy**

Untuk merebut pasar pembuat boilerplate SaaS, UI kit, dan developer library yang belum digarap oleh Cryptlex maupun LicenseSpring, Tertaut menyediakan fitur bawaan "License-Gated Package Proxy":

- Vendor menghubungkan repo GitHub private atau private registry (npm, Composer, Cargo, Docker) ke Tertaut.
- Pembeli menggunakan license key sebagai token autentikasi saat melakukan instalasi atau docker pull.
- Akses instalasi dan pembaruan otomatis tercabut (revoked) jika langganan berakhir atau terjadi refund/chargeback, tanpa perlu mengelola server registry sendiri.

# **9\. Strategi Hybrid: Model Entitlement RevenueCat \+ Konektor MoR (Creem.io)**

## **A. Evaluasi Menjadi MoR Sendiri (ala Creem.io)**

- [Creem.io](https://www.creem.io/pricing) beroperasi sebagai Merchant of Record (MoR) dengan tarif 3,9% \+ \$0,40 per transaksi tanpa biaya bulanan, menanggung pajak global (VAT/GST di 190+ negara), faktur, affiliate, credit wallet, serta fitur [license key dasar](https://docs.creem.io/features/addons/licenses).
- **Kelebihan jika Tertaut menjadi MoR sendiri:** Developer cukup memakai satu platform untuk pembayaran global sekaligus proteksi lisensi penuh (HWID, offline Ed25519, floating, package proxy).
- **Risiko utama:** Menjadi MoR berarti Tertaut menjadi penjual legal atas transaksi pengguna, sehingga harus mengurus kepatuhan pajak lintas negara, menanggung fraud/chargeback, dan melewati underwriting perbankan yang berat di fase awal.

## **B. Adopsi Model RevenueCat \+ Konektor MoR (Rekomendasi Terbaik)**

- [RevenueCat](https://www.revenuecat.com/pricing) bukan MoR, melainkan "single source of truth" untuk status langganan dan entitlement lintas platform (iOS, Android, dan [Web Billing](https://www.revenuecat.com/billing)), dengan skema [gratis hingga \$2.500 Monthly Tracked Revenue (MTR), lalu 1% MTR](https://www.appsetupkit.com/blog/revenuecat-pricing).
- **Celah pasar:** RevenueCat dominan di mobile dan web, tetapi tidak dirancang untuk aplikasi desktop (HWID locking, offline Ed25519), floating license, air-gapped, maupun private package registry.
- **Arsitektur Pilihan untuk Tertaut:** Tertaut berperan sebagai Unified Licensing & Entitlement Engine lintas Desktop, AI Lokal, Web, Mobile, dan GitHub/Package Registry, lalu terhubung plug-and-play via webhook ke MoR pihak ketiga seperti Creem.io, Paddle, Polar, Stripe, atau Xendit/Midtrans untuk urusan pajak dan pembayaran.
- **Skema Harga Aktif (Bagian 2.2) vs Wacana "1% MTR":** Saat ini sistem produksi menggunakan skema paket tetap berbasis kuota aktivasi aktif (`Free $0 / Indie Pro $29 / Scale $99 / Enterprise $399`) sesuai Bagian 2.2. Opsi _1% MTR_ pada paragraf di atas dicatat sebagai referensi evaluasi alternatif, belum diaktifkan di billing engine.

# **10\. Strategi Pembayaran Indonesia & Global (Dual-Track Connector)**

## **A. Kondisi Ekosistem di Indonesia**

- Hingga saat ini belum ada platform di Indonesia yang menyerupai RevenueCat (unified entitlement lintas desktop, mobile, dan web) maupun MoR global yang menanggung pajak internasional.
- Pengajuan payment gateway langsung seperti Xendit atau Midtrans umumnya mensyaratkan legalitas badan usaha (PT/CV), sehingga menyulitkan developer indie perorangan.
- Platform lokal yang paling mendekati adalah [Mayar.id](https://mayar.id/software-and-saas), sebuah commerce & billing platform yang menghubungkan merchant ke payment service provider berizin di Indonesia (QRIS, Virtual Account, GoPay, DANA, ShopeePay, Alfamart) tanpa perlu mendaftar ke banyak payment gateway, serta telah menyediakan [fitur License Key & SaaS Billing](https://mayar.id/features).
- Namun, Mayar masih memiliki keterbatasan untuk skenario licensing mendalam: validasi lisensi hanya berupa REST API string dasar (tanpa HWID locking, tanpa validasi offline Ed25519, tanpa SDK native desktop/AI, dan tanpa floating/air-gapped license) serta terbatas untuk transaksi lokal dalam Rupiah (IDR) sebagaimana dijelaskan pada [panduan integrasi Mayar](https://ahmadrosid.com/blog/integrating-mayar-id-payments).

## **B. Opsi Jualan Global dari Indonesia Tanpa Badan Hukum Luar Negeri**

- Developer Indonesia tetap dapat menerima pembayaran global (USD/EUR) tanpa mendirikan perusahaan di luar negeri melalui MoR global yang mendukung payout ke Indonesia, seperti [Polar.sh](https://polar.sh/docs/merchant-of-record/supported-countries) (payout via Stripe Connect Express), [Creem.io](https://docs.creem.io/merchant-of-record/supported-countries), dan [Paddle](https://www.paddle.com/help/start/intro-to-paddle/which-countries-are-supported-by-paddle).

## **C. Arsitektur Dual-Track Connector pada Tertaut**

Untuk membebaskan developer Indonesia dari kerumitan izin payment gateway sekaligus memberikan proteksi lisensi penuh, Tertaut menerapkan strategi Dual-Track Connector:

- **1\. Track Lokal (Indonesia \- IDR):** Integrasi webhook 1-klik dengan Mayar.id (untuk developer indie tanpa PT/CV) serta Xendit/Midtrans (untuk perusahaan berbadan hukum).
- **2\. Track Global (Internasional \- USD/EUR):** Integrasi webhook 1-klik dengan Polar.sh, Creem.io, dan Paddle.

Dengan skema ini, developer cukup menanamkan 1 SDK Tertaut untuk mendapatkan HWID locking, validasi offline Ed25519, local-first AI metering, dan Package Proxy, sementara urusan checkout dan kepatuhan pajak ditangani oleh konektor pembayaran yang dipilih.

# **11\. Roadmap Transisi & Upgrade Tertaut (Dari MoR \+ Lisensi Dasar)**

## **A. Kondisi Awal & Positioning Baru**

- Tertaut sudah memiliki fondasi modul Merchant of Record (MoR) dan sistem lisensi dasar.
- **Positioning utama yang ditonjolkan:** _"Platform Jualan & Proteksi Software untuk Developer: Checkout \+ Pajak beres, Lisensi Offline \+ HWID \+ Package Proxy juga beres dalam satu tempat."_

## **B. Pembagian Batas Risiko Modul MoR**

- **1\. MoR Tertaut Fokus ke Pasar Lokal (Indonesia/ASEAN):** Memanfaatkan integrasi payment gateway lokal (QRIS, Virtual Account, e-wallet) melalui skema split payment / sub-account resmi dari penyedia berizin untuk kepatuhan regulasi dan pencairan dana.
- **2\. Pasar Global (USD/EUR) via Konektor Eksternal:** Menyediakan opsi koneksi akun Creem.io, Polar.sh, atau Paddle agar Tertaut tidak menanggung langsung beban registrasi dan pelaporan pajak VAT/GST di puluhan yurisdiksi luar negeri.

## **C. 3 Tahap Upgrade Fitur Lisensi (Tanpa Merombak Sistem Lama)**

- **1\. Tahap 1 — Ed25519 Signed Offline Token (Quick Win):** Menambahkan tanda tangan kriptografis Ed25519 pada payload JSON aktivasi (license\_id, hwid, features, expired\_at) di endpoint yang sudah ada agar aplikasi klien dapat memvalidasi lisensi secara offline (\<1 ms).
- **2\. Tahap 2 — SDK Awal & Self-Serve Portal:** Merilis SDK ringan untuk TypeScript/JS (Electron, Tauri, Next.js, Node.js) dan PHP/Laravel atau C\#/.NET lengkap dengan HWID fingerprinting serta portal pelanggan untuk reset perangkat mandiri.
- **3\. Tahap 3 — Diferensiasi Lanjutan:** Meluncurkan fitur GitHub/Package Registry Proxy (npm, Composer, Cargo, Docker) serta Local-First AI Usage Metering.
