# Stage 1: Build Unified Astro + Vue Frontend (web/ -> dist/)
FROM oven/bun:1-debian AS frontend-builder
WORKDIR /app
COPY package.json bun.lock ./
COPY web ./web
RUN bun install --frozen-lockfile || bun install
RUN bun run build:web

# Stage 2: Build Rust single-binary backend (tertaut-server)
FROM rust:1.86-bookworm AS rust-builder
RUN apt-get update && apt-get install -y --no-install-recommends libicu-dev pkg-config perl make && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml ./
COPY crates ./crates
RUN cargo build --release --bin tertaut-server

# Stage 3: Minimal runtime image (Enterprise Self-Hosted / Production)
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libicu72 curl && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=rust-builder /app/target/release/tertaut-server /usr/local/bin/tertaut-server
COPY --from=frontend-builder /app/dist ./dist
ENV PORT=3000
ENV WEB_DIST_DIR=/app/dist
EXPOSE 3000
CMD ["tertaut-server"]
