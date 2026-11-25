"""Render one Vivid vector master to the Dock and application sizes on macOS.

Run from the checkout after building vivid-cli. Requires Python 3 with Pillow.
"""
import argparse
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from PIL import Image, ImageDraw


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("concept", choices=("a", "b", "c", "ribbon-paper", "ribbon-signal", "ribbon-v"))
    parser.add_argument("--cli", type=Path, default=Path("target/release/vivid-cli"))
    parser.add_argument("--out", type=Path, required=True)
    options = parser.parse_args()
    stem = options.concept if options.concept.startswith("ribbon-") else f"concept-{options.concept}"
    master = Path(__file__).resolve().parents[2] / "assets/vivid" / f"{stem}.svg"
    options.out.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory() as work:
        rendered = Path(work) / "master.png"
        subprocess.run([options.cli, "--safe-mode", "convert", master, rendered], check=True)
        with Image.open(rendered) as pixels:
            art = pixels.convert("RGBA")
        # The renderer composites the SVG over a white artboard. Only the exterior
        # touches the image corners. Interior paper-coloured paths remain opaque.
        for x in (0, art.width - 1):
            for y in (0, art.height - 1):
                if art.getpixel((x, y))[3] and min(art.getpixel((x, y))[:3]) > 245:
                    ImageDraw.floodfill(art, (x, y), (0, 0, 0, 0), thresh=30)
        iconset = Path(work) / "Vivid.iconset"
        iconset.mkdir()
        for points in (16, 32, 128, 256, 512):
            for scale in (1, 2):
                size = points * scale
                image = art.resize((size, size), Image.Resampling.LANCZOS)
                suffix = "@2x" if scale == 2 else ""
                image.save(iconset / f"icon_{points}x{points}{suffix}.png")
                if scale == 1 and points in (128, 512):
                    image.save(options.out / f"icon-{points}.png")
        subprocess.run(["iconutil", "-c", "icns", iconset, "-o", options.out / "Vivid.icns"], check=True)


if __name__ == "__main__":
    main()
