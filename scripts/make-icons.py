"""Makes the icon of the program from its logo: without the black corners, and with the R alone where the word would be too
small to read. Needs Pillow and NumPy.

Usage: python scripts/make-icons.py
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

ICONS = Path(__file__).resolve().parent.parent / "crates/app/assets/icon"
SMOOTH = 4
# Of the tile in the logo, measured on its bright edge: left, top, right, bottom, and the radius of the corners.
TILE, RADIUS = (0, 17, 1023, 1009), 274
# From here down, the word is only a smudge.
SMALL = 32
# Around the R, and what lies right of its leg: the word.
LETTER = (96, 238, 762, 702)
WORD = [(566, 548), (652, 676), (652, 760), (1024, 760), (1024, 548)]


def rounded(size: tuple[int, int], radius: float) -> Image.Image:
    large = Image.new("L", (size[0] * SMOOTH, size[1] * SMOOTH))
    box = (0, 0, large.width - 1, large.height - 1)
    ImageDraw.Draw(large).rounded_rectangle(box, radius * SMOOTH, fill=255)
    return large.resize(size, Image.LANCZOS)


def cut_out(logo: Image.Image) -> Image.Image:
    tile = logo.crop(TILE).convert("RGBA")
    tile.putalpha(rounded(tile.size, RADIUS))
    side = max(tile.size)
    whole = Image.new("RGBA", (side, side))
    whole.paste(tile, ((side - tile.width) // 2, (side - tile.height) // 2))
    return whole


def ground(logo: Image.Image, side: int) -> Image.Image:
    """The ground of the logo from top to bottom, as it is above and below the letters."""
    pixels = np.asarray(logo, dtype=float)
    rows = np.r_[40:200, 800:990]
    colours = pixels[rows, 480:544].mean(axis=1)
    places = np.linspace(40, 989, side)
    column = np.stack([np.interp(places, rows, colours[:, channel]) for channel in range(3)], axis=1)
    return Image.fromarray(np.repeat(column[:, None], side, axis=1).astype("uint8")).convert("RGBA")


def letter_alone(logo: Image.Image) -> Image.Image:
    # The letter is far brighter than its glow.
    red = np.asarray(logo, dtype=float)[:, :, 0]
    mask = Image.fromarray((np.clip((red - 130) / 70, 0, 1) * 255).astype("uint8"))
    word = Image.new("L", logo.size, 255)
    ImageDraw.Draw(word).polygon(WORD, fill=0)
    mask = ImageChops.multiply(mask, word.filter(ImageFilter.GaussianBlur(1)))
    letter = logo.convert("RGBA")
    letter.putalpha(mask)
    letter = letter.crop(LETTER)
    side, width = 1024, 880
    letter = letter.resize((width, round(letter.height * width / letter.width)), Image.LANCZOS)
    tile = ground(logo, side)
    tile.alpha_composite(letter, ((side - width) // 2, (side - letter.height) // 2))
    tile.putalpha(rounded(tile.size, 230))
    return tile


def main() -> None:
    logo = Image.open(ICONS / "logo.webp").convert("RGB")
    whole, letter = cut_out(logo), letter_alone(logo)
    sizes = [256, 128, 64, 48, 40, 32, 24, 20, 16]
    images = [(letter if size <= SMALL else whole).resize((size, size), Image.LANCZOS) for size in sizes]
    images[0].save(ICONS / "rusty-mic-256.png", optimize=True)
    images[0].save(ICONS / "rusty-mic.ico", sizes=[(size, size) for size in sizes], append_images=images[1:])


if __name__ == "__main__":
    main()
