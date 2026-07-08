//! 认证/账号管理器

use crate::error::{CoreError, Result};
use crate::model::*;
use crate::db;
use crate::crypto;
use rusqlite::params;
use std::collections::HashMap;
use parking_lot::Mutex;
use once_cell::sync::Lazy;

static AUTH_MANAGER: Lazy<Mutex<AuthManager>> = Lazy::new(|| {
    Mutex::new(AuthManager::new())
});

pub struct AuthManager {
    master_password_hash: Option<String>,
    active_credential: Option<LoginCredential>,
}

impl AuthManager {
    fn new() -> Self {
        Self {
            master_password_hash: None,
            active_credential: None,
        }
    }

    /// 设置主密码（首次设置）
    pub fn set_master_password(&mut self, password: &str) -> Result<String> {
        let hash = crypto::hash_master_password(password)?;
        self.master_password_hash = Some(hash.clone());
        // 保存到数据库
        if let Some(db) = db::get_db() {
            let _ = db.lock().execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)",
                params!["master_password_hash", &hash],
            );
        }
        Ok(hash)
    }

    /// 验证主密码
    pub fn verify_master_password(&self, password: &str) -> Result<bool> {
        let hash = self.master_password_hash.clone()
            .or_else(|| {
                if let Some(db) = db::get_db() {
                    db.lock().query_row(
                        "SELECT value FROM settings WHERE key = ?",
                        params!["master_password_hash"],
                        |row| row.get::<_, String>(0),
                    ).ok()
                } else {
                    None
                }
            });
        
        match hash {
            Some(h) => crypto::verify_master_password(password, &h),
            None => Ok(false),
        }
    }

    /// 保存账号（加密存储）
    pub fn save_credential(&self, cred: &LoginCredential, master_password: &str) -> Result<()> {
        let encrypted_pwd = crypto::encrypt_data(&cred.password_encrypted, master_password)?;
        
        if let Some(db) = db::get_db() {
            db.lock().execute(
                "INSERT OR REPLACE INTO credentials (id, server_id, username, password_encrypted, token, token_expires, is_default) 
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
                params![
                    crypto::gen_uuid(),
                    cred.server_id,
                    cred.username,
                    encrypted_pwd,
                    cred.token.as_ref().unwrap_or(&"".to_string()),
                    cred.token_expires.map(|t| t.to_rfc3339()).unwrap_or_default(),
                    if cred.is_default { 1 } else { 0 },
                ],
            )?;
        }
        Ok(())
    }

    /// 读取所有账号
    pub fn list_credentials(&self, master_password: &str) -> Result<Vec<LoginCredential>> {
        let mut creds = vec![];
        
        if let Some(db) = db::get_db() {
            let conn = db.lock();
            let mut stmt = conn.prepare(
                "SELECT server_id, username, password_encrypted, token, token_expires, is_default FROM credentials"
            )?;
            
            let rows = stmt.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i32>(5)?,
                ))
            })?;
            
            for row in rows {
                let (server_id, username, encrypted_pwd, token, expires_str, is_default) = row?;
                
                let password = crypto::decrypt_data(&encrypted_pwd, master_password)
                    .unwrap_or_default();
                
                let token_expires = if expires_str.is_empty() {
                    None
                } else {
                    chrono::DateTime::parse_from_rfc3339(&expires_str)
                        .ok()
                        .map(|dt| dt.with_timezone(&chrono::Utc))
                };
                
                creds.push(LoginCredential {
                    server_id,
                    username,
                    password_encrypted: password,
                    token: if token.is_empty() { None } else { Some(token) },
                    token_expires,
                    is_default: is_default == 1,
                });
            }
        }
        
        Ok(creds)
    }

    /// 删除账号
    pub fn delete_credential(&self, server_id: &str, username: &str) -> Result<()> {
        if let Some(db) = db::get_db() {
            db.lock().execute(
                "DELETE FROM credentials WHERE server_id = ? AND username = ?",
                params![server_id, username],
            )?;
        }
        Ok(())
    }

    /// 设置默认账号
    pub fn set_default_credential(&self, server_id: &str, username: &str) -> Result<()> {
        if let Some(db) = db::get_db() {
            let mut conn = db.lock();
            conn.execute("UPDATE credentials SET is_default = 0", [])?;
            conn.execute(
                "UPDATE credentials SET is_default = 1 WHERE server_id = ? AND username = ?",
                params![server_id, username],
            )?;
        }
        Ok(())
    }
}

/// 获取全局认证管理器
pub fn auth_manager() -> &'static Mutex<AuthManager> {
    &AUTH_MANAGER
}
