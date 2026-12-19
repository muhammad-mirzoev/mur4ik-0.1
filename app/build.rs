// Сборочный скрипт Мурзика.
//
// Делает три вещи, чтобы проект собирался и запускался одинаково на Windows, Linux и macOS:
//  1. Подсказывает линковщику, где лежит библиотека Vosk (libvosk).
//  2. Прописывает rpath (Linux/macOS), чтобы бинарник находил libvosk рядом с собой.
//  3. Копирует библиотеки Vosk в папку с готовым бинарником (target/debug или target/release).
//
// Библиотеки ищутся в app/vendor/vosk/<платформа>/ либо в папке из переменной VOSK_LIB_DIR.
// Для Linux/macOS их скачивает scripts/setup-vosk.sh, для Windows они уже лежат в репозитории.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn platform_dir(os: &str, arch: &str) -> String {
    match os {
        "windows" => "windows-x86_64".to_string(),
        "macos" => "macos".to_string(), // универсальный libvosk.dylib (Intel + Apple Silicon)
        _ => format!("{}-{}", os, arch), // linux-x86_64, linux-aarch64 ...
    }
}

fn is_runtime_lib(path: &Path) -> bool {
    let name = match path.file_name().and_then(|n| n.to_str()) {
        Some(n) => n.to_lowercase(),
        None => return false,
    };
    name.ends_with(".dll") || name.ends_with(".dylib") || name.ends_with(".so") || name.contains(".so.")
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=vendor/vosk");
    println!("cargo:rerun-if-env-changed=VOSK_LIB_DIR");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();

    let lib_dir = match env::var("VOSK_LIB_DIR") {
        Ok(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
        _ => manifest_dir
            .join("vendor")
            .join("vosk")
            .join(platform_dir(&target_os, &target_arch)),
    };

    if !lib_dir.is_dir() {
        println!(
            "cargo:warning=Библиотека Vosk не найдена: {}. Запустите scripts/setup-vosk.sh (Linux/macOS) \
             или scripts/setup-vosk.ps1 (Windows), либо задайте переменную VOSK_LIB_DIR.",
            lib_dir.display()
        );
        return;
    }

    // 1. где искать libvosk при линковке
    println!("cargo:rustc-link-search=native={}", lib_dir.display());

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    // MSVC ищет vosk.lib, а в архиве Vosk лежит libvosk.lib — делаем копию под нужным именем
    if target_os == "windows" {
        let src = lib_dir.join("libvosk.lib");
        if src.exists() {
            let _ = fs::copy(&src, out_dir.join("vosk.lib"));
            println!("cargo:rustc-link-search=native={}", out_dir.display());
        }
    }

    // 2. rpath: бинарник ищет libvosk рядом с собой
    match target_os.as_str() {
        "linux" => {
            println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
            println!("cargo:rustc-link-arg-bins=-Wl,-rpath,{}", lib_dir.display());
        }
        "macos" => {
            println!("cargo:rustc-link-arg-bins=-Wl,-rpath,@executable_path");
            println!("cargo:rustc-link-arg-bins=-Wl,-rpath,{}", lib_dir.display());
        }
        _ => {}
    }

    // 3. копируем рантайм-библиотеки рядом с бинарником
    // OUT_DIR = target/<profile>/build/<pkg>/out  =>  target/<profile> это 3-й предок
    if let Some(profile_dir) = out_dir.ancestors().nth(3) {
        if let Ok(entries) = fs::read_dir(&lib_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() && is_runtime_lib(&path) {
                    if let Some(name) = path.file_name() {
                        let _ = fs::copy(&path, profile_dir.join(name));
                    }
                }
            }
        }
    }
}
