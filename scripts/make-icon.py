"""Draw the Mandala launcher icon at every Android mipmap density."""

import math
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024
OUT = Path(__file__).resolve().parent.parent / "android" / "res"
DENSITIES = {
    "mdpi": 48,
    "hdpi": 72,
    "xhdpi": 96,
    "xxhdpi": 144,
    "xxxhdpi": 192,
}


def draw_icon() -> Image.Image:
    image = Image.new("RGBA", (SIZE, SIZE), (11, 11, 16, 255))
    draw = ImageDraw.Draw(image)
    center = SIZE / 2

    def ring(radius: int, width: int, color: str) -> None:
        box = [center - radius, center - radius, center + radius, center + radius]
        draw.ellipse(box, outline=color, width=width)

    ring(340, 10, "#3a3226")
    ring(246, 14, "#d8b26a")
    ring(150, 8, "#6b5a3c")
    ring(58, 10, "#d8b26a")

    # Eight small rays, like a quiet mandala.
    for index in range(8):
        angle = math.tau * index / 8
        x = center + math.cos(angle) * 198
        y = center + math.sin(angle) * 198
        draw.ellipse([x - 11, y - 11, x + 11, y + 11], fill="#d8b26a")

    draw.ellipse([center - 26, center - 26, center + 26, center + 26], fill="#0b0b10")
    return image


def main() -> None:
    icon = draw_icon()
    for name, size in DENSITIES.items():
        folder = OUT / f"mipmap-{name}"
        folder.mkdir(parents=True, exist_ok=True)
        icon.resize((size, size), Image.LANCZOS).save(folder / "ic_launcher.png")
        print(f"wrote {folder / 'ic_launcher.png'}")


if __name__ == "__main__":
    main()
