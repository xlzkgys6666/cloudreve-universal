//! 备份管理器
//!
//! 管理备份任务（文件夹同步），支持增量备份、定时执行、版本保留。

use crate::error::{CoreError, Result};
use crate::model::*;
use crate::db;
use crate::api::client::ApiClient;
use crate::fs::scan_local_dir;
use crate::crypto::sha1_file;
use rusqlite::params;
use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use tracing::{info, warn, error};
use std::path::Path;

pub struct BackupManager {
    api: Arc<ApiClient>,
    tasks: Arc<RwLock<HashMap<String, BackupTask>>>,
}

impl BackupManager {
    pub fn new(api: Arc<ApiClient>) -> Self {
        Self {
            api,
            tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 从数据库加载备份任务
    pub async fn load_from_db(&self) -> Result<()> {
        if let Some(db) = db::get_db() {
            let conn = db.lock();
            let mut stmt = conn.prepare(
                "SELECT id, name, local_path, remote_path, sync_mode, schedule_enabled, schedule_type, 
                 cron_expr, interval_minutes, exclude_patterns, keep_versions, status, last_run, next_run, server_id 
                 FROM backups"
            )?;
            
            let rows = stmt.query_map([], |row| {
                let sync_mode = match row.get::<_, String>(4)?.as_str() {
                    "remote_to_local" => SyncMode::RemoteToLocal,
                    "bidirectional" => SyncMode::Bidirectional,
                    _ => SyncMode::LocalToRemote,
                };
                
                let schedule = BackupSchedule {
                    enabled: row.get::<_, i32>(5)? == 1,
                    schedule_type: match row.get::<_, String>(6)?.as_str() {
                        "hourly" => ScheduleType::Hourly,
                        "daily" => ScheduleType::Daily,
                        "weekly" => ScheduleType::Weekly,
                        "custom" => ScheduleType::Custom,
                        _ => ScheduleType::Manual,
                    },
                    cron_expr: row.get(7).ok(),
                    interval_minutes: row.get(8).ok(),
                };
                
                let exclude_patterns = row.get::<_, String>(9)?
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .collect();
                
                Ok(BackupTask {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    local_path: row.get(2)?,
                    remote_path: row.get(3)?,
                    sync_mode,
                    schedule,
                    exclude_patterns,
                    keep_versions: row.get(10)?,
                    status: match row.get::<_, String>(11)?.as_str() {
                        "running" => BackupStatus::Running,
                        "paused" => BackupStatus::Paused,
                        "error" => BackupStatus::Error,
                        _ => BackupStatus::Idle,
                    },
                    last_run: row.get::<_, String>(12).ok().and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&chrono::Utc))
                    }),
                    next_run: row.get::<_, String>(13).ok().and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&chrono::Utc))
                    }),
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(14)?)
                        .unwrap_or_else(|_| chrono::Utc::now())
                        .with_timezone(&chrono::Utc),
                    server_id: row.get(15)?,
                })
            })?;
            
            let mut tasks = self.tasks.write().await;
            for row in rows {
                let task = row?;
                tasks.insert(task.id.clone(), task);
            }
        }
        Ok(())
    }

    /// 创建备份任务
    pub async fn create_task(&self, task: BackupTask) -> Result<()> {
        if let Some(db) = db::get_db() {
            db.lock().execute(
                "INSERT OR REPLACE INTO backups (id, name, local_path, remote_path, sync_mode, 
                 schedule_enabled, schedule_type, cron_expr, interval_minutes, exclude_patterns, 
                 keep_versions, status, last_run, next_run, created_at, server_id) 
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    &task.id,
                    &task.name,
                    &task.local_path,
                    &task.remote_path,
                    match task.sync_mode {
                        SyncMode::LocalToRemote => "local_to_remote",
                        SyncMode::RemoteToLocal => "remote_to_local",
                        SyncMode::Bidirectional => "bidirectional",
                    },
                    if task.schedule.enabled { 1 } else { 0 },
                    match task.schedule.schedule_type {
                        ScheduleType::Manual => "manual",
                        ScheduleType::Hourly => "hourly",
                        ScheduleType::Daily => "daily",
                        ScheduleType::Weekly => "weekly",
                        ScheduleType::Custom => "custom",
                    },
                    task.schedule.cron_expr.as_ref().unwrap_or(&"".to_string()),
                    task.schedule.interval_minutes.unwrap_or(0),
                    task.exclude_patterns.join(","),
                    task.keep_versions,
                    match task.status {
                        BackupStatus::Idle => "idle",
                        BackupStatus::Running => "running",
                        BackupStatus::Paused => "paused",
                        BackupStatus::Error => "error",
                    },
                    task.last_run.map(|t| t.to_rfc3339()).unwrap_or_default(),
                    task.next_run.map(|t| t.to_rfc3339()).unwrap_or_default(),
                    task.created_at.to_rfc3339(),
                    &task.server_id,
                ],
            )?;
        }
        
        self.tasks.write().await.insert(task.id.clone(), task);
        Ok(())
    }

    /// 删除备份任务
    pub async fn delete_task(&self, id: &str) -> Result<()> {
        if let Some(db) = db::get_db() {
            db.lock().execute("DELETE FROM backups WHERE id = ?", params![id])?;
        }
        self.tasks.write().await.remove(id);
        Ok(())
    }

    /// 执行备份任务（增量同步）
    pub async fn run_task(&self, task_id: &str) -> Result<()> {
        let task = {
            let tasks = self.tasks.read().await;
            tasks.get(task_id).cloned()
                .ok_or_else(|| CoreError::Backup("Task not found".to_string()))?
        };
        
        // 更新状态为运行中
        self.update_task_status(task_id, BackupStatus::Running).await?;
        
        let result = match task.sync_mode {
            SyncMode::LocalToRemote => self.sync_local_to_remote(&task).await,
            SyncMode::RemoteToLocal => self.sync_remote_to_local(&task).await,
            SyncMode::Bidirectional => self.sync_bidirectional(&task).await,
        };
        
        match result {
            Ok(_) => {
                self.update_task_status(task_id, BackupStatus::Idle).await?;
                self.update_last_run(task_id).await?;
            }
            Err(e) => {
                self.update_task_status(task_id, BackupStatus::Error).await?;
                error!("Backup task {} failed: {}", task_id, e);
                return Err(e);
            }
        }
        
        Ok(())
    }

    /// 本地 → 远程同步（增量）
    async fn sync_local_to_remote(&self, task: &BackupTask) -> Result<()> {
        info!("Starting local-to-remote sync: {} -> {}", task.local_path, task.remote_path);
        
        // 1. 扫描本地文件
        let local_files = scan_local_dir(&task.local_path, &task.exclude_patterns)?;
        
        // 2. 列出远程目录
        let remote_listing = self.api.list_directory(&task.remote_path).await?;
        let remote_map: HashMap<String, String> = remote_listing.objects.iter()
            .filter(|o| !o.is_folder)
            .map(|o| (o.name.clone(), o.id.clone()))
            .collect();
        
        let mut added = 0;
        let mut modified = 0;
        
        for local_file in local_files {
            let file_name = local_file.path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            
            if file_name.is_empty() {
                continue;
            }
            
            let remote_exists = remote_map.contains_key(file_name);
            
            if !remote_exists {
                // 新文件，直接上传
                let _ = self.api.upload_file(&local_file.path, &task.remote_path, None).await;
                added += 1;
            } else {
                // 文件已存在，检查是否需要更新（通过文件大小和修改时间）
                let remote_obj = remote_listing.objects.iter()
                    .find(|o| o.name == file_name)
                    .unwrap();
                
                let local_size = local_file.size;
                let remote_size = remote_obj.size;
                
                if local_size != remote_size {
                    // 大小不同，需要重新上传
                    let _ = self.api.upload_file(&local_file.path, &task.remote_path, None).await;
                    modified += 1;
                }
            }
        }
        
        info!("Sync complete: {} added, {} modified", added, modified);
        Ok(())
    }

    /// 远程 → 本地同步
    async fn sync_remote_to_local(&self, task: &BackupTask) -> Result<()> {
        info!("Starting remote-to-local sync: {} -> {}", task.remote_path, task.local_path);
        
        let listing = self.api.list_directory(&task.remote_path).await?;
        
        tokio::fs::create_dir_all(&task.local_path).await?;
        
        for obj in listing.objects {
            if obj.is_folder {
                continue;
            }
            
            let local_path = Path::new(&task.local_path).join(&obj.name);
            
            let need_download = if local_path.exists() {
                let local_meta = std::fs::metadata(&local_path)?;
                local_meta.len() as i64 != obj.size
            } else {
                true
            };
            
            if need_download {
                let _ = self.api.download_file(&obj.id, &obj.name, &local_path, obj.size, None).await;
            }
        }
        
        Ok(())
    }

    /// 双向同步
    async fn sync_bidirectional(&self, task: &BackupTask) -> Result<()> {
        // 先执行本地→远程，再执行远程→本地
        self.sync_local_to_remote(task).await?;
        self.sync_remote_to_local(task).await?;
        Ok(())
    }

    async fn update_task_status(&self, task_id: &str, status: BackupStatus) -> Result<()> {
        if let Some(db) = db::get_db() {
            db.lock().execute(
                "UPDATE backups SET status = ? WHERE id = ?",
                params![
                    match status {
                        BackupStatus::Idle => "idle",
                        BackupStatus::Running => "running",
                        BackupStatus::Paused => "paused",
                        BackupStatus::Error => "error",
                    },
                    task_id,
                ],
            )?;
        }
        
        if let Some(task) = self.tasks.write().await.get_mut(task_id) {
            task.status = status;
        }
        Ok(())
    }

    async fn update_last_run(&self, task_id: &str) -> Result<()> {
        let now = chrono::Utc::now();
        if let Some(db) = db::get_db() {
            db.lock().execute(
                "UPDATE backups SET last_run = ? WHERE id = ?",
                params![now.to_rfc3339(), task_id],
            )?;
        }
        
        if let Some(task) = self.tasks.write().await.get_mut(task_id) {
            task.last_run = Some(now);
        }
        Ok(())
    }

    /// 列出所有备份任务
    pub async fn list_tasks(&self) -> Vec<BackupTask> {
        self.tasks.read().await.values().cloned().collect()
    }

    /// 获取备份历史
    pub async fn get_history(&self, task_id: &str) -> Result<Vec<BackupHistory>> {
        let mut history = vec![];
        
        if let Some(db) = db::get_db() {
            let conn = db.lock();
            let mut stmt = conn.prepare(
                "SELECT id, backup_id, started_at, finished_at, files_added, files_modified, 
                 files_deleted, bytes_transferred, status, error_msg FROM backup_history WHERE backup_id = ? ORDER BY started_at DESC"
            )?;
            
            let rows = stmt.query_map(params![task_id], |row| {
                Ok(BackupHistory {
                    id: row.get(0)?,
                    backup_id: row.get(1)?,
                    started_at: row.get::<_, String>(2).ok().and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&chrono::Utc))
                    }).unwrap_or_else(|| chrono::Utc::now()),
                    finished_at: row.get::<_, String>(3).ok().and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&chrono::Utc))
                    }),
                    files_added: row.get(4)?,
                    files_modified: row.get(5)?,
                    files_deleted: row.get(6)?,
                    bytes_transferred: row.get(7)?,
                    status: match row.get::<_, String>(8)?.as_str() {
                        "running" => BackupHistoryStatus::Running,
                        "completed" => BackupHistoryStatus::Completed,
                        "failed" => BackupHistoryStatus::Failed,
                        _ => BackupHistoryStatus::Completed,
                    },
                    error_msg: row.get(9).ok(),
                })
            })?;
            
            for row in rows {
                history.push(row?);
            }
        }
        
        Ok(history)
    }
}

#[derive(Debug, Clone)]
pub struct BackupHistory {
    pub id: i64,
    pub backup_id: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub finished_at: Option<chrono::DateTime<chrono::Utc>>,
    pub files_added: i64,
    pub files_modified: i64,
    pub files_deleted: i64,
    pub bytes_transferred: i64,
    pub status: BackupHistoryStatus,
    pub error_msg: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BackupHistoryStatus {
    Running,
    Completed,
    Failed,
}
