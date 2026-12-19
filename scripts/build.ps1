# Сборка Мурзика на Windows (PowerShell).
# Результат: dist\mur4ik\ (ассистент mur4ik-app.exe + окно настроек mur4ik-gui.exe + все ресурсы).
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$Dist = Join-Path $Root "dist\mur4ik"

foreach ($tool in @("cargo", "node", "npm")) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        Write-Error "Не найден '$tool'. Установите Rust (rustup.rs) и Node.js 18+ — см. INSTALL.md"
    }
}

function Run-Step($dir, [scriptblock]$block) {
    Push-Location $dir
    try { & $block; if ($LASTEXITCODE -ne 0) { throw "Команда завершилась с ошибкой ($LASTEXITCODE)" } }
    finally { Pop-Location }
}

Write-Host "==> [1/4] Библиотека Vosk"
& (Join-Path $Root "scripts\setup-vosk.ps1")

Write-Host "==> [2/4] Ассистент (Rust)"
Run-Step (Join-Path $Root "app") { cargo build --release }

Write-Host "==> [3/4] Окно настроек (Svelte + Tauri)"
Run-Step (Join-Path $Root "gui") { npm install }
Run-Step (Join-Path $Root "gui") { npm run build }
Run-Step (Join-Path $Root "gui\src-tauri") { cargo build --release --features custom-protocol }

Write-Host "==> [4/4] Сборка папки $Dist"
if (Test-Path $Dist) { Remove-Item -Recurse -Force $Dist }
New-Item -ItemType Directory -Path $Dist | Out-Null

Copy-Item (Join-Path $Root "app\target\release\mur4ik-app.exe") $Dist
Copy-Item (Join-Path $Root "gui\src-tauri\target\release\mur4ik-gui.exe") $Dist

# библиотеки Vosk (build.rs уже положил их рядом с бинарником)
Get-ChildItem (Join-Path $Root "app\target\release") -Filter *.dll | Copy-Item -Destination $Dist

foreach ($d in @("commands", "sound", "vosk", "rustpotter", "keywords")) {
    Copy-Item (Join-Path $Root "app\$d") (Join-Path $Dist $d) -Recurse
}

Write-Host ""
Write-Host "Готово! Запуск: $Dist\mur4ik-gui.exe"
