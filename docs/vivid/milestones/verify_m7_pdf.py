"""Audit the six-copy M6 review fixture using pypdf, NumPy, Pillow and Ghostscript.

Run with the exported PDF, the nest.inspect result JSON, and a scratch directory.
Distances use PDF points until conversion to mm. The audit does not call Vivid.
"""
import argparse
import json
import math
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ContentStream

MEDIA = Path(__file__).resolve().parents[1] / "media"
MM = 25.4 / 72
TOL = 0.002  # pt, including the PDF writer's decimal rounding
IDENTITY = (1, 0, 0, 1, 0, 0)


def transform(m, x, y):
    a, b, c, d, e, f = m
    return a*x + c*y + e, b*x + d*y + f


def compose(m, n):
    a, b, c, d, e, f = n
    x, y = transform(m, e, f)
    return (m[0]*a + m[2]*b, m[1]*a + m[3]*b,
            m[0]*c + m[2]*d, m[1]*c + m[3]*d, x, y)


def read_paths(reader):
    """Follow form matrices and graphics-state stacks, including inherited overprint."""
    page = reader.pages[0]
    height = float(page.mediabox.height)
    clips, cuts, fills = [], [], []

    def visit(stream, resources, state):
        stack, path = [], []
        for args, op in ContentStream(stream, reader).operations:
            if op == b'q':
                stack.append(state.copy())
            elif op == b'Q':
                state = stack.pop()
            elif op == b'cm':
                state['matrix'] = compose(state['matrix'], list(map(float, args)))
            elif op == b'gs':
                ext = resources['/ExtGState'][args[0]]
                for key in ('/OP', '/OPM'):
                    if key in ext:
                        state[key] = ext[key]
            elif op == b'CS':
                space = resources['/ColorSpace'][args[0]]
                state['spot'] = space[1] if space[0] == '/Separation' else None
            elif op == b'SCN':
                state['tint'] = list(map(float, args))
            elif op == b'w':
                state['width'] = float(args[0])
            elif op in (b'm', b'l', b'c', b'h'):
                points = [transform(state['matrix'], float(x), float(y)) for x, y in zip(args[::2], args[1::2])]
                path.append((op, [(x, height-y) for x, y in points]))
            elif op in (b'W', b'W*'):
                clips.append(path.copy())
            elif op == b'S':
                assert state['spot'] == '/CutContour' and state['tint'] == [1.0]
                assert bool(state['/OP']) and state['/OPM'] == 1 and state['width'] == 0.25
                cuts.append(path.copy())
                path.clear()
            elif op in (b'f', b'f*', b'n'):
                if op != b'n':
                    fills.append(path.copy())
                path.clear()
            elif op == b'Do':
                form = resources['/XObject'][args[0]]
                assert form['/Subtype'] == '/Form', "unexpected raster object"
                local = state.copy()
                local['matrix'] = compose(local['matrix'], form.get('/Matrix', IDENTITY))
                visit(form, form.get('/Resources', resources), local)
            else:
                assert op in (b'k', b'rg', b'g', b'j', b'J', b'M', b'd'), op
        assert not stack

    visit(page.get_contents(), page['/Resources'], {'matrix': IDENTITY})
    return clips, cuts, fills


def mask_path():
    doc = json.loads((MEDIA / 'm6-nested-sheet.vivid').read_text())['document']
    def walk(nodes):
        for node in nodes:
            yield node
            yield from walk(node['kind'].get('children', []))
    mask = next(n for n in walk(doc['layers']) if n['id'] == doc['vividCut']['source'])
    sub, = mask['kind']['path']['subpaths']
    anchors = sub['anchors']
    path = [(b'm', [anchors[0]['p']])]
    for a, b in zip(anchors, anchors[1:] + anchors[:1]):
        handles = [a.get('out', a['p']), b.get('in', b['p'])]
        if handles == [a['p'], b['p']]:
            path.append((b'l', [b['p']]))
        else:
            path.append((b'c', handles + [b['p']]))
    assert sub['closed']
    return path + [(b'h', [])]


def check_path(actual, original, dx, dy):
    assert [op for op, _ in actual] == [op for op, _ in original], "path topology changed"
    for (_, points), (_, original_points) in zip(actual, original):
        for (x, y), (ox, oy) in zip(points, original_points, strict=True):
            assert math.dist((x, y), (ox+dx, oy+dy)) < TOL, (x, y, ox+dx, oy+dy)


def bounds(path):
    xs, ys = zip(*(p for _, points in path for p in points))
    return min(xs), min(ys), max(xs), max(ys)


def run_plates(pdf, folder):
    subprocess.run(['gs', '-q', '-dSAFER', '-dBATCH', '-dNOPAUSE', '-sDEVICE=tiffsep', '-r360',
                    f'-sOutputFile={folder}/p%d.tif', str(pdf)], check=True)
    return {f.stem[3:-1]: np.asarray(Image.open(f).convert('L')) for f in folder.glob('p1(*).tif')}


