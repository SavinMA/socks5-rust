use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::env;
use std::net::SocketAddr;
use anyhow::{Result, bail, Context};
use log::{info, error, debug};

const SOCKS_VERSION: u8 = 0x05;
const AUTH_USER_PASS: u8 = 0x02;
const CMD_CONNECT: u8 = 0x01;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();
    
    // Load variables (locally or via Docker env)
    let port = env::var("PORT").unwrap_or_else(|_| "1080".to_string());
    let server = env::var("SERVER").unwrap_or_else(|_| "YOUR_SERVER_IP".to_string());
    let proxy_user = env::var("PROXY_USER").unwrap_or_default();
    let proxy_pass = env::var("PROXY_PASS").unwrap_or_default();
    let addr = format!("0.0.0.0:{}", port);

    let listener = TcpListener::bind(&addr).await?;
    info!("SOCKS5 Proxy listening on {}", addr);

    let telegram_url = format!(
        "https://t.me/socks?server={}&port={}&user={}&pass={}",
        urlencoding::encode(&server),
        port,
        urlencoding::encode(&proxy_user),
        urlencoding::encode(&proxy_pass),
    );
    info!("Telegram proxy link: {}", telegram_url);

    loop {
        let (socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_client(socket).await {
                debug!("Client error: {}", e);
            }
        });
    }
}

async fn handle_client(mut client: TcpStream) -> Result<()> {
    // 1. Handshake
    let buf = &mut [0u8; 2];
    client.read_exact(buf).await.context("Failed to read version")?;
    
    if buf[0] != SOCKS_VERSION {
        bail!("Unsupported SOCKS version: {}", buf[0]);
    }
    
    let n_methods = buf[1] as usize;
    let mut methods = vec![0u8; n_methods];
    client.read_exact(&mut methods).await?;

    // We enforce Username/Password auth (0x02)
    if !methods.contains(&AUTH_USER_PASS) {
        client.write_all(&[SOCKS_VERSION, 0xFF]).await?; // No acceptable methods
        bail!("Client does not support User/Pass auth");
    }

    // Tell client to use User/Pass auth
    client.write_all(&[SOCKS_VERSION, AUTH_USER_PASS]).await?;

    // 2. Authentication
    let header = &mut [0u8; 1];
    client.read_exact(header).await?; // Auth version
    
    // Read Username
    let ulen_buf = &mut [0u8; 1];
    client.read_exact(ulen_buf).await?;
    let ulen = ulen_buf[0] as usize;
    let mut username_bytes = vec![0u8; ulen];
    client.read_exact(&mut username_bytes).await?;
    
    // Read Password
    let plen_buf = &mut [0u8; 1];
    client.read_exact(plen_buf).await?;
    let plen = plen_buf[0] as usize;
    let mut password_bytes = vec![0u8; plen];
    client.read_exact(&mut password_bytes).await?;

    let env_user = env::var("PROXY_USER").unwrap_or_default();
    let env_pass = env::var("PROXY_PASS").unwrap_or_default();

    if username_bytes != env_user.as_bytes() || password_bytes != env_pass.as_bytes() {
        client.write_all(&[0x01, 0x01]).await?; // Auth failed
        bail!("Authentication failed");
    }

    client.write_all(&[0x01, 0x00]).await?; // Auth success

    // 3. Request
    let head = &mut [0u8; 4];
    client.read_exact(head).await?;

    if head[1] != CMD_CONNECT {
        bail!("Unsupported command");
    }

    let dest_addr = match head[3] {
        0x01 => { // IPv4
            let mut ip = [0u8; 4];
            client.read_exact(&mut ip).await?;
            let mut port = [0u8; 2];
            client.read_exact(&mut port).await?;
            let port = u16::from_be_bytes(port);
            format!("{}.{}.{}.{}:{}", ip[0], ip[1], ip[2], ip[3], port)
        },
        0x03 => { // Domain name
            let len = &mut [0u8; 1];
            client.read_exact(len).await?;
            let mut domain = vec![0u8; len[0] as usize];
            client.read_exact(&mut domain).await?;
            let mut port = [0u8; 2];
            client.read_exact(&mut port).await?;
            let port = u16::from_be_bytes(port);
            let host = String::from_utf8_lossy(&domain);
            format!("{}:{}", host, port)
        },
        _ => bail!("Unsupported address type"),
    };

    debug!("Connecting to target: {}", dest_addr);

    // 4. Connect to Target
    match TcpStream::connect(&dest_addr).await {
        Ok(mut target) => {
            // Send success reply to client
            // (We just send 0.0.0.0:0 as bound address for simplicity)
            client.write_all(&[SOCKS_VERSION, 0x00, 0x00, 0x01, 0,0,0,0, 0,0]).await?;
            
            // 5. Proxy Data
            let (mut cr, mut cw) = client.split();
            let (mut tr, mut tw) = target.split();

            let client_to_target = tokio::io::copy(&mut cr, &mut tw);
            let target_to_client = tokio::io::copy(&mut tr, &mut cw);

            tokio::select! {
                _ = client_to_target => {},
                _ = target_to_client => {},
            }
        },
        Err(e) => {
            // Send failure reply
            client.write_all(&[SOCKS_VERSION, 0x01, 0x00, 0x01, 0,0,0,0, 0,0]).await.ok();
            bail!("Failed to connect to target {}: {}", dest_addr, e);
        }
    }

    Ok(())
}