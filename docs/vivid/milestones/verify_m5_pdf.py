"""Check a bleed PDF exported from the original M4 clipped-panel fixture.

Requires Poppler's pdftoppm, Pillow and pypdf. Run with PDF filename and mm.
"""
import argparse
import math
import subprocess
import tempfile
from pathlib import Path

from PIL import Image
from pypdf import PdfReader


def verify(filename, mm):
    pages = PdfReader(filename).pages
    assert len(pages) == 1 and list(pages[0].mediabox) == [0, 0, 180, 108]
    operators = [op for _, op in pages[0].get_contents().operations]
    assert any(op in (b"W", b"W*") for op in operators), "Missing vector clip"
    assert sum(op in (b"f", b"f*") for op in operators) == 3, "Expected three printed paths"
    assert not set(operators) & {b"Do", b"INLINE IMAGE", b"S", b"s"}, "Unexpected image or stroke"

    pixels_per_pt = 10
    with tempfile.TemporaryDirectory() as tmp:
        prefix = Path(tmp) / "print"
        subprocess.run(["pdftoppm", "-r", "720", "-png", "-singlefile", filename, prefix], check=True)
        with Image.open(prefix.with_suffix(".png")) as img:
            image = img.convert("RGB")

    def colour(x, y):
        return image.getpixel((int(x * pixels_per_pt), int(y * pixels_per_pt)))

    def ink(x, y):
        return min(colour(x, y)) < 235

    def reach(dx, dy, base_y):
        # Search along a ray from the trim to the last printed pixel.
        lo, hi = 0.0, 16.0
        assert ink(132, base_y) and not ink(132 + dx * hi, base_y + dy * hi)
        for _ in range(16):
            mid = (lo + hi) / 2
            if ink(132 + dx * mid, base_y + dy * mid):
                lo = mid
            else:
                hi = mid
        return (hi + lo) / 2

    requested = mm * 72 / 25.4
    straight = reach(1, 0, 70)
    diagonal = math.sqrt(0.5)
    corner = reach(diagonal, -diagonal, 18)
    for measured in (straight, corner):
        assert abs(measured - requested) < 0.22, (measured, requested)

    # Sample both stripes along their original slope across the unprinted trim line.
    # Measuring relative to the same stripe inside avoids assuming a display profile.
    sample_x = 132 + requested * 0.7
    samples = []
    for intercept in (65, 77):
        inside = colour(128, intercept - 0.2 * 128)
        outside = colour(sample_x, intercept - 0.2 * sample_x)
        assert inside == outside and min(outside) < 150, (inside, outside)
        samples.append(outside)
    assert samples[0] != samples[1]
    print(f"{mm:g} mm requested, measured {straight * 25.4 / 72:.3f} mm at the straight edge "
          f"and {corner * 25.4 / 72:.3f} mm at the rounded corner. Both stripes continue through trim.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pdf", type=Path)
    parser.add_argument("mm", type=float)
    args = parser.parse_args()
    verify(args.pdf, args.mm)
