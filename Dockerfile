# Stage 1: Build
FROM rust:1.75-alpine AS builder
RUN apk add --no-cache musl-dev binutils

WORKDIR /usr/src/app
COPY . .

# Build release binary
RUN cargo build --release && \
    strip /usr/src/app/target/release/socks5-rust

# Stage 2: Runtime
FROM alpine:3.19

RUN apk add --no-cache ca-certificates

COPY --from=builder /usr/src/app/target/release/socks5-rust /usr/local/bin/socks5-rust

ENV RUST_LOG=info

CMD ["socks5-rust"]