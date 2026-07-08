//! 文件管理 API 扩展

use crate::api::client::ApiClient;
use crate::error::Result;
use crate::model::*;

impl ApiClient {
    /// 获取文件详情
    pub async fn get_file_info(&self, file_id: &str) -> Result<FileObject> {
        let url = self.build_url(&format!("/file/{}", file_id))?;
        let token = self.get_token()?;
        
        let resp = self.get_with_retry(&url, Some(&token)).await?;
        let body: serde_json::Value = resp.json().await.map_err(crate::error::CoreError::Network)?;
        
        let data = body.get("data")
            .ok_or_else(|| crate::error::CoreError::Api { code: 0, message: "Missing data".to_string() })?;
        
        serde_json::from_value(data.clone()).map_err(|e| crate::error::CoreError::Serialization(e))
    }

    /// 获取文件分享链接
    pub async fn create_share(&self, file_id: &str, expires: i64, password: Option<&str>) -> Result<String> {
        let url = self.build_url("/share")?;
        let token = self.get_token()?;
        
        let mut body = serde_json::json!({
            "id": file_id,
            "type": "file",
            "expires": expires,
            "preview": false
        });
        
        if let Some(pwd) = password {
            body["password"] = serde_json::Value::String(pwd.to_string());
        }
        
        let resp = self.post_with_retry(&url, &body, Some(&token)).await?;
        let result: serde_json::Value = resp.json().await.map_err(crate::error::CoreError::Network)?;
        
        result.get("data")
            .and_then(|d| d.get("key"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| crate::error::CoreError::Api { code: 0, message: "Missing share key".to_string() })
    }

    /// 获取回收站文件
    pub async fn list_trash(&self) -> Result<Vec<FileObject>> {
        let url = self.build_url("/object/trash")?;
        let token = self.get_token()?;
        
        let resp = self.get_with_retry(&url, Some(&token)).await?;
        let body: serde_json::Value = resp.json().await.map_err(crate::error::CoreError::Network)?;
        
        let data = body.get("data")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
        
        serde_json::from_value(serde_json::Value::Array(data)).map_err(|e| crate::error::CoreError::Serialization(e))
    }

    /// 从回收站恢复
    pub async fn restore_from_trash(&self, ids: &[String]) -> Result<()> {
        let url = self.build_url("/object/restore")?;
        let token = self.get_token()?;
        
        let body = serde_json::json!({
            "items": ids.iter().map(|id| serde_json::json!({"id": id})).collect::<Vec<_>>()
        });
        
        let resp = self.post_with_retry(&url, &body, Some(&token)).await?;
        if resp.status().is_success() {
            Ok(())
        } else {
            Err(crate::error::CoreError::Http { status: resp.status().as_u16(), body: resp.text().await.unwrap_or_default() })
        }
    }

    /// 获取存储策略
    pub async fn list_policies(&self) -> Result<Vec<StoragePolicy>> {
        let url = self.build_url("/admin/policy")?;
        let token = self.get_token()?;
        
        let resp = self.get_with_retry(&url, Some(&token)).await?;
        let body: serde_json::Value = resp.json().await.map_err(crate::error::CoreError::Network)?;
        
        let data = body.get("data")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
        
        serde_json::from_value(serde_json::Value::Array(data)).map_err(|e| crate::error::CoreError::Serialization(e))
    }
}
