# Установка Мурзика

Мурзик собирается из исходников. Для этого нужны **Rust** и **Node.js**, плюс несколько системных пакетов (зависят от ОС). Сборка занимает 5–15 минут при первом запуске.

Итог сборки — папка `dist/mur4ik/` со всем необходимым:

```
dist/mur4ik/
├── mur4ik-app(.exe)     ← ассистент
├── mur4ik-gui(.exe)     ← окно настроек (запускает ассистента)
├── libvosk.*            ← библиотека распознавания речи
├── commands/  sound/  vosk/  rustpotter/  keywords/
```

> Собирайте и запускайте на **одной и той же машине**: часть библиотек (`pv_recorder`, `pv_porcupine`) подхватывается из каталога сборки. Чтобы поставить Мурзика на другой компьютер — повторите сборку на нём.

## Что нужно на любой ОС

| Инструмент | Версия | Где взять |
|---|---|---|
| Rust (cargo) | stable, 1.70+ | https://rustup.rs |
| Node.js + npm | 18 или новее | https://nodejs.org |
| Микрофон и колонки | — | — |
| Интернет | только для установки | для работы Мурзику интернет **не нужен** |

---

## Windows 10 / 11

1. **Visual Studio Build Tools** — https://visualstudio.microsoft.com/visual-cpp-build-tools/ → отметьте компонент «Разработка классических приложений на C++».
2. **Rust** — скачайте `rustup-init.exe` с https://rustup.rs и установите с настройками по умолчанию.
3. **Node.js** (LTS) — https://nodejs.org
4. **WebView2** — есть в Windows 11; на Windows 10 при необходимости установите: https://developer.microsoft.com/microsoft-edge/webview2/
5. Откройте **PowerShell** в папке проекта и выполните:

```powershell
.\scripts\build.ps1
```

Если PowerShell ругается на политику выполнения скриптов, запустите так:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build.ps1
```

6. Запуск: `dist\mur4ik\mur4ik-gui.exe` (окно настроек само запустит ассистента; значок появится в трее).

Библиотеки Vosk для Windows уже лежат в `app\vendor\vosk\windows-x86_64\`, скачивать их не нужно.

**Если линковщик не находит `vosk`:** установите GNU-тулчейн и повторите сборку —
`rustup toolchain install stable-x86_64-pc-windows-gnu`, затем `rustup default stable-x86_64-pc-windows-gnu` (нужен MSYS2/MinGW).

**Автозапуск (по желанию):** `Win + R` → `shell:startup` → положите туда ярлык на `mur4ik-app.exe`.

---

## Linux

Проверено на схеме пакетов Debian/Ubuntu и Fedora. Для окна настроек (Tauri 1.x) нужен **webkit2gtk-4.0**.

### Debian / Ubuntu 22.04 / Linux Mint

```bash
sudo apt update
sudo apt install -y build-essential pkg-config curl wget unzip file \
    libssl-dev libasound2-dev libgtk-3-dev \
    libwebkit2gtk-4.0-dev libayatana-appindicator3-dev librsvg2-dev
# для команд ассистента (по желанию, но рекомендуется):
sudo apt install -y pulseaudio-utils alsa-utils xdotool wmctrl
```

### Fedora

```bash
sudo dnf install -y gcc gcc-c++ make pkgconf-pkg-config curl wget unzip \
    openssl-devel alsa-lib-devel gtk3-devel webkit2gtk4.0-devel \
    libappindicator-gtk3-devel librsvg2-devel
sudo dnf install -y pulseaudio-utils alsa-utils xdotool wmctrl
```

### Arch / Manjaro

```bash
sudo pacman -S --needed base-devel curl wget unzip openssl alsa-lib gtk3 \
    webkit2gtk libayatana-appindicator librsvg pulseaudio-alsa xdotool wmctrl
```

### Сборка и запуск

```bash
# Rust (если ещё нет)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

