//! Cloudreve API HTTP 客户端
//!
//! 封装所有 REST API 调用，支持多服务器切换、自动重试、连接池复用。

use crate::error::{CoreError, Result};
use crate::model::*;
use reqwest::{Client, Response};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use parking_lot::RwLock;
use tokio::sync::Semaphore;
use tracing::{debug, info, warn, error};

const MAX_RETRIES: u32 = 3;
const RETRY_DELAY_MS: u64 = 500;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// 共享 API 客户端
pub struct ApiClient {
    client: Client,
    servers: RwLock<Vec<ServerEndpoint>>,
    active_server: RwLock<String>, // server_id
    credentials: RwLock<HashMap<String, LoginCredential>>,
    concurrent_limit: Semaphore,
}

impl ApiClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .pool_max_idle_per_host(10)
            .pool_idle_timeout(Duration::from_secs(60))
            .gzip(true)
            .build()
            .expect("build client");
        
        Self {
            client,
            servers: RwLock::new(vec![]),
            active_server: RwLock::new(String::new()),
            credentials: RwLock::new(HashMap::new()),
            concurrent_limit: Semaphore::new(50),
        }
    }

    /// 获取当前活跃服务器 URL
    pub fn active_url(&self) -> Result<String> {
        let active_id = self.active_server.read().clone();
        if active_id.is_empty() {
            return Err(CoreError::Auth("No active server selected".to_string()));
        }
        let servers = self.servers.read();
        servers.iter()
            .find(|s| s.id == active_id)
            .map(|s| s.url.trim_end_matches('/').to_string())
            .ok_or_else(|| CoreError::ServerUnreachable(active_id.clone()))
    }

    /// 设置活跃服务器
    pub fn set_active_server(&self, server_id: &str) {
        *self.active_server.write() = server_id.to_string();
    }

    /// 添加服务器
    pub fn add_server(&self, server: ServerEndpoint) {
        self.servers.write().push(server);
    }

    /// 设置服务器列表
    pub fn set_servers(&self, servers: Vec<ServerEndpoint>) {
        *self.servers.write() = servers;
    }

    /// 获取服务器列表
    pub fn get_servers(&self) -> Vec<ServerEndpoint> {
        self.servers.read().clone()
    }

    /// 保存凭据
    pub fn set_credential(&self, cred: LoginCredential) {
        self.credentials.write().insert(cred.server_id.clone(), cred);
    }

    /// 获取当前 Token
    pub fn get_token(&self) -> Result<String> {
        let active_id = self.active_server.read().clone();
        let creds = self.credentials.read();
        creds.get(&active_id)
            .and_then(|c| c.token.clone())
            .ok_or_else(|| CoreError::Auth("Not logged in".to_string()))
    }

    /// 构建完整 URL
    fn build_url(&self, path: &str) -> Result<String> {
        let base = self.active_url()?;
        Ok(format!("{}/api/v3{}", base, path))
    }

    /// 带重试的 HTTP GET
    async fn get_with_retry(&self, url: &str, token: Option<&str>) -> Result<Response> {
        let _permit = self.concurrent_limit.acquire().await.expect("semaphore");
        
        for attempt in 0..MAX_RETRIES {
            let mut req = self.client.get(url);
            if let Some(t) = token {
                req = req.header("Cookie", format!("cloudreve-session={}", t));
            }
            
            match req.send().await {
                Ok(resp) if resp.status().is_success() => return Ok(resp),
                Ok(resp) if resp.status().as_u16() == 401 => {
                    return Err(CoreError::Auth("Token expired or invalid".to_string()));
                }
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let body = resp.text().await.unwrap_or_default();
                    warn!("HTTP error on attempt {}: {} - {}", attempt + 1, status, body);
                    if attempt < MAX_RETRIES - 1 {
                        tokio::time::sleep(Duration::from_millis(RETRY_DELAY_MS * (attempt + 1) as u64)).await;
                    } else {
                        return Err(CoreError::Http { status, body });
                    }
                }
                Err(e) => {
                    error!("Network error on attempt {}: {}", attempt + 1, e);
                    if attempt < MAX_RETRIES - 1 && is_retryable_error(&e) {
                        tokio::time::sleep(Duration::from_millis(RETRY_DELAY_MS * (attempt + 1) as u64)).await;
                    } else {
                        return Err(CoreError::Network(e));
                    }
                }
            }
        }
        
        Err(CoreError::Unknown("Max retries exceeded".to_string()))
    }

    /// 带重试的 HTTP POST
    async fn post_with_retry<T: serde::Serialize>(&self, url: &str, body: &T, token: Option<&str>) -> Result<Response> {
        let _permit = self.concurrent_limit.acquire().await.expect("semaphore");
        
        for attempt in 0..MAX_RETRIES {
            let mut req = self.client.post(url).json(body);
            if let Some(t) = token {
                req = req.header("Cookie", format!("cloudreve-session={}", t));
            }
            
            match req.send().await {
                Ok(resp) if resp.status().is_success() => return Ok(resp),
                Ok(resp) if resp.status().as_u16() == 401 => {
                    return Err(CoreError::Auth("Token expired or invalid".to_string()));
                }
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let body = resp.text().await.unwrap_or_default();
                    if attempt < MAX_RETRIES - 1 {
                        tokio::time::sleep(Duration::from_millis(RETRY_DELAY_MS * (attempt + 1) as u64)).await;
                    } else {
                        return Err(CoreError::Http { status, body });
                    }
                }
                Err(e) => {
                    if attempt < MAX_RETRIES - 1 && is_retryable_error(&e) {
                        tokio::time::sleep(Duration::from_millis(RETRY_DELAY_MS * (attempt + 1) as u64)).await;
                    } else {
                        return Err(CoreError::Network(e));
                    }
                }
            }
        }
        
        Err(CoreError::Unknown("Max retries exceeded".to_string()))
    }

    // ==================== API 方法 ====================

    /// 检查服务器状态（无需登录）
    pub async fn ping_server(&self, url: &str) -> Result<i64> {
        let start = std::time::Instant::now();
        let resp = self.client
            .get(format!("{}/api/v3/site/ping", url.trim_end_matches('/')))
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .map_err(|e| CoreError::ServerUnreachable(e.to_string()))?;
        
        if resp.status().is_success() {
            Ok(start.elapsed().as_millis() as i64)
        } else {
            Err(CoreError::ServerUnreachable(format!("Status: {}", resp.status())))
        }
    }

    /// 获取服务器信息
    pub async fn get_server_info(&self, url: &str) -> Result<HashMap<String, serde_json::Value>> {
        let resp = self.client
            .get(format!("{}/api/v3/site/ping", url.trim_end_matches('/')))
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .map_err(|e| CoreError::ServerUnreachable(e.to_string()))?;
        
        let data: serde_json::Value = resp.json().await.map_err(CoreError::Network)?;
        match data {
            serde_json::Value::Object(map) => Ok(map.into_iter().collect()),
            _ => Err(CoreError::Api { code: 0, message: "Invalid response format".to_string() }),
        }
    }

    /// 登录
    pub async fn login(&self, server_id: &str, username: &str, password: &str) -> Result<LoginResponse> {
        let server_url = {
            let servers = self.servers.read();
            servers.iter()
                .find(|s| s.id == server_id)
                .map(|s| s.url.trim_end_matches('/').to_string())
                .ok_or_else(|| CoreError::ServerUnreachable(server_id.to_string()))?
        };
        
        let url = format!("{}/api/v3/user/session", server_url);
        let req = LoginRequest {
            username: username.to_string(),
            password: password.to_string(),
            captcha: None,
        };
        
        let resp = self.client.post(&url).json(&req).send().await.map_err(CoreError::Network)?;
        let status = resp.status().as_u16();
        let body_text = resp.text().await.map_err(CoreError::Network)?;
        
        if status != 200 {
            return Err(CoreError::Http { status, body: body_text });
        }
        
        let body: serde_json::Value = serde_json::from_str(&body_text).map_err(CoreError::Serialization)?;
        
        let data = body.get("data")
            .ok_or_else(|| CoreError::Api { code: 0, message: "Missing data field".to_string() })?;
        
        let user: UserInfo = serde_json::from_value(
            data.get("user").cloned().unwrap_or(serde_json::Value::Null)
        ).map_err(|e| CoreError::Serialization(e))?;
        
        let token = data.get("token")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| CoreError::Api { code: 0, message: "Missing token".to_string() })?;
        
        let expires = data.get("expire")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        
        // 保存凭据
        let cred = LoginCredential {
            server_id: server_id.to_string(),
            username: username.to_string(),
            password_encrypted: password.to_string(), // TODO: encrypt
            token: Some(token.clone()),
            token_expires: Some(chrono::Utc::now() + chrono::Duration::seconds(expires)),
            is_default: false,
        };
        self.set_credential(cred);
        
        Ok(LoginResponse {
            user,
            token,
            expires,
        })
    }

    /// 列出目录
    pub async fn list_directory(&self, path: &str) -> Result<DirectoryListing> {
        let url = self.build_url(&format!("/directory{}", path))?;
        let token = self.get_token()?;
        
        let resp = self.get_with_retry(&url, Some(&token)).await?;
        let body: serde_json::Value = resp.json().await.map_err(CoreError::Network)?;
        
        let data = body.get("data")
            .ok_or_else(|| CoreError::Api { code: 0, message: "Missing data".to_string() })?;
        
        let objects: Vec<FileObject> = serde_json::from_value(
            data.get("objects").cloned().unwrap_or(serde_json::Value::Array(vec![]))
        ).map_err(|e| CoreError::Serialization(e))?;
        
        let path_str = data.get("path")
            .and_then(|v| v.as_str())
            .unwrap_or(path)
            .to_string();
        
        Ok(DirectoryListing {
            objects,
            path: path_str,
            policy: None,
        })
    }

    /// 创建文件夹
    pub async fn create_folder(&self, parent: &str, name: &str) -> Result<FileObject> {
        let url = self.build_url("/directory")?;
        let token = self.get_token()?;
        
        let body = serde_json::json!({
            "path": parent,
            "name": name
        });
        
        let resp = self.post_with_retry(&url, &body, Some(&token)).await?;
        let result: serde_json::Value = resp.json().await.map_err(CoreError::Network)?;
        
        let data = result.get("data")
            .ok_or_else(|| CoreError::Api { code: 0, message: "Missing data".to_string() })?;
        
        serde_json::from_value(data.clone()).map_err(|e| CoreError::Serialization(e))
    }

    /// 获取文件下载 URL
    pub async fn get_download_url(&self, file_id: &str) -> Result<DownloadUrl> {
        let url = self.build_url(&format!("/file/download/{}", file_id))?;
        let token = self.get_token()?;
        
        let resp = self.get_with_retry(&url, Some(&token)).await?;
        let body: serde_json::Value = resp.json().await.map_err(CoreError::Network)?;
        
        let data = body.get("data")
            .ok_or_else(|| CoreError::Api { code: 0, message: "Missing data".to_string() })?;
        
        let url_str = data.get("url")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| CoreError::Api { code: 0, message: "Missing download URL".to_string() })?;
        
        Ok(DownloadUrl {
            url: url_str,
            headers: HashMap::new(),
            expires: None,
        })
    }

    /// 获取上传会话（分片上传）
    pub async fn create_upload_session(&self, path: &str, file_name: &str, size: i64) -> Result<UploadSession> {
        let url = self.build_url("/file/upload")?;
        let token = self.get_token()?;
        
        let body = serde_json::json!({
            "path": path,
            "name": file_name,
            "size": size,
            "policy_id": null,
            "lastModified": chrono::Utc::now().timestamp_millis()
        });
        
        let resp = self.post_with_retry(&url, &body, Some(&token)).await?;
        let result: serde_json::Value = resp.json().await.map_err(CoreError::Network)?;
        
        let data = result.get("data")
            .ok_or_else(|| CoreError::Api { code: 0, message: "Missing data".to_string() })?;
        
        serde_json::from_value(data.clone()).map_err(|e| CoreError::Serialization(e))
    }

    /// 搜索文件
    pub async fn search_files(&self, keyword: &str, path: Option<&str>) -> Result<Vec<FileObject>> {
        let url = self.build_url(&format!("/file/search?keywords={}&path={}", 
            urlencoding::encode(keyword),
            path.map(|p| urlencoding::encode(p)).unwrap_or_default()
        ))?;
        let token = self.get_token()?;
        
        let resp = self.get_with_retry(&url, Some(&token)).await?;
        let body: serde_json::Value = resp.json().await.map_err(CoreError::Network)?;
        
        let data = body.get("data")
            .and_then(|d| d.get("objects"))
            .cloned()
            .unwrap_or(serde_json::Value::Array(vec![]));
        
        serde_json::from_value(data).map_err(|e| CoreError::Serialization(e))
    }

    /// 删除文件/文件夹
    pub async fn delete_objects(&self, ids: &[String]) -> Result<()> {
        let url = self.build_url("/object")?;
        let token = self.get_token()?;
        
        let body = serde_json::json!({
            "items": ids.iter().map(|id| serde_json::json!({"id": id, "type": "file"})).collect::<Vec<_>>()
        });
        
        let resp = self.post_with_retry(&url, &body, Some(&token)).await?;
        if resp.status().is_success() {
            Ok(())
        } else {
            Err(CoreError::Http { status: resp.status().as_u16(), body: resp.text().await.unwrap_or_default() })
        }
    }

    /// 移动/重命名文件
    pub async fn move_objects(&self, ids: &[String], new_path: &str) -> Result<()> {
        let url = self.build_url("/object/move")?;
        let token = self.get_token()?;
        
        let body = serde_json::json!({
            "src_dir": "/",
            "dst_dir": new_path,
            "items": ids.iter().map(|id| serde_json::json!({"id": id, "type": "file"})).collect::<Vec<_>>()
        });
        
        let resp = self.post_with_retry(&url, &body, Some(&token)).await?;
        if resp.status().is_success() {
            Ok(())
        } else {
            Err(CoreError::Http { status: resp.status().as_u16(), body: resp.text().await.unwrap_or_default() })
        }
    }
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new()
    }
}

fn is_retryable_error(e: &reqwest::Error) -> bool {
    e.is_timeout() || e.is_connect() || e.is_request() || e.status().map(|s| s.as_u16() >= 500).unwrap_or(false)
}
