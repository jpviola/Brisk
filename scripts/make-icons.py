"""Draws the Speed-B icon PNGs used for Brisk's window icons.

Same geometry as ui/shared/logo.ts (a 32-unit grid): a Brisk Teal rounded square, a white
lowercase b, and below 32 px no notch. Run from the repo root: python scripts/make-icons.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

TEAL = (0x0F, 0xA3, 0x8A, 255)
WHITE = (255, 255, 255, 255)
SIZES = [16, 24, 32, 48, 64]
SUPERSAMPLE = 16
OUT = Path("crates/brisk/assets/icon")


def draw(size: int) -> Image.Image:
    s = size * SUPERSAMPLE / 32  # pixels per grid unit, supersampled
    img = Image.new("RGBA", (size * SUPERSAMPLE,) * 2, (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([0, 0, 32 * s - 1, 32 * s - 1], radius=8 * s, fill=TEAL)
    # Stem.
    d.rectangle([9 * s, 6 * s, 13 * s, 25 * s], fill=WHITE)
    # Bowl: a ring centred at (16.5, 19), outer radius 6.5, inner 3.
    cx, cy = 16.5 * s, 19 * s
    d.ellipse([cx - 6.5 * s, cy - 6.5 * s, cx + 6.5 * s, cy + 6.5 * s], fill=WHITE)
    d.ellipse([cx - 3 * s, cy - 3 * s, cx + 3 * s, cy + 3 * s], fill=TEAL)
    if size >= 32:
        notch = [(22.4, 11.9), (23.6, 13.1), (18.6, 18.1), (17.4, 16.9)]
        d.polygon([(x * s, y * s) for x, y in notch], fill=TEAL)
    return img.resize((size, size), Image.LANCZOS)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for size in SIZES:
        draw(size).save(OUT / f"brisk-{size}.png", optimize=True)
        print(f"wrote {OUT / f'brisk-{size}.png'}")


if __name__ == "__main__":
    main()
