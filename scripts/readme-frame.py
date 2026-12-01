"""Frames the pictures Keel draws of its window as macOS frames a window:
rounded corners, a thin edge, the three buttons at the top left, and room
around for the edge, on a transparent ground. Then the README's size.

    python3 scripts/readme-frame.py <from> <to> <name>...

Each <from>/<name>.png (the window at 2x) becomes <to>/<name>.png. A name
that is not there is left out.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw

MARGIN = 16  # at 2x: 8 points around the window
RADIUS = 24  # at 2x: macOS's 12 points
WIDTH = 1674  # the README's pictures, 1456 points at 1.15


def framed(window: Image.Image) -> Image.Image:
    window = window.convert("RGBA")
    width, height = window.size
    canvas = Image.new("RGBA", (width + 2 * MARGIN, height + 2 * MARGIN), (0, 0, 0, 0))
    mask = Image.new("L", window.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, width - 1, height - 1), radius=RADIUS, fill=255
    )
    canvas.paste(window, (MARGIN, MARGIN), mask)
    draw = ImageDraw.Draw(canvas)
    # The edge: light on a dark window, dark on a light one.
    corner = window.getpixel((width // 2, 6))
    dark = sum(corner[:3]) / 3 < 128
    edge = (255, 255, 255, 46) if dark else (0, 0, 0, 56)
    draw.rounded_rectangle(
        (MARGIN, MARGIN, MARGIN + width - 1, MARGIN + height - 1),
        radius=RADIUS,
        outline=edge,
        width=2,
    )
    # The three buttons, where macOS puts them for Keel: their centres at
    # (25, 26) points and every 20 after, 12 points across (look.rs,
    # traffic_lights, in the floating style).
    for index, (fill, ring) in enumerate(
        [
            ((255, 95, 87), (224, 68, 62)),
            ((254, 188, 46), (222, 161, 35)),
            ((40, 200, 64), (29, 173, 43)),
        ]
    ):
        x = MARGIN + 50 + index * 40
        y = MARGIN + 52
        draw.ellipse(
            (x - 12, y - 12, x + 12, y + 12),
            fill=fill + (255,),
            outline=ring + (255,),
            width=1,
        )
    return canvas


def main() -> None:
    source, target = Path(sys.argv[1]), Path(sys.argv[2])
    target.mkdir(parents=True, exist_ok=True)
    for name in sys.argv[3:]:
        picture = source / f"{name}.png"
        if not picture.is_file():
            print(f"readme-frame: no {picture}", file=sys.stderr)
            continue
        out = framed(Image.open(picture))
        height = round(out.height * WIDTH / out.width)
        out.resize((WIDTH, height), Image.LANCZOS).save(target / f"{name}.png")


if __name__ == "__main__":
    main()
