FROM rust:1-slim-bookworm AS builder
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY templates ./templates

# Migrations and templates are embedded into the binary at compile time
# (sqlx::migrate! and askama both read these directories via proc macros),
# so the runtime image only needs the resulting binary.
RUN cargo build --release --bin book

FROM debian:bookworm-slim
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/book /app/book

ENV PORT=3000
EXPOSE 3000
VOLUME ["/data"]

CMD ["/app/book"]
