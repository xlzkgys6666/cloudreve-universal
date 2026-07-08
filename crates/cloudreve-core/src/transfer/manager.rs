//! 传输管理器
//!
//! 管理上传/下载队列，支持并行传输、断点续传、进度追踪。

use crate::error::{CoreError, Result};
use crate::model::*;
use crate::db;
use crate::api::client::ApiClient;
use rusqlite::params;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock, Semaphore};
use tokio::task::JoinHandle;
use std::collections::HashMap;
use tracing::{info, warn, error, debug};
use std::path::Path;
use parking_lot::Mutex;

pub struct TransferManager {
    api: Arc<ApiClient>,
    tasks: Arc<RwLock<HashMap<String, TransferTask>>>,
    upload_limit: Semaphore,
    download_limit: Semaphore,
    running: Arc<RwLock<bool>>,
    progress_tx: Arc<Mutex<Option<mpsc::Sender<TransferProgress>>>>,
}

#[derive(Debug, Clone)]
pub struct TransferProgress {
    pub task_id: String,
    pub file_name: String,
    pub completed: i64,
    pub total: i64,
    pub speed: i64,
    pub status: TransferStatus,
}

impl TransferManager {
    pub fn new(api: Arc<ApiClient>, max_uploads: usize, max_downloads: usize) -> Self {
        Self {
            api,
            tasks: Arc::new(RwLock::new(HashMap::new())),
            upload_limit: Semaphore::new(max_uploads),
            download_limit: Semaphore::new(max_downloads),
            running: Arc::new(RwLock::new(true)),
            progress_tx: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_progress_sender(&self, tx: mpsc::Sender<TransferProgress>) {
        *self.progress_tx.lock() = Some(tx);
    }

    /// 添加上传任务
    pub async fn add_upload_task(&self, local_path: String, remote_path: String) -> Result<String> {
        let task_id = crate::crypto::gen_uuid();
        let file_name = crate::utils::get_filename(&local_path);
        let size = std::fs::metadata(&local_path)?.len() as i64;
        
        let task = TransferTask {
            id: task_id.clone(),
            task_type: TransferType::Upload,
            file_name: file_name.clone(),
            file_path: remote_path,
            total_size: size,
            completed_size: 0,
            status: TransferStatus::Queued,
            speed_bytes_per_sec: 0,
            error_msg: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            server_id: self.api.get_active_server_id().unwrap_or_default(),
        };
        
        self.save_task_to_db(&task).await?;
        self.tasks.write().await.insert(task_id.clone(), task);
        
        // 启动传输
        let this = self.clone_ref();
        tokio::spawn(async move {
            let _ = this.run_upload(task_id, local_path, file_name).await;
        });
        
        Ok(task_id)
    }

    /// 添加下载任务
    pub async fn add_download_task(&self, file_id: String, file_name: String, file_path: String, size: i64) -> Result<String> {
        let task_id = crate::crypto::gen_uuid();
        
        let task = TransferTask {
            id: task_id.clone(),
            task_type: TransferType::Download,
            file_name: file_name.clone(),
            file_path: file_path.clone(),
            total_size: size,
            completed_size: 0,
            status: TransferStatus::Queued,
            speed_bytes_per_sec: 0,
            error_msg: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            server_id: self.api.get_active_server_id().unwrap_or_default(),
        };
        
        self.save_task_to_db(&task).await?;
        self.tasks.write().await.insert(task_id.clone(), task);
        
        let this = self.clone_ref();
        tokio::spawn(async move {
            let _ = this.run_download(task_id, file_id, file_path, file_name, size).await;
        });
        
        Ok(task_id)
    }

    async fn run_upload(&self, task_id: String, local_path: String, file_name: String) -> Result<()> {
        let _permit = self.upload_limit.acquire().await.expect("semaphore");
        
        self.update_task_status(&task_id, TransferStatus::Running, None).await?;
        
        let path = std::path::Path::new(&local_path);
        let (tx, mut rx) = mpsc::channel::<(i64, i64)>(100);
        
        let api = self.api.clone();
        let task_id_clone = task_id.clone();
        let progress_handle = tokio::spawn(async move {
            let mut last_completed = 0i64;
            let mut last_time = std::time::Instant::now();
            
            while let Some((completed, total)) = rx.recv().await {
                let elapsed = last_time.elapsed().as_secs_f64();
                let speed = if elapsed > 0.0 {
                    ((completed - last_completed) as f64 / elapsed) as i64
                } else { 0 };
                
                last_completed = completed;
                last_time = std::time::Instant::now();
                
                // 这里可以发送进度到前端
                debug!("Upload progress {}: {}/{} ({} B/s)", task_id_clone, completed, total, speed);
            }
        });
        
        let result = api.upload_file(path, &file_name, Some(tx)).await;
        
        let _ = progress_handle.await;
        
        match result {
            Ok(_) => {
                self.update_task_status(&task_id, TransferStatus::Completed, None).await?;
            }
            Err(e) => {
                self.update_task_status(&task_id, TransferStatus::Failed, Some(e.to_string())).await?;
                return Err(e);
            }
        }
        
        Ok(())
    }

    async fn run_download(&self, task_id: String, file_id: String, file_path: String, file_name: String, size: i64) -> Result<()> {
        let _permit = self.download_limit.acquire().await.expect("semaphore");
        
        self.update_task_status(&task_id, TransferStatus::Running, None).await?;
        
        let (tx, mut rx) = mpsc::channel::<(i64, i64)>(100);
        
        let task_id_clone = task_id.clone();
        let progress_handle = tokio::spawn(async move {
            let mut last_completed = 0i64;
            let mut last_time = std::time::Instant::now();
            
            while let Some((completed, total)) = rx.recv().await {
                let elapsed = last_time.elapsed().as_secs_f64();
                let speed = if elapsed > 0.0 {
                    ((completed - last_completed) as f64 / elapsed) as i64
                } else { 0 };
                
                last_completed = completed;
                last_time = std::time::Instant::now();
                
                debug!("Download progress {}: {}/{} ({} B/s)", task_id_clone, completed, total, speed);
            }
        });
        
        let path = std::path::Path::new(&file_path);
        let result = self.api.download_file(&file_id, &file_name, path, size, Some(tx)).await;
        
        let _ = progress_handle.await;
        
        match result {
            Ok(_) => {
                self.update_task_status(&task_id, TransferStatus::Completed, None).await?;
            }
            Err(e) => {
                self.update_task_status(&task_id, TransferStatus::Failed, Some(e.to_string())).await?;
                return Err(e);
            }
        }
        
        Ok(())
    }

    async fn update_task_status(&self, task_id: &str, status: TransferStatus, error: Option<String>) -> Result<()> {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(task_id) {
            task.status = status;
            task.error_msg = error;
            task.updated_at = chrono::Utc::now();
        }
        
        if let Some(db) = db::get_db() {
            db.lock().execute(
                "UPDATE transfers SET status = ?, error_msg = ?, updated_at = ? WHERE id = ?",
                params![
                    match status {
                        TransferStatus::Queued => "queued",
                        TransferStatus::Running => "running",
                        TransferStatus::Paused => "paused",
                        TransferStatus::Completed => "completed",
                        TransferStatus::Failed => "failed",
                        TransferStatus::Cancelled => "cancelled",
                    },
                    error.unwrap_or_default(),
                    chrono::Utc::now().to_rfc3339(),
                    task_id,
                ],
            )?;
        }
        
        Ok(())
    }

    async fn save_task_to_db(&self, task: &TransferTask) -> Result<()> {
        if let Some(db) = db::get_db() {
            db.lock().execute(
                "INSERT OR REPLACE INTO transfers (id, task_type, file_name, file_path, total_size, completed_size, status, speed_bytes_per_sec, error_msg, created_at, updated_at, server_id) 
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    &task.id,
                    match task.task_type {
                        TransferType::Upload => "upload",
                        TransferType::Download => "download",
                    },
                    &task.file_name,
                    &task.file_path,
                    task.total_size,
                    task.completed_size,
                    match task.status {
                        TransferStatus::Queued => "queued",
                        TransferStatus::Running => "running",
                        TransferStatus::Paused => "paused",
                        TransferStatus::Completed => "completed",
                        TransferStatus::Failed => "failed",
                        TransferStatus::Cancelled => "cancelled",
                    },
                    task.speed_bytes_per_sec,
                    task.error_msg.as_ref().unwrap_or(&"".to_string()),
                    task.created_at.to_rfc3339(),
                    task.updated_at.to_rfc3339(),
                    &task.server_id,
                ],
            )?;
        }
        Ok(())
    }

    /// 获取所有任务
    pub async fn list_tasks(&self) -> Vec<TransferTask> {
        self.tasks.read().await.values().cloned().collect()
    }

    /// 取消任务
    pub async fn cancel_task(&self, task_id: &str) -> Result<()> {
        self.update_task_status(task_id, TransferStatus::Cancelled, None).await
    }

    /// 重试失败任务
    pub async fn retry_task(&self, task_id: &str) -> Result<()> {
        // 从数据库重新加载并启动
        Ok(())
    }

    fn clone_ref(&self) -> Arc<Self> {
        Arc::new(Self {
            api: self.api.clone(),
            tasks: self.tasks.clone(),
            upload_limit: Semaphore::new(self.upload_limit.available_permits()),
            download_limit: Semaphore::new(self.download_limit.available_permits()),
            running: self.running.clone(),
            progress_tx: self.progress_tx.clone(),
        })
    }
}

// 扩展 ApiClient 获取活跃服务器 ID
trait ApiClientExt {
    fn get_active_server_id(&self) -> Option<String>;
}

impl ApiClientExt for ApiClient {
    fn get_active_server_id(&self) -> Option<String> {
        // 这里需要通过某种方式获取，暂时返回 None
        None
    }
}