def check_plates(pdf, reader, output, positions):
    # Remove only the six isolated spot-only painting calls from a disposable
    # reference. Any knockout in the real cut stroke would alter a process plate.
    page = reader.pages[0]
    stream = page.get_contents()
    resources = page['/Resources']
    remove = []
    for i, (args, op) in enumerate(stream.operations):
        if op != b'Do':
            continue
        form = resources['/XObject'][args[0]]
        form_ops = [op for _, op in ContentStream(form, reader).operations]
        assert form_ops.count(b'S') == 1 and not set(form_ops) & {b'f', b'f*', b'Do'}
        remove.append(i)
    assert len(remove) == len(positions)
    # A PDF clone keeps the same output intent, so both RIP runs use identical colour settings.
    writer = PdfWriter(clone_from=reader)
    clean = writer.pages[0].get_contents()
    clean.operations = [pair for i, pair in enumerate(clean.operations) if i not in remove]
    writer.pages[0].replace_contents(clean)
    ref_dir = output / 'process-reference'
    ref_dir.mkdir(exist_ok=True)
    ref_pdf = ref_dir / 'process.pdf'
    writer.write(ref_pdf)
    plates = run_plates(pdf, output)
    reference = run_plates(ref_pdf, ref_dir)
    assert set(plates) == {'Cyan', 'Magenta', 'Yellow', 'Black', 'CutContour'}
    for ink in ('Cyan', 'Magenta', 'Yellow', 'Black'):
        assert np.array_equal(plates[ink], reference[ink]), f'{ink} changed under overprint'
    spot = plates['CutContour'] < 128
    printed = np.minimum.reduce([plates[k] for k in ('Cyan', 'Magenta', 'Yellow', 'Black')]) < 248
    px = 360 / 72
    remaining = spot.copy()
    for trim, bleed in positions:
        # The group is drawn on white stock. No ink is expected in the surrounding margin.
        for mask, box in ((spot, trim), (printed, bleed)):
            x0, y0, x1, y1 = box
            l, t, r, b = [round(v*px) for v in box]
            extra = 4
            ys, xs = np.nonzero(mask[t-extra:b+extra, l-extra:r+extra])
            actual = [(l-extra+xs.min())/px, (t-extra+ys.min())/px,
                      (l-extra+xs.max()+1)/px, (t-extra+ys.max()+1)/px]
            assert max(abs(a-e) for a, e in zip(actual, box)) <= 0.36, (actual, box)
        l,t,r,b = [round(v*px) for v in trim]
        remaining[t-4:b+4,l-4:r+4] = False
    assert not remaining.any(), "unexpected mark on the cut plate"
    return plates


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('pdf', type=Path)
    parser.add_argument('layout', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    layout = json.loads(args.layout.read_text())
    stock = layout['settings']['stock']
    reader = PdfReader(args.pdf)
    assert len(reader.pages) == 1 and not reader.is_encrypted
    page = reader.pages[0]
    width, height = stock['widthMm']/MM, stock['heightMm']/MM
    for key in ('/MediaBox', '/TrimBox', '/BleedBox'):
        assert np.allclose(list(map(float, page[key])), [0, 0, width, height], rtol=0, atol=TOL)
    assert page.get('/UserUnit', 1) == 1 and page.get('/Rotate', 0) == 0
    assert reader.metadata['/GTS_PDFXVersion'] == 'PDF/X-4'
    intent, = reader.trailer['/Root']['/OutputIntents']
    intent = intent.get_object()
    icc = intent['/DestOutputProfile']
    assert intent['/S'] == '/GTS_PDFX' and icc['/N'] == 4 and icc.get_data()[16:20] == b'CMYK'
    clips, cuts, fills = read_paths(reader)
    ref_clips, _, ref_fills = read_paths(PdfReader(MEDIA / 'm5-bleed-3mm.pdf'))
    assert len(clips) == len(cuts) == len(layout['placements']) == stock['quantity']
    assert len(fills) == len(ref_fills)*len(cuts)
    trim, bleed = mask_path(), ref_clips[0]
    boxes, positions = [], []
    for i, placement in enumerate(layout['placements']):
        rect = placement['bounds']
        dx = rect['x0'] - layout['sourceBounds']['x0']
        dy = rect['y0'] - layout['sourceBounds']['y0']
        check_path(cuts[i], trim, dx, dy)
        check_path(clips[i], bleed, dx, dy)
        for j, art in enumerate(ref_fills):
            check_path(fills[i*len(ref_fills)+j], art, dx, dy)
        t, b = bounds(cuts[i]), bounds(clips[i])
        assert np.allclose(b, [rect[k] for k in ('x0','y0','x1','y1')], rtol=0, atol=TOL)
        assert np.allclose(np.abs(np.subtract(t, b))*MM, 3, rtol=0, atol=0.002)
        boxes.append(b)
        positions.append((t,b))
    edge = min(min(x, y, width-r, height-b) for x,y,r,b in boxes)*MM
    gap = min(math.hypot(max(0,x-R,X-r), max(0,y-B,Y-b))
              for i,(x,y,r,b) in enumerate(boxes) for X,Y,R,B in boxes[:i])*MM
    assert abs(edge-stock['marginMm']) < TOL and abs(gap-stock['spacingMm']) < TOL
    check_plates(args.pdf, reader, args.output, positions)
    print(f"{stock['widthMm']:g} × {stock['heightMm']:g} mm; {len(cuts)} full-strength overprinting 0.25 pt CutContour strokes.")
    print(f"3 mm bleed; minimum pair {gap:.3f} mm; minimum edge {edge:.3f} mm.")
    print(f"PDF/X-4; embedded {intent['/OutputConditionIdentifier']}; four process plates unchanged with cut enabled.")
    for i,b in enumerate(boxes,1):
        print(f"Copy {i}: bleed origin ({b[0]*MM:.3f}, {b[1]*MM:.3f}) mm from upper left.")


if __name__ == '__main__':
    main()
