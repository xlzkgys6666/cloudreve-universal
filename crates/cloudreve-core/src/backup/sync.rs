//! 备份同步引擎
//!
//! 增量同步算法，仅传输变更文件。

use crate::error::Result;
use crate::model::*;
use crate::backup::manager::BackupManager;
use std::collections::HashMap;
use std::path::Path;
use tracing::info;

impl BackupManager {
    /// 计算增量变更（本地 vs 远程）
    pub async fn calculate_changes(
        &self,
        task: &BackupTask,
    ) -> Result<SyncChanges> {
        // 扫描本地文件
        let local_files = crate::fs::scan_local_dir(&task.local_path, &task.exclude_patterns)?;
        
        // 列出远程文件
        let remote_listing = self.api.list_directory(&task.remote_path).await?;
        
        let mut to_upload = vec![];
        let mut to_download = vec![];
        let mut unchanged = vec![];
        
        let remote_map: HashMap<String, i64> = remote_listing.objects.iter()
            .filter(|o| !o.is_folder)
            .map(|o| (o.name.clone(), o.size))
            .collect();
        
        for local in local_files {
            let name = local.path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            
            if name.is_empty() {
                continue;
            }
            
            match remote_map.get(&name) {
                Some(&remote_size) => {
                    if local.size != remote_size {
                        to_upload.push(local.path);
                    } else {
                        unchanged.push(name);
                    }
                }
                None => {
                    to_upload.push(local.path);
                }
            }
        }
        
        // 远程有但本地没有的文件（需要下载）
        for obj in remote_listing.objects {
            if obj.is_folder {
                continue;
            }
            let local_path = Path::new(&task.local_path).join(&obj.name);
            if !local_path.exists() {
                to_download.push(obj.id);
            }
        }
        
        Ok(SyncChanges {
            to_upload,
            to_download,
            unchanged,
        })
    }
}

pub struct SyncChanges {
    pub to_upload: Vec<std::path::PathBuf>,
    pub to_download: Vec<String>,
    pub unchanged: Vec<String>,
}
