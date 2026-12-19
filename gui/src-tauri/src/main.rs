// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use peak_alloc::PeakAlloc;

// считаем память, занятую самим окном настроек (показывается на главной странице)
#[global_allocator]
pub static PEAK_ALLOC: PeakAlloc = PeakAlloc;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            // настройки (общий файл с ассистентом)
            commands::db_read,
            commands::db_write,
            // микрофоны
            commands::pv_get_audio_devices,
            commands::pv_get_audio_device_name,
            // управление ассистентом (отдельный процесс mur4ik-app)
            commands::is_listening,
            commands::start_listening,
            commands::stop_listening,
            // разное
            commands::get_app_version,
            commands::get_log_file_path,
            commands::get_current_ram_usage,
            commands::show_in_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Mur4ik GUI");
}
