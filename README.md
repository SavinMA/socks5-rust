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

### Run from Docker Hub

Image: [`ctok81/socks5-rust`](https://hub.docker.com/r/ctok81/socks5-rust)

```bash
docker compose up -d
```

Uses the pre-built image from Docker Hub. The host port is set via `PORT` in `.env` (default 1080).

### Build and run locally

To build the image yourself:

```bash
docker compose -f docker-compose.build.yml up -d --build
```

## License

See [LICENSE](LICENSE).
