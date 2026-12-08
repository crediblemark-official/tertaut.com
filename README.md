# tertaut.com — Software Licensing, Entitlement & Dual-Track Billing Engine

> **Versi 3.0.0** • Single Container Architecture (Rust + Astro/Vue)
> **Status**: Core Licensing, Ed25519 Offline Leases, Dual-Track Webhooks & Package Proxy aktif; beberapa fitur enterprise/eksperimental berlabel `BETA` atau `LAB` (lihat [development-plan.md](./docs/planning/development-plan.md)).

---

## ⚡ Tech Stack & Fondasi

- **Backend (`crates/tertaut-server`)**: Rust (`axum` + `sqlx` + PostgreSQL + `better-auth.rs`), 1 container (`tertaut_app`) di port `3000`.
- **Shared Core (`crates/tertaut-core`)**: Pure-Rust Ed25519 signing/verification (`<1 ms`), JSON & MessagePack lease, HWID fingerprinting (`blake3`), air-gapped challenge-response (`TAUT-REQ` / `TAUT-RES`), dan local-first usage metering.
- **Native Rust SDK & Plugin**: `crates/tertaut-sdk`, `crates/tauri-plugin-tertaut`, `crates/tertaut-ffi` (C ABI).
- **Multi-Language SDKs (`packages/`)**: `@tertaut/sdk` (TypeScript/WebCrypto), `packages/sdk-python`, `packages/sdk-jvm`, `packages/sdk-cpp`, `packages/sdk-dotnet`, `packages/sdk-swift`, `packages/sdk-go`.
- **Frontend (`web/`)**: Astro + Vue 3 SPA Dashboard (`/dashboard`, `/pay`, `/portal`, `/tools`).
- **Verifikasi**: `cargo test --workspace` (unit tests + PostgreSQL integration test) dan `bun run build:web`.

---

## 📁 Struktur Workspace

```text
tertaut/
├── Cargo.toml                  # Rust workspace
├── crates/
│   ├── tertaut-core/           # Ed25519 lease, HWID (blake3), air-gap, metering
│   ├── tertaut-sdk/            # Native Rust client SDK
│   ├── tertaut-ffi/            # C ABI (cdylib / staticlib + tertaut.h)
│   ├── tauri-plugin-tertaut/   # Tauri v2 plugin + guest-js
│   └── tertaut-server/         # Axum HTTP API + SQLx migrations + better-auth.rs
├── packages/
│   ├── sdk/                    # @tertaut/sdk (TypeScript / WebCrypto)
│   ├── sdk-python/             # Python SDK (cryptography + blake2b)
│   ├── sdk-jvm/                # Java 17+ / Kotlin / Android SDK
│   ├── sdk-cpp/                # C++17 / JUCE header wrapper
│   ├── sdk-dotnet/             # C# / .NET FFI wrapper
│   ├── sdk-swift/              # Swift FFI wrapper
│   └── sdk-go/                 # Go cgo FFI wrapper
├── web/                        # Astro + Vue 3 frontend & dashboard
├── docs/                       # VitePress documentation & planning
├── deploy/helm/tertaut/        # Helm chart (Kubernetes)
├── examples/tauri-vue-tertaut/ # Tauri v2 + Vue 3 example
├── docker-compose.yml          # Production compose
├── docker-compose.dev.yml      # Local Postgres 16 dev container
└── .env.example                # Environment variable template
```

---

## 🚀 Panduan Memulai Cepat (Local Development)

### 1. Prasyarat

- **Rust** (stable toolchain) + `libicu-dev` & `pkg-config`
- **Bun** 1.3+ (untuk build Astro/Vue & VitePress)
- **PostgreSQL 16** (atau via Docker Compose)

### 2. Database PostgreSQL & Environment

```bash
cp .env.example .env
docker compose -f docker-compose.dev.yml up -d
```

Migrasi database SQLx (`crates/tertaut-server/migrations/`) berjalan **otomatis** saat `tertaut-server` dijalankan.

### 3. Jalankan Mode Development

```bash
bun install
bun run build:web
cargo run -p tertaut-server
```

Atau jalankan server, web, dan docs secara paralel:

```bash
bun run dev
```

- **Server & Web**: `http://localhost:3000`
- **Health Check**: `http://localhost:3000/health`

### 4. Menjalankan Test

```bash
cargo test --workspace
cd packages/sdk && bun test && bun run typecheck
bun run build:web
```
