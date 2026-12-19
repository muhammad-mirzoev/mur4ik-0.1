use rand::seq::SliceRandom;
use seqdiff::ratio;
use serde_yaml;
use std::path::Path;
use std::{fs, fs::File};

use core::time::Duration;
use std::path::PathBuf;
use std::process::Command;

mod structs;
pub use structs::*;

use crate::{config, audio};

// @TODO. Allow commands both in yaml and json format.
pub fn parse_commands() -> Result<Vec<AssistantCommand>, String> {
    // collect commands
    let mut commands: Vec<AssistantCommand> = vec![];

    // read commands directories first
    if let Ok(cpaths) = fs::read_dir(config::COMMANDS_PATH) {
        for cpath in cpaths {
            // validate this command, check if required files exists
            let _cpath = cpath.unwrap().path();
            let cc_file = Path::new(&_cpath).join("command.yaml");

            if cc_file.exists() {
                // try parse config files
                let cc_reader = std::fs::File::open(&cc_file).unwrap();
                let cc_yaml: CommandsList;

                // try parse command.yaml
                match serde_yaml::from_reader::<File, CommandsList>(cc_reader) {
                    Ok(parse_result) => {
                        cc_yaml = parse_result;
                    },
                    Err(msg) => {
                        warn!("Can't parse {}, skipping ...\nCommand parse error is: {:?}", &cc_file.display(), msg);
                        continue;
                    }
                }
                // everything seems to be Ok
                commands.push(AssistantCommand {
                    path: _cpath,
                    commands: cc_yaml,
                });
            }
        }

        if commands.len() > 0 {
            Ok(commands)
        } else {
            error!("No commands were found");
            Err("No commands were found".into())
        }
    } else {
        error!("Error reading commands directory");
        return Err("Error reading commands directory".into());
    }
}

// @TODO. NLU or smthng else is required, in order to infer commands with highest accuracy possible.
pub fn fetch_command<'a>(
    phrase: &str,
    commands: &'a Vec<AssistantCommand>,
) -> Option<(&'a PathBuf, &'a Config)> {
    // result scmd
    let mut result_scmd: Option<(&PathBuf, &Config)> = None;
    let mut current_max_ratio = config::CMD_RATIO_THRESHOLD;

    // convert fetch phrase to sequence
    let fetch_phrase_chars = phrase.chars().collect::<Vec<_>>();

    // list all the commands
    for cmd in commands {
        // list all subcommands
        for scmd in &cmd.commands.list {
            // list all phrases in command
            for cmd_phrase in &scmd.phrases {
                // convert cmd phrase to sequence
                let cmd_phrase_chars = cmd_phrase.chars().collect::<Vec<_>>();

                // compare fetch phrase with cmd phrase
                let ratio = ratio(&fetch_phrase_chars, &cmd_phrase_chars);

                // return, if it fits the given threshold
                if ratio >= current_max_ratio {
                    result_scmd = Some((&cmd.path, &scmd));
                    current_max_ratio = ratio;
                    // println!("Ratio is: {}", ratio);
                    // return Some((&cmd.path, &scmd))
                }
            }
        }
    }

    if let Some((cmd_path, scmd)) = result_scmd {
        println!("Ratio is: {}", current_max_ratio);
        info!("CMD is: {cmd_path:?}, SCMD is: {scmd:?}, Ratio is: {}", current_max_ratio);
        Some((&cmd_path, &scmd))
    } else {
        None
    }
}

/// Запускает внешнюю программу и не блокирует ассистента (дочерний процесс дожидается в отдельном потоке,
/// чтобы не оставлять «зомби» на Linux/macOS).
fn spawn_detached(cmd: &str, args: &[String]) -> std::io::Result<()> {
    info!("Spawning: {} {:?}", cmd, args);

    let mut command = Command::new(cmd);
    command.args(args);

    // на Windows не показываем мигающее консольное окно
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });

    Ok(())
}

/// Подставляет {dir} (папка команды) в строку.
fn expand_placeholders(value: &str, cmd_dir: &Path) -> String {
    value.replace("{dir}", &cmd_dir.to_string_lossy())
}

