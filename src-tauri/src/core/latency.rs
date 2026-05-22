use crate::models::ProxyProtocol;
use anyhow::Result;
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::time::timeout;

pub async fn test_latency(protocol: &ProxyProtocol, timeout_ms: u64) -> Result<u32> {
    let (server, port) = match protocol {
        ProxyProtocol::Vless { server, port, .. } => (server, *port),
        ProxyProtocol::Vmess { server, port, .. } => (server, *port),
        ProxyProtocol::Trojan { server, port, .. } => (server, *port),
        ProxyProtocol::Shadowsocks { server, port, .. } => (server, *port),
        ProxyProtocol::Hysteria2 { server, port, .. } => (server, *port),
        ProxyProtocol::Tuic { server, port, .. } => (server, *port),
        ProxyProtocol::Wireguard { server, port, .. } => (server, *port),
    };
    
    let addr = format!("{}:{}", server, port);
    let socket_addr: SocketAddr = addr
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| anyhow::anyhow!("Failed to resolve address"))?;
    
    let start = Instant::now();
    
    match timeout(
        Duration::from_millis(timeout_ms),
        TcpStream::connect(socket_addr),
    )
    .await
    {
        Ok(Ok(_)) => {
            let elapsed = start.elapsed();
            Ok(elapsed.as_millis() as u32)
        }
        Ok(Err(e)) => Err(anyhow::anyhow!("Connection failed: {}", e)),
        Err(_) => Err(anyhow::anyhow!("Timeout")),
    }
}
