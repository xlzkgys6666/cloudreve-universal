//! 本地 SQLite 数据库管理
//!
//! 存储配置、账号、服务器列表、传输历史、备份任务等。
//! 便携版模式下数据库存于 exe 同级目录。

use rusqlite::{Connection, Result as SqlResult, params};
use std::path::{Path, PathBuf};
use dirs::data_dir;
use once_cell::sync::OnceCell;
use parking_lot::Mutex;

static DB: OnceCell<Mutex<Connection>> = OnceCell::new();

/// 初始化数据库连接
pub fn init_db(portable: bool) -> SqlResult<()> {
    let db_path = get_db_path(portable);
    
    // 确保父目录存在
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    
    let conn = Connection::open(&db_path)?;
    
    // 创建表
    conn.execute_batch(
        r#"
        -- 服务器配置
        CREATE TABLE IF NOT EXISTS servers (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            url TEXT NOT NULL UNIQUE,
            is_default INTEGER DEFAULT 0,
            ping_ms INTEGER,
            status TEXT DEFAULT 'unknown',
            version TEXT,
            last_checked TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP
        );
        
        -- 账号凭据
        CREATE TABLE IF NOT EXISTS credentials (
            id TEXT PRIMARY KEY,
            server_id TEXT NOT NULL,
            username TEXT NOT NULL,
            password_encrypted TEXT NOT NULL,
            token TEXT,
            token_expires TEXT,
            is_default INTEGER DEFAULT 0,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(server_id, username)
        );
        
        -- 传输任务
        CREATE TABLE IF NOT EXISTS transfers (
            id TEXT PRIMARY KEY,
            task_type TEXT NOT NULL,
            file_name TEXT NOT NULL,
            file_path TEXT NOT NULL,
            total_size INTEGER DEFAULT 0,
            completed_size INTEGER DEFAULT 0,
            status TEXT DEFAULT 'queued',
            speed_bytes_per_sec INTEGER DEFAULT 0,
            error_msg TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
            server_id TEXT NOT NULL
        );
        
        -- 备份任务
        CREATE TABLE IF NOT EXISTS backups (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            local_path TEXT NOT NULL,
            remote_path TEXT NOT NULL,
            sync_mode TEXT DEFAULT 'local_to_remote',
            schedule_enabled INTEGER DEFAULT 0,
            schedule_type TEXT DEFAULT 'manual',
            cron_expr TEXT,
            interval_minutes INTEGER,
            exclude_patterns TEXT,
            keep_versions INTEGER DEFAULT 0,
            status TEXT DEFAULT 'idle',
            last_run TEXT,
            next_run TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            server_id TEXT NOT NULL
        );
        
        -- 备份历史记录
        CREATE TABLE IF NOT EXISTS backup_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            backup_id TEXT NOT NULL,
            started_at TEXT DEFAULT CURRENT_TIMESTAMP,
            finished_at TEXT,
            files_added INTEGER DEFAULT 0,
            files_modified INTEGER DEFAULT 0,
            files_deleted INTEGER DEFAULT 0,
            bytes_transferred INTEGER DEFAULT 0,
            status TEXT DEFAULT 'running',
            error_msg TEXT
        );
        
        -- 应用设置
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        
        -- 索引
        CREATE INDEX IF NOT EXISTS idx_transfers_status ON transfers(status);
        CREATE INDEX IF NOT EXISTS idx_backups_server ON backups(server_id);
        CREATE INDEX IF NOT EXISTS idx_backup_history ON backup_history(backup_id);
        "#
    )?;
    
    let _ = DB.set(Mutex::new(conn));
    Ok(())
}

/// 获取数据库路径
pub fn get_db_path(portable: bool) -> PathBuf {
    if portable {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
        exe_dir.join("portable_data").join("cloudreve.db")
    } else {
        data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("cloudreve-universal")
            .join("cloudreve.db")
    }
}

/// 获取数据库连接
pub fn get_db() -> Option<Mutex<Connection>> {
    DB.get().cloned()
}

/// 检查是否便携模式
pub fn is_portable() -> bool {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()));
    
    if let Some(dir) = exe_dir {
        dir.join("portable_data").exists()
    } else {
        false
    }
}
