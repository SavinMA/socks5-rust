# Stage 1: Build
FROM rust:1.75 AS builder

WORKDIR /usr/src/app
COPY . .

# Build release binary
RUN cargo install --path .

# Stage 2: Runtime
FROM debian:bookworm-slim

# Install SSL certs (needed if proxying HTTPS traffic handshake properly)
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/local/cargo/bin/socks5-rust /usr/local/bin/socks5-rust

# Environment setup
ENV RUST_LOG=info

CMD ["socks5-rust"]