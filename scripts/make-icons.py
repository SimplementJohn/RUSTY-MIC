"""Makes the icon of the program from its logo, without the black corners. Needs Pillow.

Usage: python scripts/make-icons.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

ICONS = Path(__file__).resolve().parent.parent / "crates/app/assets/icon"
SMOOTH = 4
# Of the tile in the logo, measured on its bright edge: left, top, right, bottom, and the radius of the corners.
TILE, RADIUS = (0, 17, 1023, 1009), 274


def cut_out(logo: Image.Image) -> Image.Image:
    tile = logo.crop(TILE).convert("RGBA")
    mask = Image.new("L", (tile.width * SMOOTH, tile.height * SMOOTH))
    box = (0, 0, mask.width - 1, mask.height - 1)
    ImageDraw.Draw(mask).rounded_rectangle(box, RADIUS * SMOOTH, fill=255)
    tile.putalpha(mask.resize(tile.size, Image.LANCZOS))
    side = max(tile.size)
    whole = Image.new("RGBA", (side, side))
    whole.paste(tile, ((side - tile.width) // 2, (side - tile.height) // 2))
    return whole


def main() -> None:
    icon = cut_out(Image.open(ICONS / "logo.webp").convert("RGB"))
    sizes = [256, 128, 64, 48, 40, 32, 24, 20, 16]
    images = [icon.resize((size, size), Image.LANCZOS) for size in sizes]
    images[0].save(ICONS / "rusty-mic-256.png", optimize=True)
    images[0].save(ICONS / "rusty-mic.ico", sizes=[(size, size) for size in sizes], append_images=images[1:])


if __name__ == "__main__":
    main()
