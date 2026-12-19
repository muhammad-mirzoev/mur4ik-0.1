#!/usr/bin/env bash
# Скачивает библиотеку Vosk (libvosk) для Linux или macOS в app/vendor/vosk/<платформа>/.
# Повторный запуск безопасен: если библиотека уже есть — ничего не делает.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64)  PLATFORM="linux-x86_64";  URL="https://github.com/alphacep/vosk-api/releases/download/v0.3.45/vosk-linux-x86_64-0.3.45.zip" ;;
      aarch64|arm64) PLATFORM="linux-aarch64"; URL="https://github.com/alphacep/vosk-api/releases/download/v0.3.45/vosk-linux-aarch64-0.3.45.zip" ;;
      *) echo "Архитектура $ARCH не поддерживается этим скриптом. Скачайте libvosk вручную и задайте VOSK_LIB_DIR."; exit 1 ;;
    esac
    LIB="libvosk.so" ;;
  Darwin)
    PLATFORM="macos"
    URL="https://github.com/alphacep/vosk-api/releases/download/v0.3.42/vosk-osx-0.3.42.zip"
    LIB="libvosk.dylib" ;;
  *)
    echo "Для Windows используйте scripts/setup-vosk.ps1"; exit 1 ;;
esac

DEST="$ROOT/app/vendor/vosk/$PLATFORM"

if [ -f "$DEST/$LIB" ]; then
  echo "Vosk уже установлен: $DEST/$LIB"
  exit 0
fi

command -v unzip >/dev/null 2>&1 || { echo "Нужна утилита unzip (sudo apt install unzip / brew install unzip)"; exit 1; }

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Скачиваю Vosk: $URL"
if command -v curl >/dev/null 2>&1; then
  curl -L --fail -o "$TMP/vosk.zip" "$URL"
elif command -v wget >/dev/null 2>&1; then
  wget -O "$TMP/vosk.zip" "$URL"
else
  echo "Нужен curl или wget"; exit 1
fi

unzip -q "$TMP/vosk.zip" -d "$TMP/unpacked"
mkdir -p "$DEST"
find "$TMP/unpacked" -name "$LIB" -exec cp {} "$DEST/" \;

if [ ! -f "$DEST/$LIB" ]; then
  echo "Не удалось найти $LIB в архиве"; exit 1
fi

echo "Готово: $DEST/$LIB"
