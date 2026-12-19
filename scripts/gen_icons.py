#!/usr/bin/env python3
"""Генерация иконок Мурзика (кошачья мордочка) для всех платформ.

Запуск (нужен только Pillow:  pip install pillow):
    python scripts/gen_icons.py

Хотите свою иконку? Положите квадратный PNG 1024x1024 в gui/src-tauri/app-icon.png
и запустите:  python scripts/gen_icons.py --from-file gui/src-tauri/app-icon.png
"""
import math
import os
import sys

from PIL import Image, ImageDraw

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
SS = 4  # суперсэмплинг для гладких краёв

ORANGE = (255, 140, 56, 255)
ORANGE_DARK = (214, 98, 24, 255)
CREAM = (255, 232, 200, 255)
INK = (40, 28, 24, 255)
PINK = (255, 150, 160, 255)
GREEN = (140, 200, 50, 255)


def draw_cat(size: int, background: bool) -> Image.Image:
    s = size * SS
    im = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)

    def p(x, y):  # координаты в долях от размера
        return (x * s, y * s)

    if background:
        d.rounded_rectangle([0, 0, s - 1, s - 1], radius=int(s * 0.22), fill=(30, 36, 48, 255))
        d.ellipse([s * 0.06, s * 0.06, s * 0.94, s * 0.94], fill=(24, 123, 123, 255))

    # уши
    for sign in (-1, 1):
        cx = 0.5 + sign * 0.27
        d.polygon([p(cx - sign * 0.18, 0.34), p(cx + sign * 0.02, 0.10), p(cx + sign * 0.14, 0.42)], fill=ORANGE_DARK)
        d.polygon([p(cx - sign * 0.11, 0.35), p(cx + sign * 0.01, 0.18), p(cx + sign * 0.08, 0.39)], fill=PINK)

    # голова
    d.ellipse([s * 0.17, s * 0.27, s * 0.83, s * 0.85], fill=ORANGE)

    # полоски на лбу
    for dx in (-0.08, 0.0, 0.08):
        d.rounded_rectangle([s * (0.5 + dx - 0.012), s * 0.29, s * (0.5 + dx + 0.012), s * (0.29 + (0.10 if dx == 0 else 0.07))],
                            radius=int(s * 0.01), fill=ORANGE_DARK)

    # мордочка
    d.ellipse([s * 0.33, s * 0.55, s * 0.67, s * 0.82], fill=CREAM)

    # глаза
    for sign in (-1, 1):
        cx = 0.5 + sign * 0.145
        d.ellipse([s * (cx - 0.065), s * 0.44, s * (cx + 0.065), s * 0.56], fill=GREEN)
        d.ellipse([s * (cx - 0.02), s * 0.455, s * (cx + 0.02), s * 0.545], fill=INK)
        d.ellipse([s * (cx - 0.035), s * 0.462, s * (cx - 0.01), s * 0.488], fill=(255, 255, 255, 255))

    # нос и рот
    d.polygon([p(0.46, 0.60), p(0.54, 0.60), p(0.5, 0.65)], fill=PINK)
    d.line([p(0.5, 0.65), p(0.5, 0.69)], fill=INK, width=int(s * 0.012))
    d.arc([s * 0.42, s * 0.65, s * 0.5, s * 0.73], 0, 160, fill=INK, width=int(s * 0.012))
    d.arc([s * 0.5, s * 0.65, s * 0.58, s * 0.73], 20, 180, fill=INK, width=int(s * 0.012))

    # усы
    for sign in (-1, 1):
        for dy in (-0.02, 0.02):
            d.line([p(0.5 + sign * 0.17, 0.66 + dy), p(0.5 + sign * 0.36, 0.63 + dy * 2.2)], fill=INK, width=int(s * 0.008))

    return im.resize((size, size), Image.LANCZOS)


def build(master: Image.Image):
    def save(img, *parts):
        path = os.path.join(ROOT, *parts)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        img.save(path)

    def sized(n):
        return master.resize((n, n), Image.LANCZOS)

    for base in ("app/icons", "gui/src-tauri/icons"):
        save(sized(32), base, "32x32.png")
        save(sized(128), base, "128x128.png")
        save(sized(256), base, "128x128@2x.png")
        save(sized(512), base, "icon.png")
        for n in (30, 44, 71, 89, 107, 142, 150, 284, 310):
            save(sized(n), base, f"Square{n}x{n}Logo.png")
        save(sized(50), base, "StoreLogo.png")
        master.save(os.path.join(ROOT, base, "icon.ico"), sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
        master.save(os.path.join(ROOT, base, "icon.icns"))

    save(master, "gui/src-tauri", "app-icon.png")

    # логотип в шапке интерфейса: без фона, чуть выше обычного
    logo = draw_cat(412, background=False).resize((200, 200), Image.LANCZOS)
    save(logo, "gui/public/media", "header-logo.png")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--from-file":
        master = Image.open(sys.argv[2]).convert("RGBA").resize((1024, 1024), Image.LANCZOS)
    else:
        master = draw_cat(1024, background=True)
    build(master)
    print("Иконки созданы.")
