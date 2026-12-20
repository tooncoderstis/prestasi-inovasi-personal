# syntax=docker/dockerfile:1

# ---------- Stage 1: bangun situs statis dengan Zola ----------
FROM debian:bookworm-slim AS site

ARG ZOLA_VERSION=0.23.6

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tar \
    && rm -rf /var/lib/apt/lists/* \
    && curl -fsSL "https://github.com/getzola/zola/releases/download/v${ZOLA_VERSION}/zola-v${ZOLA_VERSION}-x86_64-unknown-linux-gnu.tar.gz" \
       | tar -xz -C /usr/local/bin zola \
    && zola --version

WORKDIR /src
COPY config.toml ./
COPY content ./content
COPY templates ./templates
COPY static ./static

RUN zola build --output-dir /site

# ---------- Stage 2: kompilasi server Rust ----------
FROM rust:1-bookworm AS builder

WORKDIR /build
COPY Cargo.toml Cargo.lock ./
# Cache dependency build lebih dulu.
RUN mkdir -p src \
    && printf 'fn main() {}\n' > src/main.rs \
    && printf '' > src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY src ./src
# Sentuh agar crate ini benar-benar dikompilasi ulang.
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

# ---------- Stage 3: runtime minimal, non-root ----------
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home --shell /usr/sbin/nologin app

WORKDIR /app
COPY --from=builder /build/target/release/prestasi-inovasi-personal /usr/local/bin/prestasi-inovasi-personal
COPY --from=site /site /app/static

ARG APP_VERSION=0.2.0
ENV PORT=8080 \
    STATIC_DIR=/app/static \
    APP_VERSION=${APP_VERSION} \
    TZ=Asia/Jakarta

USER app
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ["/usr/local/bin/prestasi-inovasi-personal", "--healthcheck"]

CMD ["/usr/local/bin/prestasi-inovasi-personal"]