./scripts/build.sh
./dist/mur4ik/start-mur4ik.sh
```

Скрипт сам скачает библиотеку Vosk для вашей архитектуры (x86_64 или aarch64).

> ⚠️ **Ubuntu 24.04 и новее.** В этих системах нет пакета `libwebkit2gtk-4.0-dev`, нужного окну настроек (Tauri 1.x). Варианты:
> 1. Собрать в контейнере/виртуалке с Ubuntu 22.04 или Debian 12 (там пакет есть).
> 2. Собрать **только ассистента** (он не зависит от WebKit): `cd app && cargo build --release`, а настройки менять прямо в файле `~/.config/com.mur4ik.app/app.db` (см. ниже).
> 3. Перенести окно настроек на Tauri 2 (потребует правок кода в `gui/`).

**Значок в трее на GNOME** появляется только с расширением *AppIndicator and KStatusNotifierItem Support*. На KDE, XFCE, Cinnamon, MATE работает из коробки.

**Звук команд громкости** — через `pactl` (PulseAudio/PipeWire) или `amixer`. **Сворачивание окон и смена раскладки** — через `wmctrl`/`xdotool` (X11; на Wayland могут не работать).

**Автозапуск (по желанию):** создайте `~/.config/autostart/mur4ik.desktop`:

```ini
[Desktop Entry]
Type=Application
Name=Мурзик
Exec=/полный/путь/к/dist/mur4ik/mur4ik-app
```

---

## macOS (10.15+, Intel и Apple Silicon)

1. Инструменты командной строки Xcode:
   ```bash
   xcode-select --install
   ```
2. Rust:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
3. Node.js — https://nodejs.org (или `brew install node`).
4. Сборка и запуск:
   ```bash
   ./scripts/build.sh
   ./dist/mur4ik/start-mur4ik.sh
   ```

Особенности macOS:

- При первом запуске система спросит **доступ к микрофону** — разрешите. Если вы запускаете из Терминала, разрешение нужно выдать самому Терминалу (*Системные настройки → Конфиденциальность → Микрофон*).
- Команды «свернуть окна», «сменить раскладку» используют AppleScript и требуют разрешения *Универсальный доступ* для приложения, из которого запущен Мурзик (например, Терминала). Скриншоты — разрешения *Запись экрана*.
- Если macOS блокирует `libvosk.dylib` («не удаётся проверить разработчика»):
  ```bash
  xattr -dr com.apple.quarantine app/vendor/vosk/macos dist/mur4ik
  ```
- **Значка в строке меню пока нет** (ограничение используемой библиотеки трея). Остановить ассистента можно голосом («выключись»), кнопкой в окне настроек или `Ctrl+C` в Терминале.

---

## Запуск без скриптов (режим разработки)

```bash
# 1) Библиотека Vosk (Linux/macOS; на Windows уже есть)
./scripts/setup-vosk.sh

# 2) Ассистент
cd app
cargo run --release

# 3) Окно настроек (в другом терминале)
cd gui
npm install
MUR4IK_APP_BIN="$(pwd)/../app/target/release/mur4ik-app" npm run tauri dev
```

Если `libvosk` лежит в нестандартном месте, укажите её папку: `VOSK_LIB_DIR=/путь/к/папке cargo build --release`.
Если нужно запустить ассистента из другой папки, укажите, где лежат ресурсы: `MUR4IK_HOME=/путь/к/app`.

---

## Первый запуск и проверка

1. Запустите окно настроек (`mur4ik-gui`) — оно запустит ассистента. Либо запустите `mur4ik-app` напрямую.
2. В **Настройках → Устройства** выберите микрофон и нажмите «Сохранить» (ассистент перезапустится).
3. Скажите **«Мурзик»** — прозвучит отклик. Затем скажите команду, например **«открой браузер»**.
4. Не работает? Откройте лог — кнопка «Открыть папку с логами» в настройках, файл `log.txt`.

### Настройки без окна

Файл `app.db` (JSON) в папке конфигурации (пути — в [README](README.md)). Минимальный пример:

```json
{
  "microphone": -1,
  "voice": "mur4ik-default",
  "wake_word_engine": "Vosk",
  "speech_to_text_engine": "Vosk",
  "api_keys": { "picovoice": "", "openai": "" }
}
```

`microphone: -1` — микрофон по умолчанию; `wake_word_engine` — `Vosk`, `Rustpotter` или `Porcupine`.

## Частые проблемы

| Проблема | Что делать |
|---|---|
| `Библиотека Vosk не найдена` при сборке | Запустите `scripts/setup-vosk.sh` (Linux/macOS) или `scripts/setup-vosk.ps1` (Windows) |
| Ассистент запускается и сразу закрывается | Откройте `log.txt`: чаще всего не найден микрофон или не найдены `commands/`, `vosk/` |
| «Мурзик» не распознаётся | Говорите чётко и без шума; Vosk — самый медленный движок; обучите Rustpotter ([docs/CUSTOMIZE.md](docs/CUSTOMIZE.md)) |
| `libvosk.so: cannot open shared object file` | Запускайте из `dist/mur4ik/` либо добавьте папку с библиотекой в `LD_LIBRARY_PATH` |
| Окно настроек пишет «mur4ik-app не найден» | Положите `mur4ik-app` рядом с `mur4ik-gui` или задайте переменную `MUR4IK_APP_BIN` |
| Команда ничего не делает | В `log.txt` видно, какая программа запускалась; возможно, она не установлена (см. таблицу команд в README) |
