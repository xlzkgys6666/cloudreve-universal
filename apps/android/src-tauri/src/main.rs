fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            cloudreve_tauri::list_servers,
            cloudreve_tauri::add_server,
            cloudreve_tauri::ping_all_servers,
            cloudreve_tauri::login,
            cloudreve_tauri::list_directory,
            cloudreve_tauri::list_transfer_tasks,
            cloudreve_tauri::create_backup_task,
            cloudreve_tauri::list_backup_tasks,
            cloudreve_tauri::run_backup_task,
            cloudreve_tauri::get_settings,
            cloudreve_tauri::save_settings,
            cloudreve_tauri::is_portable_mode,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
