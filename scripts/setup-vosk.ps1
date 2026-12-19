# Скачивает библиотеку Vosk для Windows в app\vendor\vosk\windows-x86_64\.
# Обычно НЕ нужен: нужные DLL уже лежат в репозитории. Используйте, если файлы повреждены или удалены.
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$Dest = Join-Path $Root "app\vendor\vosk\windows-x86_64"
$Url  = "https://github.com/alphacep/vosk-api/releases/download/v0.3.45/vosk-win64-0.3.45.zip"

if (Test-Path (Join-Path $Dest "libvosk.dll")) {
    Write-Host "Vosk уже установлен: $Dest"
    exit 0
}

$Tmp = Join-Path $env:TEMP ("mur4ik-vosk-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $Tmp | Out-Null

try {
    Write-Host "Скачиваю Vosk: $Url"
    Invoke-WebRequest -Uri $Url -OutFile (Join-Path $Tmp "vosk.zip")
    Expand-Archive -Path (Join-Path $Tmp "vosk.zip") -DestinationPath (Join-Path $Tmp "unpacked")

    New-Item -ItemType Directory -Force -Path $Dest | Out-Null
    Get-ChildItem -Path (Join-Path $Tmp "unpacked") -Recurse -Include *.dll, *.lib |
        Copy-Item -Destination $Dest -Force

    Write-Host "Готово: $Dest"
}
finally {
    Remove-Item -Recurse -Force $Tmp -ErrorAction SilentlyContinue
}
