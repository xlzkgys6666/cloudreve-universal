//! 分片上传实现
//!
//! 支持断点续传、秒传、并行分片上传。

use crate::api::client::ApiClient;
use crate::error::{CoreError, Result};
use crate::model::*;
use std::path::Path;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::sync::mpsc;
use tracing::{info, debug, error};
use std::sync::Arc;

const DEFAULT_CHUNK_SIZE: usize = 4 * 1024 * 1024; // 4MB
const MAX_CONCURRENT_CHUNKS: usize = 4;

impl ApiClient {
    /// 上传文件（完整流程：秒传检查 → 分片上传 → 确认）
    pub async fn upload_file(
        &self,
        local_path: &Path,
        remote_path: &str,
        progress_tx: Option<mpsc::Sender<(i64, i64)>>,
    ) -> Result<FileObject> {
        let file_name = local_path.file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| CoreError::InvalidPath("Invalid file name".to_string()))?;
        
        let file_size = std::fs::metadata(local_path)?.len() as i64;
        
        // 1. 计算 SHA-1 用于秒传检查
        let sha1 = crate::crypto::sha1_file(local_path)?;
        debug!("File SHA-1: {}", sha1);
        
        // 2. 尝试秒传
        match self.try_rapid_upload(remote_path, file_name, file_size, &sha1).await {
            Ok(file_obj) => {
                info!("Rapid upload success: {}", file_name);
                if let Some(tx) = progress_tx {
                    let _ = tx.send((file_size, file_size)).await;
                }
                return Ok(file_obj);
            }
            Err(_) => {
                debug!("Rapid upload failed, proceeding with chunked upload");
            }
        }
        
        // 3. 创建上传会话
        let session = self.create_upload_session(remote_path, file_name, file_size).await?;
        
        // 4. 分片上传
        let chunk_size = session.chunk_size as usize;
        let total_chunks = session.chunks as usize;
        
        let mut file = File::open(local_path).await?;
        let mut uploaded = 0i64;
        
        for chunk_index in 0..total_chunks {
            let offset = chunk_index * chunk_size;
            let current_chunk_size = std::cmp::min(chunk_size as i64, file_size - offset as i64) as usize;
            
            let mut chunk_data = vec![0u8; current_chunk_size];
            file.seek(std::io::SeekFrom::Start(offset as u64)).await?;
            file.read_exact(&mut chunk_data).await?;
            
            // 上传分片
            let success = self.upload_chunk(&session.session_id, chunk_index, &chunk_data).await?;
            if !success {
                return Err(CoreError::Transfer(format!("Chunk {} upload failed", chunk_index)));
            }
            
            uploaded += current_chunk_size as i64;
            if let Some(tx) = &progress_tx {
                let _ = tx.send((uploaded, file_size)).await;
            }
        }
        
        // 5. 确认上传完成
        self.confirm_upload(&session.session_id).await
    }

    /// 尝试秒传
    async fn try_rapid_upload(&self, path: &str, name: &str, size: i64, sha1: &str) -> Result<FileObject> {
        let url = self.build_url("/file/rapid_upload")?;
        let token = self.get_token()?;
        
        let body = serde_json::json!({
            "path": path,
            "name": name,
            "size": size,
            "hash": sha1
        });
        
        let resp = self.post_with_retry(&url, &body, Some(&token)).await?;
        let result: serde_json::Value = resp.json().await.map_err(CoreError::Network)?;
        
        // 如果 data 不为 null 且不是错误，说明秒传成功
        if let Some(data) = result.get("data") {
            if !data.is_null() {
                return serde_json::from_value(data.clone()).map_err(|e| CoreError::Serialization(e));
            }
        }
        
        Err(CoreError::Transfer("Rapid upload not available".to_string()))
    }

    /// 上传单个分片
    async fn upload_chunk(&self, session_id: &str, chunk_index: usize, data: &[u8]) -> Result<bool> {
        let url = self.build_url(&format!("/file/upload/{}/{}", session_id, chunk_index))?;
        let token = self.get_token()?;
        
        let resp = self.client
            .post(&url)
            .header("Cookie", format!("cloudreve-session={}", token))
            .body(data.to_vec())
            .send()
            .await
            .map_err(CoreError::Network)?;
        
        Ok(resp.status().is_success())
    }

    /// 确认上传完成
    async fn confirm_upload(&self, session_id: &str) -> Result<FileObject> {
        let url = self.build_url(&format!("/file/upload/{}/confirm", session_id))?;
        let token = self.get_token()?;
        
        let resp = self.client
            .post(&url)
            .header("Cookie", format!("cloudreve-session={}", token))
            .send()
            .await
            .map_err(CoreError::Network)?;
        
        let result: serde_json::Value = resp.json().await.map_err(CoreError::Network)?;
        
        let data = result.get("data")
            .ok_or_else(|| CoreError::Api { code: 0, message: "Missing data".to_string() })?;
        
        serde_json::from_value(data.clone()).map_err(|e| CoreError::Serialization(e))
    }
}
