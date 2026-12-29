"""Draws the icon of the program: a microphone on rust. Needs Pillow.

Usage: python scripts/make-icons.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

ICONS = Path(__file__).resolve().parent.parent / "crates/app/assets/icon"
SIDE = 1024
TOP, BOTTOM = (238, 128, 72), (168, 62, 26)
WHITE = (255, 247, 241)


def draw() -> Image.Image:
    ground = Image.new("RGB", (SIDE, SIDE))
    lines = ImageDraw.Draw(ground)
    for y in range(SIDE):
        share = y / SIDE
        lines.line((0, y, SIDE, y), fill=tuple(round(a + (b - a) * share) for a, b in zip(TOP, BOTTOM)))
    mask = Image.new("L", (SIDE, SIDE))
    ImageDraw.Draw(mask).rounded_rectangle((32, 32, 992, 992), 220, fill=255)
    ground.putalpha(mask)
    pen = ImageDraw.Draw(ground)
    pen.rounded_rectangle((382, 180, 642, 610), 130, fill=WHITE)
    pen.arc((272, 300, 752, 740), 0, 180, fill=WHITE, width=68)
    pen.rounded_rectangle((478, 700, 546, 850), 20, fill=WHITE)
    pen.rounded_rectangle((352, 800, 672, 868), 34, fill=WHITE)
    return ground


def main() -> None:
    icon = draw()
    sizes = [256, 128, 64, 48, 40, 32, 24, 20, 16]
    images = [icon.resize((size, size), Image.LANCZOS) for size in sizes]
    images[0].save(ICONS / "rusty-mic-256.png", optimize=True)
    images[0].save(ICONS / "rusty-mic.ico", sizes=[(size, size) for size in sizes], append_images=images[1:])


if __name__ == "__main__":
    main()
