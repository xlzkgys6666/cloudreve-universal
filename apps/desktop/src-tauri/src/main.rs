use tauri::Manager;
use cloudreve_tauri::*;
use tracing::info;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!("Starting Cloudreve Universal Desktop v0.2.0");

    // 检测便携模式
    let portable = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("portable_data").exists()))
        .unwrap_or(false);

    if portable {
        info!("Portable mode detected");
        std::env::set_var("CLOUDREVE_PORTABLE", "1");
    }

    // 初始化数据库
    let _ = cloudreve_core::db::init_db(portable);

    tauri::Builder::default()
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            
            #[cfg(debug_assertions)]
            window.open_devtools();
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_servers,
            add_server,
            ping_all_servers,
            login,
            list_directory,
            list_transfer_tasks,
            create_backup_task,
            list_backup_tasks,
            run_backup_task,
            get_settings,
            save_settings,
            is_portable_mode,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
