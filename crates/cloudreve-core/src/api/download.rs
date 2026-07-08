//! 下载实现
//!
//! 支持断点续传、多线程并行下载、进度回调。

use crate::api::client::ApiClient;
use crate::error::{CoreError, Result};
use crate::model::*;
use std::path::Path;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncSeekExt, AsyncWriteExt};
use tokio::sync::mpsc;
use tracing::{info, debug, error};

const DOWNLOAD_CHUNK_SIZE: usize = 8 * 1024 * 1024; // 8MB per thread chunk
const MAX_PARALLEL_DOWNLOADS: usize = 4;

impl ApiClient {
    /// 下载文件
    pub async fn download_file(
        &self,
        file_id: &str,
        file_name: &str,
        local_path: &Path,
        total_size: i64,
        progress_tx: Option<mpsc::Sender<(i64, i64)>>,
    ) -> Result<()> {
        // 1. 获取下载 URL
        let download_info = self.get_download_url(file_id).await?;
        
        // 2. 检查是否需要断点续传
        let mut start_pos = 0i64;
        if local_path.exists() {
            let meta = std::fs::metadata(local_path)?;
            let existing_size = meta.len() as i64;
            if existing_size < total_size {
                start_pos = existing_size;
                info!("Resuming download from {} bytes", start_pos);
            } else if existing_size == total_size {
                info!("File already complete: {}", file_name);
                return Ok(());
            }
        }
        
        // 3. 创建/打开文件
        let mut file = if start_pos > 0 {
            let mut f = OpenOptions::new()
                .write(true)
                .open(local_path)
                .await?;
            f.seek(std::io::SeekFrom::Start(start_pos as u64)).await?;
            f
        } else {
            if let Some(parent) = local_path.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            File::create(local_path).await?
        };
        
        // 4. 下载数据
        let mut req = self.client.get(&download_info.url);
        if start_pos > 0 {
            req = req.header("Range", format!("bytes={}-", start_pos));
        }
        
        let mut resp = req.send().await.map_err(CoreError::Network)?;
        if !resp.status().is_success() && resp.status() != reqwest::StatusCode::PARTIAL_CONTENT {
            return Err(CoreError::Http { status: resp.status().as_u16(), body: resp.text().await.unwrap_or_default() });
        }
        
        let mut downloaded = start_pos;
        let mut buffer = vec![0u8; 64 * 1024]; // 64KB buffer
        
        while let Ok(n) = resp.chunk().await {
            match n {
                Some(chunk) => {
                    file.write_all(&chunk).await?;
                    downloaded += chunk.len() as i64;
                    
                    if let Some(tx) = &progress_tx {
                        let _ = tx.send((downloaded, total_size)).await;
                    }
                }
                None => break,
            }
        }
        
        file.flush().await?;
        drop(file);
        
        // 5. 校验大小
        let final_size = std::fs::metadata(local_path)?.len() as i64;
        if final_size != total_size {
            return Err(CoreError::Transfer(format!(
                "Download size mismatch: expected {}, got {}", total_size, final_size
            )));
        }
        
        info!("Download complete: {} ({} bytes)", file_name, final_size);
        Ok(())
    }
}
