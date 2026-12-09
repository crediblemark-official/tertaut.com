# Stage 1: Build Unified Astro + Vue Frontend & Docs (web/ -> dist/, docs/ -> dist/docs/)
FROM oven/bun:1-debian AS frontend-builder
WORKDIR /app
COPY package.json bun.lock ./
COPY web ./web
COPY docs ./docs
RUN bun install --frozen-lockfile
RUN bun run build:web

# Stage 2: Build Rust single-binary backend (tertaut-server)
FROM rust:1.86-bookworm AS rust-builder
RUN apt-get update && apt-get install -y --no-install-recommends libicu-dev pkg-config perl make && rm -rf /var/lib/apt/lists/*
ENV RUSTC_WRAPPER="" \
    RUST_ICU_MAJOR_VERSION_NUMBER=72 \
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=cc \
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=""
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release --locked --bin tertaut-server

# Stage 3: Minimal runtime image (Enterprise Self-Hosted / Production)
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libicu72 curl && rm -rf /var/lib/apt/lists/* \
    && groupadd --system appuser && useradd --system --gid appuser --home /app appuser
WORKDIR /app
COPY --from=rust-builder /app/target/release/tertaut-server /usr/local/bin/tertaut-server
COPY --from=frontend-builder /app/dist ./dist
RUN chown -R appuser:appuser /app
USER appuser
ENV PORT=3000
ENV WEB_DIST_DIR=/app/dist
EXPOSE 3000
CMD ["tertaut-server"]
