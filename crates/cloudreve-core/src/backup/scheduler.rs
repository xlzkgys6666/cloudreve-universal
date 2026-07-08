//! 备份定时调度器
//!
//! 基于 cron 表达式或简单间隔执行备份任务。

use crate::error::Result;
use crate::model::*;
use crate::backup::manager::BackupManager;
use std::sync::Arc;
use tokio::time::{interval, Duration, Instant};
use tracing::info;
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::time::SystemTime;

pub struct BackupScheduler {
    manager: Arc<BackupManager>,
    running_tasks: Arc<RwLock<HashMap<String, tokio::task::JoinHandle<()>>>>,
}

impl BackupScheduler {
    pub fn new(manager: Arc<BackupManager>) -> Self {
        Self {
            manager,
            running_tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 启动所有定时备份任务
    pub async fn start_all(&self) -> Result<()> {
        let tasks = self.manager.list_tasks().await;
        
        for task in tasks {
            if task.schedule.enabled {
                self.schedule_task(task).await?;
            }
        }
        
        Ok(())
    }

    /// 调度单个任务
    async fn schedule_task(&self, task: BackupTask) -> Result<()> {
        let manager = self.manager.clone();
        let task_id = task.id.clone();
        let schedule = task.schedule.clone();
        
        let handle = tokio::spawn(async move {
            let interval_duration = match schedule.schedule_type {
                ScheduleType::Hourly => Duration::from_secs(3600),
                ScheduleType::Daily => Duration::from_secs(86400),
                ScheduleType::Weekly => Duration::from_secs(604800),
                ScheduleType::Custom => {
                    Duration::from_secs(schedule.interval_minutes.unwrap_or(60) as u64 * 60)
                }
                ScheduleType::Manual => return,
            };
            
            let mut ticker = interval(interval_duration);
            
            loop {
                ticker.tick().await;
                
                info!("Scheduled backup triggered: {}", task_id);
                if let Err(e) = manager.run_task(&task_id).await {
                    eprintln!("Scheduled backup {} failed: {}", task_id, e);
                }
            }
        });
        
        self.running_tasks.write().await.insert(task_id, handle);
        Ok(())
    }

    /// 停止任务调度
    pub async fn stop_task(&self, task_id: &str) -> Result<()> {
        if let Some(handle) = self.running_tasks.write().await.remove(task_id) {
            handle.abort();
        }
        Ok(())
    }

    /// 立即触发任务（不影响定时调度）
    pub async fn trigger_now(&self, task_id: &str) -> Result<()> {
        self.manager.run_task(task_id).await
    }
}
