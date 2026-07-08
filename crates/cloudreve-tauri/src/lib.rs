//! Tauri 共享命令库
//!
//! 被桌面端和 Android 端共享使用的 Tauri 命令。

use cloudreve_core::model::*;
use tauri::State;
use std::sync::Arc;

/// Tauri 应用状态
pub struct AppState {
    pub core: Arc<cloudreve_core::api::client::ApiClient>,
}

/// 获取服务器列表
#[tauri::command]
pub async fn list_servers(state: State<'_, AppState>) -> Result<Vec<ServerEndpoint>, String> {
    // 从数据库读取服务器列表
    Ok(vec![])
}

/// 添加服务器
#[tauri::command]
pub async fn add_server(
    name: String,
    url: String,
    state: State<'_, AppState>,
) -> Result<ServerEndpoint, String> {
    Ok(ServerEndpoint {
        id: cloudreve_core::crypto::gen_uuid(),
        name,
        url,
        is_default: false,
        ping_ms: None,
        status: cloudreve_core::model::ServerStatus::Unknown,
        version: None,
        last_checked: None,
    })
}

/// 测速所有服务器
#[tauri::command]
pub async fn ping_all_servers(state: State<'_, AppState>) -> Result<Vec<ServerEndpoint>, String> {
    Ok(vec![])
}

/// 登录
#[tauri::command]
pub async fn login(
    server_id: String,
    username: String,
    password: String,
    state: State<'_, AppState>,
) -> Result<LoginResponse, String> {
    Ok(LoginResponse {
        user: UserInfo {
            id: 0,
            user_name: username,
            nickname: "".to_string(),
            avatar: "".to_string(),
            email: "".to_string(),
            group_name: "".to_string(),
            total_size: 0,
            used_size: 0,
        },
        token: "".to_string(),
        expires: 0,
    })
}

/// 列出目录
#[tauri::command]
pub async fn list_directory(
    path: String,
    state: State<'_, AppState>,
) -> Result<DirectoryListing, String> {
    Ok(DirectoryListing {
        objects: vec![],
        path,
        policy: None,
    })
}

/// 获取传输任务列表
#[tauri::command]
pub async fn list_transfer_tasks(state: State<'_, AppState>) -> Result<Vec<TransferTask>, String> {
    Ok(vec![])
}

/// 创建备份任务
#[tauri::command]
pub async fn create_backup_task(
    name: String,
    local_path: String,
    remote_path: String,
    sync_mode: String,
    schedule_type: String,
    exclude_patterns: Vec<String>,
    keep_versions: i32,
    state: State<'_, AppState>,
) -> Result<BackupTask, String> {
    use chrono::Utc;
    use cloudreve_core::model::*;
    
    let mode = match sync_mode.as_str() {
        "remote_to_local" => SyncMode::RemoteToLocal,
        "bidirectional" => SyncMode::Bidirectional,
        _ => SyncMode::LocalToRemote,
    };
    
    let schedule = match schedule_type.as_str() {
        "hourly" => BackupSchedule { enabled: true, schedule_type: ScheduleType::Hourly, cron_expr: None, interval_minutes: Some(60) },
        "daily" => BackupSchedule { enabled: true, schedule_type: ScheduleType::Daily, cron_expr: None, interval_minutes: None },
        "weekly" => BackupSchedule { enabled: true, schedule_type: ScheduleType::Weekly, cron_expr: None, interval_minutes: None },
        _ => BackupSchedule { enabled: false, schedule_type: ScheduleType::Manual, cron_expr: None, interval_minutes: None },
    };
    
    Ok(BackupTask {
        id: cloudreve_core::crypto::gen_uuid(),
        name,
        local_path,
        remote_path,
        sync_mode: mode,
        schedule,
        exclude_patterns,
        keep_versions,
        status: BackupStatus::Idle,
        last_run: None,
        next_run: None,
        created_at: Utc::now(),
        server_id: "".to_string(),
    })
}

/// 获取备份任务列表
#[tauri::command]
pub async fn list_backup_tasks(state: State<'_, AppState>) -> Result<Vec<BackupTask>, String> {
    Ok(vec![])
}

/// 运行备份任务
#[tauri::command]
pub async fn run_backup_task(
    task_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    Ok(())
}

/// 获取应用设置
#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    Ok(AppSettings::default())
}

/// 保存应用设置
#[tauri::command]
pub async fn save_settings(
    settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<(), String> {
    Ok(())
}

/// 检查是否便携模式
#[tauri::command]
pub fn is_portable_mode() -> bool {
    cloudreve_core::db::is_portable()
}
