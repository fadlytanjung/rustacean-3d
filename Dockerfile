# syntax=docker/dockerfile:1
# Image for the `app` Cloud Run service (docs/16 §2): the `server` binary plus the browser bundle.
# Build: docker build -t app .

# Keep in step with `channel` in rust-toolchain.toml.
ARG RUST_VERSION=1.100.1

# --- Tools: the toolchain from rust-toolchain.toml, cargo-chef and cargo-leptos -----------------
# Debian 13 (trixie): the prebuilt wasm-bindgen that cargo-leptos downloads needs glibc 2.38 or newer;
# Debian 12 has 2.36. The runtime image below uses the same Debian release.
FROM rust:${RUST_VERSION}-trixie AS chef
WORKDIR /app
COPY rust-toolchain.toml .
RUN rustup toolchain install \
 && cargo install --locked cargo-chef@0.1.78 cargo-leptos@0.3.13

# --- Recipe: the dependency list, so source edits do not rebuild dependencies ------------------
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# --- Build -------------------------------------------------------------------------------------
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Dependencies only, cached until Cargo.toml or Cargo.lock change. The flags match what
# `cargo leptos build --release` runs: the server natively, `app` to WebAssembly in target/front.
RUN cargo chef cook --release -p server --recipe-path recipe.json
RUN cargo chef cook --release -p app --target wasm32-unknown-unknown --target-dir target/front \
    --no-default-features --features hydrate --recipe-path recipe.json
COPY . .
# Scene modules first: cargo-leptos copies public/ (with public/scenes/) into the site. The size
# check fails the image build if a module is not under 8 MB (AC-001-6).
RUN cargo xtask build-scenes && cargo xtask size-check
# Always build server and bundle together with cargo-leptos (docs/16 §2).
RUN cargo leptos build --release

# --- Runtime: no shell, no package manager, not root -------------------------------------------
FROM gcr.io/distroless/cc-debian13:nonroot
WORKDIR /app
COPY --from=builder /app/target/release/server /app/server
COPY --from=builder /app/target/site /app/site
# Configuration (docs/16 §4). Cloud Run sends traffic to port 8080.
ENV LEPTOS_SITE_ADDR=0.0.0.0:8080 \
    LEPTOS_SITE_ROOT=/app/site \
    LEPTOS_ENV=PROD \
    RUST_LOG=info
EXPOSE 8080
ENTRYPOINT ["/app/server"]
