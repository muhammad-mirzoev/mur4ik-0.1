use std::path::Path;
use std::sync::Mutex;

use once_cell::sync::OnceCell;
use rustpotter::{Rustpotter, RustpotterConfig, WavFmt, DetectorConfig, FiltersConfig, ScoreMode, GainNormalizationConfig, BandPassConfig};

use crate::DB;
use crate::config;

// store rustpotter instance
static RUSTPOTTER: OnceCell<Mutex<Rustpotter>> = OnceCell::new();

pub fn init() -> Result<(), ()> {
    let rustpotter_config = config::RUSTPOTTER_DEFAULT_CONFIG;

    // create rustpotter instance
    match Rustpotter::new(&rustpotter_config) {
        Ok(mut rinstance) => {
            // success
            // загружаем ВСЕ модели *.rpw из папки rustpotter/ (обученные на слово «мурзик»)
            // @TODO. Make it configurable via GUI for custom user voice.
            let mut loaded: u32 = 0;

            if let Ok(entries) = std::fs::read_dir(config::RUSTPOTTER_WAKEWORDS_PATH) {
                for entry in entries.flatten() {
                    let path = entry.path();

                    let is_rpw = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("rpw"))
                        .unwrap_or(false);

                    if !is_rpw {
                        continue;
                    }

                    if let Some(path_str) = path.to_str() {
                        match rinstance.add_wakeword_from_file(path_str) {
                            Ok(_) => {
                                info!("Rustpotter wake word loaded: {}", path_str);
                                loaded += 1;
                            }
                            Err(msg) => {
                                warn!("Cannot load wake word file {}: {:?}", path_str, msg);
                            }
                        }
                    }
                }
            }

            if loaded == 0 {
                error!("В папке {} нет ни одной модели *.rpw со словом «мурзик».", config::RUSTPOTTER_WAKEWORDS_PATH);
                error!("Обучите модель (см. docs/CUSTOMIZE.md) или выберите движок Vosk в настройках.");

                return Err(());
            }

            // store
            RUSTPOTTER.set(Mutex::new(rinstance));
        },
        Err(msg) => {
            error!("Rustpotter failed to initialize.\nError details: {}", msg);

            return Err(());
        }
    }

    Ok(())
}

pub fn data_callback(frame_buffer: &[i16]) -> Option<i32> {
    let mut lock = RUSTPOTTER.get().unwrap().lock();
    let rustpotter = lock.as_mut().unwrap();
    let detection = rustpotter.process_i16(&frame_buffer);

    if let Some(detection) = detection {
        if detection.score > config::RUSPOTTER_MIN_SCORE {
            info!("Rustpotter detection info:\n{:?}", detection);

            return Some(0)
        } else {
            info!("Rustpotter detection info:\n{:?}", detection)
        }
    }

    None
}