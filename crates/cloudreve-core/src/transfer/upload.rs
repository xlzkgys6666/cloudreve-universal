//! 上传管理器扩展
//! 提供批量上传、文件夹上传等功能。

use crate::api::client::ApiClient;
use crate::error::Result;
use std::path::Path;
use walkdir::WalkDir;
use tracing::info;

impl ApiClient {
    /// 上传文件夹（递归上传所有文件）
    pub async fn upload_folder(
        &self,
        local_dir: &Path,
        remote_path: &str,
    ) -> Result<()> {
        let base_path = local_dir.canonicalize()?;
        
        for entry in WalkDir::new(&base_path) {
            let entry = entry?;
            if !entry.file_type().is_file() {
                continue;
            }
            
            let relative_path = entry.path().strip_prefix(&base_path)?;
            let remote_dir = if relative_path.parent().map(|p| p.as_os_str().is_empty()).unwrap_or(true) {
                remote_path.to_string()
            } else {
                crate::utils::join_path(
                    remote_path,
                    &relative_path.parent().unwrap().to_string_lossy().replace('\\', "/")
                )
            };
            
            let file_name = entry.file_name().to_string_lossy().to_string();
            
            // 确保远程目录存在
            let _ = self.create_folder(&remote_dir, &file_name).await;
            
            // 上传文件
            let _ = self.upload_file(entry.path(), &remote_dir, None).await;
        }
        
        info!("Folder upload complete: {} -> {}", local_dir.display(), remote_path);
        Ok(())
    }
}
