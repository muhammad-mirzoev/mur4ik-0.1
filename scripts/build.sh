#!/usr/bin/env bash
# Сборка Мурзика на Linux и macOS.
# Результат: dist/mur4ik/ (ассистент mur4ik-app + окно настроек mur4ik-gui + все ресурсы).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST="$ROOT/dist/mur4ik"

for tool in cargo node npm; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Не найден '$tool'. Установите Rust (rustup.rs) и Node.js 18+ — см. INSTALL.md"; exit 1; }
done

echo "==> [1/4] Библиотека Vosk"
"$ROOT/scripts/setup-vosk.sh"

echo "==> [2/4] Ассистент (Rust)"
(cd "$ROOT/app" && cargo build --release)

echo "==> [3/4] Окно настроек (Svelte + Tauri)"
(cd "$ROOT/gui" && npm install && npm run build)
(cd "$ROOT/gui/src-tauri" && cargo build --release --features custom-protocol)

echo "==> [4/4] Сборка папки $DIST"
rm -rf "$DIST"
mkdir -p "$DIST"

cp "$ROOT/app/target/release/mur4ik-app" "$DIST/"
cp "$ROOT/gui/src-tauri/target/release/mur4ik-gui" "$DIST/"

# библиотеки Vosk (build.rs уже положил их рядом с бинарником)
for f in "$ROOT"/app/target/release/libvosk*; do
  [ -e "$f" ] && cp "$f" "$DIST/"
done

for d in commands sound vosk rustpotter keywords; do
  cp -R "$ROOT/app/$d" "$DIST/$d"
done

cat > "$DIST/start-mur4ik.sh" <<'RUN'
#!/usr/bin/env bash
# Запуск окна настроек (оно само запускает ассистента). Для запуска только ассистента: ./mur4ik-app
cd "$(dirname "$0")"
exec ./mur4ik-gui
RUN
chmod +x "$DIST/start-mur4ik.sh"

echo
echo "Готово! Запуск:  $DIST/start-mur4ik.sh"
