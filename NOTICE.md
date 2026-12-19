# Авторство и изменения

## Оригинальный проект

**Мурзик (Mur4ik)** основан на проекте **Cactus Voice Assistant**.

- Автор оригинала: Abraham Tugalov
- Репозиторий: https://github.com/Priler/jarvis
- Лицензия оригинала: [Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-nc-sa/4.0/)

## Лицензия Мурзика

Мурзик распространяется на условиях той же лицензии — **CC BY-NC-SA 4.0** (полный текст в [LICENSE.txt](LICENSE.txt)). Это значит:

- **Атрибуция** — при распространении нужно сохранять указание авторства оригинального проекта (этот файл) и отмечать внесённые изменения.
- **Некоммерческое использование** — проект нельзя использовать в коммерческих целях.
- **Share-Alike** — производные работы нужно распространять под той же лицензией.

## Внесённые изменения

Изменения относительно исходного проекта Jarvis:

- брендинг, интерфейс и тексты заменены на «Мурзик / Mur4ik»; новая иконка и логотип;
- активационная фраза «джарвис» → «мурзик»; удалены модели Rustpotter и Porcupine, обученные на слово «Jarvis»;
- команды переписаны с AutoHotkey (только Windows) на кроссплатформенный формат (блоки `windows` / `linux` / `macos`); добавлены PowerShell-скрипты для Windows;
- трей, пути к ресурсам, подключение библиотеки Vosk и сборка переработаны для Windows, Linux и macOS;
- удалена неиспользуемая зависимость `portaudio`;
- бэкенд окна настроек (Tauri) дописан; добавлен локальный канал управления между окном настроек и ассистентом;
- удалены материалы, не относящиеся к Мурзику (постер и графика оригинала, ссылки на каналы оригинального проекта).

## Сторонние компоненты

| Компонент | Лицензия |
|---|---|
| [Vosk](https://github.com/alphacep/vosk-api) и русская модель `vosk-model-small-ru` | Apache 2.0 |
| [Tauri](https://tauri.app/) | MIT / Apache 2.0 |
| [Svelte](https://svelte.dev/), [Vite](https://vitejs.dev/), [SvelteUI](https://svelteui.org/) | MIT |
| [Rustpotter](https://github.com/GiviMAD/rustpotter), [Kira](https://github.com/tesselode/kira), [rodio](https://github.com/RustAudio/rodio), [tray-icon](https://github.com/tauri-apps/tray-icon) | см. лицензии крейтов |
| [Picovoice Porcupine / PvRecorder](https://github.com/Picovoice) | Apache 2.0 (Porcupine требует личный API-ключ) |
| Анимация «орба» основана на [Iron-Man-Arc-Reactor-Pure-CSS](https://github.com/rembertdesigns/Iron-Man-Arc-Reactor-Pure-CSS) и [этом примере CodePen](https://codepen.io/FlyingEmu/pen/DZNqEj) | см. источники |

## Звуковые файлы

Каталог `app/sound/` содержит голосовые реплики, унаследованные от оригинального проекта. Права на эти записи принадлежат их правообладателям. Для собственного публичного релиза рекомендуется заменить их собственными записями (см. [docs/CUSTOMIZE.md](docs/CUSTOMIZE.md)).
