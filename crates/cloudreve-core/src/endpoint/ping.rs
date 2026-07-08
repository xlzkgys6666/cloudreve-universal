//! Ping 测速工具

use std::time::Duration;
use tokio::time::Instant;
use tokio::net::TcpStream;
use tokio::io::AsyncWriteExt;
use tracing::debug;

/// TCP 层快速 ping（不依赖 HTTP 协议）
/// 尝试连接到服务器的 443 端口（HTTPS）或 80 端口（HTTP）
pub async fn tcp_ping(url: &str) -> Option<i64> {
    let host = extract_host(url)?;
    let is_https = url.starts_with("https://");
    let port = if is_https { 443 } else { 80 };
    
    let start = Instant::now();
    let addr = format!("{}:{}", host, port);
    
    match tokio::time::timeout(Duration::from_secs(3), TcpStream::connect(&addr)).await {
        Ok(Ok(_)) => {
            let elapsed = start.elapsed().as_millis() as i64;
            debug!("TCP ping {}: {}ms", addr, elapsed);
            Some(elapsed)
        }
        _ => None,
    }
}

/// 从 URL 提取主机名
fn extract_host(url: &str) -> Option<String> {
    let url = url.trim_start_matches("https://").trim_start_matches("http://");
    url.split('/').next().map(|s| s.split(':').next().unwrap_or(s).to_string())
}

/// HTTP HEAD 快速探测（最小开销）
pub async fn head_ping(client: &reqwest::Client, url: &str) -> Option<i64> {
    let start = Instant::now();
    let resp = client.head(url)
        .timeout(Duration::from_secs(5))
        .send()
        .await;
    
    match resp {
        Ok(_) => {
            let elapsed = start.elapsed().as_millis() as i64;
            Some(elapsed)
        }
        Err(_) => None,
    }
}
