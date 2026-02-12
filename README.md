# socks5-rust

SOCKS5 proxy in Rust with username/password authentication. Supports IPv4 and domain names (CONNECT).

## Requirements

- Rust 1.75+
- For Docker: Docker and docker-compose

## Environment variables

| Variable     | Description                              | Default           |
|-------------|-------------------------------------------|-------------------|
| `PORT`      | Port the proxy listens on                 | `1080`            |
| `SERVER`    | Server address for Telegram proxy link (IP or hostname) | `YOUR_SERVER_IP` |
| `PROXY_USER`| Username for connections                  | —                 |
| `PROXY_PASS`| Password for connections                  | —                 |
| `RUST_LOG`  | Log level                                 | `info`            |

Copy `.env.example` to `.env` and set your values:

```bash
cp .env.example .env
```

## Run locally

```bash
cargo run --release
```

The proxy will listen on `0.0.0.0:1080` (or the port from `PORT`).

## Docker

Build and run:

```bash
docker compose up -d --build
```

The host port is set via `PORT` in `.env` (default 1080).

## License

See [LICENSE](LICENSE).
