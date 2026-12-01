# syntax=docker/dockerfile:1
# ==============================================================================
# Stage 1: Compilación optimizada del compilador y VM Nokyma (nokymac)
# Cero bloat de dependencias (solo logos + serde) -> compilación reproducible
# ==============================================================================
FROM rust:1-slim-bookworm AS builder

WORKDIR /usr/src/nokymac
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked

# ==============================================================================
# Stage 2: Runtime mínimo sin privilegios (non-root) con drivers nativos PG/Mongo
# ==============================================================================
FROM debian:bookworm-slim AS runtime

RUN useradd --create-home --uid 10001 nokyma
WORKDIR /app

COPY --from=builder /usr/src/nokymac/target/release/nokymac /usr/local/bin/nokymac
COPY demo ./demo

RUN chown -R nokyma:nokyma /app
USER nokyma

EXPOSE 8080
ENTRYPOINT ["nokymac"]
CMD ["run", "demo/pet_shop/server.nk"]
