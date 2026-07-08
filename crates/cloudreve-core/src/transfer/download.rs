//! 下载管理器扩展
//! 提供批量下载、文件夹下载等功能。

use crate::api::client::ApiClient;
use crate::error::Result;
use std::path::Path;
use tracing::info;

impl ApiClient {
    /// 下载文件夹（递归下载所有文件）
    pub async fn download_folder(
        &self,
        folder_path: &str,
        local_dir: &Path,
    ) -> Result<()> {
        let listing = self.list_directory(folder_path).await?;
        
        tokio::fs::create_dir_all(local_dir).await?;
        
        for obj in listing.objects {
            let local_path = local_dir.join(&obj.name);
            
            if obj.is_folder {
                // 递归下载子文件夹
                let sub_path = crate::utils::join_path(folder_path, &obj.name);
                let _ = self.download_folder(&sub_path, &local_path).await;
            } else {
                // 下载文件
                let _ = self.download_file(&obj.id, &obj.name, &local_path, obj.size, None).await;
            }
        }
        
        info!("Folder download complete: {}", folder_path);
        Ok(())
    }
}
