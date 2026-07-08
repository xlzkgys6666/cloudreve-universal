use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

// ==================== 用户模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: u64,
    pub user_name: String,
    pub nickname: String,
    pub avatar: String,
    pub email: String,
    pub group_name: String,
    pub total_size: i64,
    pub used_size: i64,
}

// ==================== 文件/目录模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileObject {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(rename = "type")]
    pub obj_type: String, // "file" or "folder"
    pub size: i64,
    pub date: String,
    pub policy: Option<StoragePolicy>,
    pub pic: Option<String>, // thumbnail URL
    pub preview: Option<bool>,
    pub create_date: Option<String>,
    #[serde(default)]
    pub is_folder: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoragePolicy {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub policy_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryListing {
    pub objects: Vec<FileObject>,
    pub path: String,
    pub policy: Option<StoragePolicy>,
}

// ==================== 上传模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadSession {
    pub session_id: String,
    pub chunks: i32,
    pub chunk_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadCredential {
    pub token: String,
    pub url: String,
    pub headers: std::collections::HashMap<String, String>,
}

// ==================== 下载模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadUrl {
    pub url: String,
    pub headers: std::collections::HashMap<String, String>,
    pub expires: Option<DateTime<Utc>>,
}

// ==================== 服务器/端点模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerEndpoint {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub ping_ms: Option<i64>,
    #[serde(default)]
    pub status: ServerStatus,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub last_checked: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ServerStatus {
    Unknown,
    Online,
    Offline,
    Slow,
}

impl Default for ServerStatus {
    fn default() -> Self { ServerStatus::Unknown }
}

// ==================== 传输任务模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferTask {
    pub id: String,
    #[serde(rename = "type")]
    pub task_type: TransferType,
    pub file_name: String,
    pub file_path: String,
    pub total_size: i64,
    pub completed_size: i64,
    pub status: TransferStatus,
    pub speed_bytes_per_sec: i64,
    pub error_msg: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub server_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TransferType {
    Upload,
    Download,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TransferStatus {
    Queued,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

// ==================== 备份任务模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupTask {
    pub id: String,
    pub name: String,
    pub local_path: String,
    pub remote_path: String,
    pub sync_mode: SyncMode,
    pub schedule: BackupSchedule,
    #[serde(default)]
    pub exclude_patterns: Vec<String>,
    #[serde(default)]
    pub keep_versions: i32, // 0 = 不保留版本
    pub status: BackupStatus,
    pub last_run: Option<DateTime<Utc>>,
    pub next_run: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub server_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SyncMode {
    LocalToRemote, // 仅上传
    RemoteToLocal, // 仅下载
    Bidirectional, // 双向同步
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSchedule {
    #[serde(default)]
    pub enabled: bool,
    #[serde(rename = "type")]
    pub schedule_type: ScheduleType,
    #[serde(default)]
    pub cron_expr: Option<String>,
    #[serde(default)]
    pub interval_minutes: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ScheduleType {
    Manual,
    Hourly,
    Daily,
    Weekly,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum BackupStatus {
    Idle,
    Running,
    Paused,
    Error,
}

// ==================== 应用设置模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String, // "dark", "light", "system"
    pub language: String,
    pub max_concurrent_uploads: i32,
    pub max_concurrent_downloads: i32,
    pub chunk_size_mb: i32,
    pub auto_ping_interval_sec: i64,
    pub auto_switch_server: bool,
    pub notifications_enabled: bool,
    pub backup_default_keep_versions: i32,
    pub default_sync_mode: SyncMode,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            language: "zh-CN".to_string(),
            max_concurrent_uploads: 3,
            max_concurrent_downloads: 5,
            chunk_size_mb: 4,
            auto_ping_interval_sec: 300,
            auto_switch_server: true,
            notifications_enabled: true,
            backup_default_keep_versions: 3,
            default_sync_mode: SyncMode::LocalToRemote,
        }
    }
}

// ==================== 登录凭据模型 ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginCredential {
    pub server_id: String,
    pub username: String,
    pub password_encrypted: String, // AES-GCM 加密
    pub token: Option<String>,
    pub token_expires: Option<DateTime<Utc>>,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub captcha: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user: UserInfo,
    pub token: String,
    pub expires: i64,
}