pub fn execute_exe(exe: &str, args: &Vec<String>) -> std::io::Result<()> {
    spawn_detached(exe, args)
}

pub fn execute_cli(cmd: &str, args: &Vec<String>, cmd_dir: &Path) -> std::io::Result<()> {
    let cmd = expand_placeholders(cmd, cmd_dir);
    let args: Vec<String> = args.iter().map(|a| expand_placeholders(a, cmd_dir)).collect();

    spawn_detached(&cmd, &args)
}

fn play_random_sound(cmd_config: &Config, sounds_directory: &Path) {
    if let Some(sound) = cmd_config.voice.sounds.choose(&mut rand::thread_rng()) {
        audio::play_sound(&sounds_directory.join(format!("{}.wav", sound)));
    }
}

pub fn execute_command(
    cmd_path: &PathBuf,
    cmd_config: &Config,
) -> Result<bool, String> {
    let sounds_directory = audio::get_sound_directory()
        .ok_or_else(|| String::from("Sound directory not found (папка sound/ не найдена)"))?;

    match cmd_config.command.action.as_str() {
        "voice" => {
            // VOICE command type
            play_random_sound(cmd_config, &sounds_directory);

            Ok(true)
        }
        "exe" | "ahk" => {
            // EXE command type: запуск собственной программы/скрипта из папки команды
            let exe_path_absolute = Path::new(&cmd_config.command.exe_path);
            let exe_path_local = Path::new(&cmd_path).join(&cmd_config.command.exe_path);

            let exe = if exe_path_absolute.is_absolute() && exe_path_absolute.exists() {
                exe_path_absolute.to_path_buf()
            } else {
                exe_path_local
            };

            match execute_exe(&exe.to_string_lossy(), &cmd_config.command.exe_args) {
                Ok(_) => {
                    play_random_sound(cmd_config, &sounds_directory);

                    Ok(true)
                }
                Err(msg) => {
                    error!("EXE process spawn error ({})", msg);
                    Err(format!("EXE process spawn error ({})", msg))
                }
            }
        }
        "cli" => {
            // CLI command type (кроссплатформенный: отдельные блоки windows/linux/macos)
            let spec = match cmd_config.command.cli_for_current_os() {
                Some(spec) => spec,
                None => {
                    warn!("Эта команда не поддерживается на текущей ОС ({}).", std::env::consts::OS);
                    return Err(format!("Command is not available on {}", std::env::consts::OS));
                }
            };

            match execute_cli(&spec.cli_cmd, &spec.cli_args, cmd_path) {
                Ok(_) => {
                    play_random_sound(cmd_config, &sounds_directory);

                    Ok(true)
                }
                Err(msg) => {
                    error!("CLI command error ({}) — is `{}` installed?", msg, spec.cli_cmd);
                    Err(format!("Shell command error ({})", msg))
                }
            }
        }
        "restart" => {
            // RESTART command type: запускаем новую копию ассистента и закрываем текущую
            play_random_sound(cmd_config, &sounds_directory);
            std::thread::sleep(Duration::from_millis(1500));

            match std::env::current_exe() {
                Ok(exe) => match Command::new(exe).spawn() {
                    Ok(_) => std::process::exit(0),
                    Err(msg) => {
                        error!("Restart failed ({})", msg);
                        Err(format!("Restart failed ({})", msg))
                    }
                },
                Err(msg) => {
                    error!("Cannot infer current executable ({})", msg);
                    Err(format!("Cannot infer current executable ({})", msg))
                }
            }
        }
        "terminate" => {
            // TERMINATE command type
            play_random_sound(cmd_config, &sounds_directory);

            std::thread::sleep(Duration::from_secs(2));
            std::process::exit(0);
        }
        "stop_chaining" => {
            // STOP_CHAINING command type
            play_random_sound(cmd_config, &sounds_directory);

            Ok(false)
        }
        _ => {
            error!("Command type unknown");
            Err("Command type unknown".into())
        },
    }
}

pub fn list(from: &[AssistantCommand]) -> Vec<String> {
    let mut out: Vec<String> = vec![];

    for x in from.iter() {
        out.push(String::from(x.path.to_str().unwrap()));
        // out.append()
    }

    out
}