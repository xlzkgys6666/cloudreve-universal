//! 多服务器端点管理器
//!
//! 负责管理用户输入的多个服务器地址，自动 ping 测速，选择最优节点。

use crate::error::{CoreError, Result};
use crate::model::*;
use crate::db;
use crate::api::client::ApiClient;
use rusqlite::params;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::task::JoinSet;
use tracing::{info, debug, warn};
use std::time::Duration;

pub struct EndpointManager {
    servers: Arc<RwLock<Vec<ServerEndpoint>>>,
    active_id: Arc<RwLock<String>>,
    api_client: Arc<ApiClient>,
    auto_switch: Arc<RwLock<bool>>,
}

impl EndpointManager {
    pub fn new(api_client: Arc<ApiClient>) -> Self {
        Self {
            servers: Arc::new(RwLock::new(vec![])),
            active_id: Arc::new(RwLock::new(String::new())),
            api_client,
            auto_switch: Arc::new(RwLock::new(true)),
        }
    }

    /// 从数据库加载服务器列表
    pub async fn load_from_db(&self) -> Result<()> {
        if let Some(db) = db::get_db() {
            let conn = db.lock();
            let mut stmt = conn.prepare(
                "SELECT id, name, url, is_default, ping_ms, status, version, last_checked FROM servers ORDER BY ping_ms ASC"
            )?;
            
            let rows = stmt.query_map([], |row| {
                Ok(ServerEndpoint {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    url: row.get(2)?,
                    is_default: row.get::<_, i32>(3)? == 1,
                    ping_ms: row.get(4)?,
                    status: match row.get::<_, String>(5)?.as_str() {
                        "online" => ServerStatus::Online,
                        "offline" => ServerStatus::Offline,
                        "slow" => ServerStatus::Slow,
                        _ => ServerStatus::Unknown,
                    },
                    version: row.get(6)?,
                    last_checked: row.get::<_, String>(7).ok().and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&chrono::Utc))
                    }),
                })
            })?;
            
            let mut servers = vec![];
            let mut active = String::new();
            for row in rows {
                let s = row?;
                if s.is_default && active.is_empty() {
                    active = s.id.clone();
                }
                servers.push(s);
            }
            
            *self.servers.write().await = servers;
            if !active.is_empty() {
                *self.active_id.write().await = active;
            }
        }
        Ok(())
    }

    /// 保存服务器到数据库
    async fn save_to_db(&self, server: &ServerEndpoint) -> Result<()> {
        if let Some(db) = db::get_db() {
            db.lock().execute(
                "INSERT OR REPLACE INTO servers (id, name, url, is_default, ping_ms, status, version, last_checked) 
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    &server.id,
                    &server.name,
                    &server.url,
                    if server.is_default { 1 } else { 0 },
                    server.ping_ms,
                    match server.status {
                        ServerStatus::Online => "online",
                        ServerStatus::Offline => "offline",
                        ServerStatus::Slow => "slow",
                        ServerStatus::Unknown => "unknown",
                    },
                    server.version.as_ref().unwrap_or(&"".to_string()),
                    server.last_checked.map(|t| t.to_rfc3339()).unwrap_or_default(),
                ],
            )?;
        }
        Ok(())
    }

    /// 添加服务器
    pub async fn add_server(&self, name: String, url: String) -> Result<ServerEndpoint> {
        let id = crate::crypto::gen_uuid();
        let server = ServerEndpoint {
            id: id.clone(),
            name,
            url: url.trim_end_matches('/').to_string(),
            is_default: false,
            ping_ms: None,
            status: ServerStatus::Unknown,
            version: None,
            last_checked: None,
        };
        
        self.servers.write().await.push(server.clone());
        self.save_to_db(&server).await?;
        
        // 如果是第一个服务器，设为默认
        if self.servers.read().await.len() == 1 {
            self.set_active_server(&id).await?;
        }
        
        Ok(server)
    }

    /// 删除服务器
    pub async fn remove_server(&self, id: &str) -> Result<()> {
        if let Some(db) = db::get_db() {
            db.lock().execute("DELETE FROM servers WHERE id = ?", params![id])?;
        }
        
        let mut servers = self.servers.write().await;
        servers.retain(|s| s.id != id);
        
        // 如果删除的是活跃服务器，重新选择
        let active = self.active_id.read().await.clone();
        if active == id {
            if let Some(first) = servers.first() {
                drop(servers);
                let _ = self.set_active_server(&first.id.clone()).await;
            }
        }
        
        Ok(())
    }

    /// 设置活跃服务器
    pub async fn set_active_server(&self, id: &str) -> Result<()> {
        let servers = self.servers.read().await;
        if !servers.iter().any(|s| s.id == id) {
            return Err(CoreError::InvalidArgument("Server not found".to_string()));
        }
        
        // 更新数据库
        if let Some(db) = db::get_db() {
            let mut conn = db.lock();
            conn.execute("UPDATE servers SET is_default = 0", [])?;
            conn.execute("UPDATE servers SET is_default = 1 WHERE id = ?", params![id])?;
        }
        
        *self.active_id.write().await = id.to_string();
        self.api_client.set_active_server(id);
        
        Ok(())
    }

    /// 获取活跃服务器
    pub async fn get_active_server(&self) -> Option<ServerEndpoint> {
        let id = self.active_id.read().await.clone();
        let servers = self.servers.read().await;
        servers.iter().find(|s| s.id == id).cloned()
    }

    /// 获取所有服务器
    pub async fn list_servers(&self) -> Vec<ServerEndpoint> {
        self.servers.read().await.clone()
    }

    /// 并行 ping 所有服务器，更新延迟和状态
    pub async fn ping_all(&self) -> Vec<ServerEndpoint> {
        let servers = self.servers.read().await.clone();
        let mut results = Vec::with_capacity(servers.len());
        let mut set = JoinSet::new();
        
        for server in servers {
            let api = self.api_client.clone();
            let id = server.id.clone();
            let url = server.url.clone();
            set.spawn(async move {
                let start = std::time::Instant::now();
                match api.ping_server(&url).await {
                    Ok(ping) => {
                        info!("Server {} ping: {}ms", url, ping);
                        (id, ping, ServerStatus::Online)
                    }
                    Err(e) => {
                        warn!("Server {} ping failed: {}", url, e);
                        (id, start.elapsed().as_millis() as i64, ServerStatus::Offline)
                    }
                }
            });
        }
        
        while let Some(Ok((id, ping, status))) = set.join_next().await {
            results.push((id, ping, status));
        }
        
        // 更新服务器状态
        let mut servers = self.servers.write().await;
        for (id, ping, status) in results {
            if let Some(server) = servers.iter_mut().find(|s| s.id == id) {
                server.ping_ms = Some(ping);
                server.status = status;
                server.last_checked = Some(chrono::Utc::now());
            }
        }
        
        // 按延迟排序
        servers.sort_by(|a, b| {
            a.ping_ms.unwrap_or(i64::MAX).cmp(&b.ping_ms.unwrap_or(i64::MAX))
        });
        
        servers.clone()
    }

    /// 自动选择最优服务器（延迟最低的在线服务器）
    pub async fn auto_select_best(&self) -> Result<Option<ServerEndpoint>> {
        let servers = self.ping_all().await;
        
        let best = servers.iter()
            .find(|s| s.status == ServerStatus::Online)
            .cloned();
        
        if let Some(ref server) = best {
            if *self.auto_switch.read().await {
                self.set_active_server(&server.id).await?;
            }
        }
        
        Ok(best)
    }

    /// 获取活跃服务器 ID
    pub async fn active_id(&self) -> String {
        self.active_id.read().await.clone()
    }

    /// 设置是否自动切换
    pub async fn set_auto_switch(&self, enabled: bool) {
        *self.auto_switch.write().await = enabled;
    }

    /// 周期重测（后台任务）
    pub async fn start_periodic_ping(&self, interval_sec: u64) {
        let servers = self.servers.clone();
        let active_id = self.active_id.clone();
        let auto_switch = self.auto_switch.clone();
        let api = self.api_client.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(interval_sec));
            loop {
                interval.tick().await;
                
                let srv_list = servers.read().await.clone();
                let mut set = JoinSet::new();
                
                for server in srv_list {
                    let api = api.clone();
                    let url = server.url.clone();
                    let id = server.id.clone();
                    set.spawn(async move {
                        match api.ping_server(&url).await {
                            Ok(ping) => (id, Some(ping), ServerStatus::Online),
                            Err(_) => (id, None, ServerStatus::Offline),
                        }
                    });
                }
                
                let mut new_servers = servers.write().await;
                while let Some(Ok((id, ping, status))) = set.join_next().await {
                    if let Some(s) = new_servers.iter_mut().find(|s| s.id == id) {
                        s.ping_ms = ping.or(s.ping_ms);
                        s.status = status;
                    }
                }
                
                // 如果开启了自动切换，检查当前活跃服务器是否离线
                if *auto_switch.read().await {
                    let current_id = active_id.read().await.clone();
                    if let Some(s) = new_servers.iter().find(|s| s.id == current_id) {
                        if s.status == ServerStatus::Offline {
                            // 切换到第一个在线服务器
                            if let Some(best) = new_servers.iter().find(|s| s.status == ServerStatus::Online) {
                                let new_id = best.id.clone();
                                drop(new_servers);
                                *active_id.write().await = new_id;
                                api.set_active_server(&new_id);
                                info!("Auto-switched to server: {}", best.url);
                            }
                        }
                    }
                }
            }
        });
    }
}
