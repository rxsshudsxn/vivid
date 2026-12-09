"""Independently measure every reported print-envelope clearance (stdin: nest.inspect JSON)."""
import json
import math
import sys


def verify(report):
    stock = report["settings"]["stock"]
    mm = 25.4 / 72
    copies = report["placements"]
    assert report["placed"] == len(copies)
    assert stock["quantity"] == len(copies) + report["unplaced"]
    assert [c["copy"] for c in copies] == list(range(1, len(copies) + 1))
    source = report["sourceBounds"]
    edge = math.inf
    gap = math.inf
    # Sweep from left to right. Once dx exceeds the best distance a
    # more distant rectangle cannot change the nearest pair.
    bounds = sorted([c["bounds"] for c in copies], key=lambda b: b["x0"])
    for i, b in enumerate(bounds):
        for lo, hi in [("x0", "x1"), ("y0", "y1")]:
            assert math.isclose(b[hi] - b[lo], source[hi] - source[lo], abs_tol=1e-7)
        edge = min(edge, b["x0"] * mm, b["y0"] * mm,
                   stock["widthMm"] - b["x1"] * mm, stock["heightMm"] - b["y1"] * mm)
        for a in bounds[i + 1:]:
            dx = (a["x0"] - b["x1"]) * mm
            if dx > gap:
                break
            dy = max(a["y0"] - b["y1"], b["y0"] - a["y1"]) * mm
            assert dx >= -1e-7 or dy >= -1e-7, "overlapping envelopes"
            gap = min(gap, math.hypot(max(0, dx), max(0, dy)))
    assert edge + 1e-7 >= stock["marginMm"]
    assert gap + 1e-7 >= stock["spacingMm"]
    return {"placed": len(copies), "unplaced": report["unplaced"],
            "minimumEdgeMm": round(edge, 6) if copies else None,
            "minimumPairMm": round(gap, 6) if len(copies) > 1 else None}


if __name__ == "__main__":
    rows = [json.loads(line) for line in sys.stdin if line.lstrip().startswith("{")]
    report = next((r["result"] for r in reversed(rows) if r.get("command") == "nest.inspect"), rows[-1])
    print(json.dumps(verify(report)))
