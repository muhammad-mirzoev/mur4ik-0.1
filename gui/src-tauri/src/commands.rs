// Команды, которые вызывает интерфейс (Svelte) через `invoke(...)`.
//
// Архитектура: GUI и ассистент — два отдельных процесса.
//  * Настройки хранятся в JSON-файле app.db в папке конфигурации ОС
//    (его читает и ассистент, и GUI).
//  * Ассистент запускается/останавливается через локальный канал управления (порт 47891).

use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use platform_dirs::AppDirs;
use pv_recorder::RecorderBuilder;
use serde_json::{json, Value};

/// Должен совпадать с BUNDLE_IDENTIFIER в app/src/config.rs
const BUNDLE_IDENTIFIER: &str = "com.mur4ik.app";
const DB_FILE_NAME: &str = "app.db";

/// Должен совпадать с CONTROL_PORT в app/src/ipc.rs
const CONTROL_PORT: u16 = 47891;

// ---------------------------------------------------------------------------
// Пути и настройки
// ---------------------------------------------------------------------------

fn config_dir() -> PathBuf {
    AppDirs::new(Some(BUNDLE_IDENTIFIER), false)
        .map(|dirs| dirs.config_dir)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
}

fn db_path() -> PathBuf {
    config_dir().join(DB_FILE_NAME)
}

fn default_settings() -> Value {
    json!({
        "microphone": -1,
        "voice": "",
        "wake_word_engine": "Vosk",
        "speech_to_text_engine": "Vosk",
        "api_keys": { "picovoice": "", "openai": "" }
    })
}

fn load_settings() -> Value {
    if let Ok(text) = std::fs::read_to_string(db_path()) {
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            if value.is_object() {
                return value;
            }
        }
    }

    default_settings()
}

fn save_settings(settings: &Value) -> bool {
    let dir = config_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return false;
    }

    match serde_json::to_string_pretty(settings) {
        Ok(text) => std::fs::write(db_path(), text).is_ok(),
        Err(_) => false,
    }
}

/// Читает настройку по «ключу интерфейса» и возвращает её строкой.
#[tauri::command]
pub fn db_read(key: &str) -> String {
    let settings = load_settings();

    match key {
        "assistant_voice" => settings["voice"].as_str().unwrap_or("").to_string(),
        "selected_microphone" => settings["microphone"].as_i64().unwrap_or(-1).to_string(),
        "selected_wake_word_engine" => match settings["wake_word_engine"].as_str().unwrap_or("Vosk") {
            "Porcupine" => "picovoice".to_string(),
            other => other.to_lowercase(),
        },
        "api_key__picovoice" => settings["api_keys"]["picovoice"].as_str().unwrap_or("").to_string(),
        "api_key__openai" => settings["api_keys"]["openai"].as_str().unwrap_or("").to_string(),
        _ => String::new(),
    }
}

/// Сохраняет настройку по «ключу интерфейса».
#[tauri::command]
pub fn db_write(key: &str, val: &str) -> bool {
    let mut settings = load_settings();

    match key {
        "assistant_voice" => settings["voice"] = json!(val),
        "selected_microphone" => settings["microphone"] = json!(val.trim().parse::<i64>().unwrap_or(-1)),
        "selected_wake_word_engine" => {
            settings["wake_word_engine"] = json!(match val.trim().to_lowercase().as_str() {
                "picovoice" | "porcupine" => "Porcupine",
                "vosk" => "Vosk",
                _ => "Rustpotter",
            })
        }
        "api_key__picovoice" => settings["api_keys"]["picovoice"] = json!(val),
        "api_key__openai" => settings["api_keys"]["openai"] = json!(val),
        _ => return false,
    }

    save_settings(&settings)
}

// ---------------------------------------------------------------------------
// Микрофоны
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn pv_get_audio_devices() -> Vec<String> {
    RecorderBuilder::default().get_audio_devices().unwrap_or_default()
}

#[tauri::command]
pub fn pv_get_audio_device_name(idx: i32) -> String {
    let devices = RecorderBuilder::default().get_audio_devices().unwrap_or_default();

    if idx >= 0 {
        if let Some(name) = devices.get(idx as usize) {
            return name.to_string();
        }
    }

    // -1 (или неизвестный индекс) — микрофон по умолчанию
    String::from("По умолчанию (системный)")
}

// ---------------------------------------------------------------------------
// Управление ассистентом
// ---------------------------------------------------------------------------

fn control_addr() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], CONTROL_PORT))
}

fn assistant_alive() -> bool {
    TcpStream::connect_timeout(&control_addr(), Duration::from_millis(300)).is_ok()
}

/// Где лежит mur4ik-app: переменная MUR4IK_APP_BIN или рядом с GUI.
fn assistant_binary() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("MUR4IK_APP_BIN") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }

    let exe = std::env::current_exe().ok()?;
    let name = if cfg!(target_os = "windows") { "mur4ik-app.exe" } else { "mur4ik-app" };
    let candidate = exe.parent()?.join(name);

    if candidate.exists() {
        Some(candidate)
    } else {
        None
    }
}

#[tauri::command]
pub fn is_listening() -> bool {
    assistant_alive()
}

#[tauri::command(async)]
pub fn start_listening() -> Result<bool, String> {
    if assistant_alive() {
        return Ok(true);
    }

    let binary = assistant_binary().ok_or_else(|| {
        String::from("mur4ik-app не найден рядом с GUI. Соберите проект скриптом scripts/build или задайте MUR4IK_APP_BIN.")
    })?;

    let mut command = Command::new(&binary);
    if let Some(dir) = binary.parent() {
        command.current_dir(dir);
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    command.spawn().map_err(|e| format!("Не удалось запустить ассистента: {}", e))?;

    Ok(true)
}

#[tauri::command(async)]
pub fn stop_listening() {
    if let Ok(mut stream) = TcpStream::connect_timeout(&control_addr(), Duration::from_millis(500)) {
        let _ = stream.write_all(b"quit");
    }

    // ждём, пока ассистент действительно завершится
    for _ in 0..30 {
        if !assistant_alive() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

// ---------------------------------------------------------------------------
// Разное
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub fn get_log_file_path() -> String {
    config_dir().to_string_lossy().to_string()
}

#[tauri::command]
pub fn get_current_ram_usage() -> String {
    format!("{}", crate::PEAK_ALLOC.current_usage_as_mb())
}

/// Открывает папку (или папку файла) в проводнике ОС.
#[tauri::command]
pub fn show_in_folder(path: String) {
    let p = PathBuf::from(&path);
    let dir = if p.is_dir() {
        p
    } else {
        p.parent().map(|x| x.to_path_buf()).unwrap_or(p)
    };

    #[cfg(target_os = "windows")]
    let _ = Command::new("explorer").arg(&dir).spawn();

    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(&dir).spawn();

    #[cfg(target_os = "linux")]
    let _ = Command::new("xdg-open").arg(&dir).spawn();
}
