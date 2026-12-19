use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug)]
pub struct AssistantCommand {
    pub path: PathBuf,
    pub commands: CommandsList,
}

#[derive(Deserialize, Debug)]
pub struct CommandsList {
    pub list: Vec<Config>,
}

#[derive(Deserialize, Debug)]
pub struct Config {
    pub command: ConfigCommandSection,

    pub voice: ConfigVoiceSection,

    pub phrases: Vec<String>,
}

/// Запуск внешней программы для конкретной ОС.
#[derive(Deserialize, Debug, Clone, Default)]
pub struct CliSpec {
    #[serde(default)]
    pub cli_cmd: String,

    #[serde(default)]
    pub cli_args: Vec<String>,
}

#[derive(Deserialize, Debug)]
pub struct ConfigCommandSection {
    /// voice | cli | exe | restart | terminate | stop_chaining
    /// (ahk — устаревший синоним exe, оставлен для совместимости)
    pub action: String,

    // --- action: exe ---
    #[serde(default)]
    pub exe_path: String,

    #[serde(default)]
    pub exe_args: Vec<String>,

    // --- action: cli ---
    // «общий» вариант для всех ОС (если отдельный блок ОС не задан)
    #[serde(default)]
    pub cli_cmd: String,

    #[serde(default)]
    pub cli_args: Vec<String>,

    // варианты под конкретную ОС (имеют приоритет над общим)
    #[serde(default)]
    pub windows: Option<CliSpec>,

    #[serde(default)]
    pub linux: Option<CliSpec>,

    #[serde(default)]
    pub macos: Option<CliSpec>,
}

impl ConfigCommandSection {
    /// Возвращает команду для текущей ОС (или None, если для неё команда не задана).
    pub fn cli_for_current_os(&self) -> Option<CliSpec> {
        let os_spec = if cfg!(target_os = "windows") {
            self.windows.as_ref()
        } else if cfg!(target_os = "macos") {
            self.macos.as_ref()
        } else {
            self.linux.as_ref()
        };

        if let Some(spec) = os_spec {
            if !spec.cli_cmd.trim().is_empty() {
                return Some(spec.clone());
            }
        }

        if !self.cli_cmd.trim().is_empty() {
            return Some(CliSpec {
                cli_cmd: self.cli_cmd.clone(),
                cli_args: self.cli_args.clone(),
            });
        }

        None
    }
}

#[derive(Deserialize, Debug)]
pub struct ConfigVoiceSection {

    #[serde(default)]
    pub sounds: Vec<String>,
}
