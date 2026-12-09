# M7 · Print-ready nested sheet

M6 approved at `f973900259fd77af188fcf26d42c088fdd3ec86e`. Branch `codex/vivid-m7-sheet-pdf`. Verified on Apple silicon, macOS 27.0.1 (26A434), with Rust 1.95.0 on 29 November 2026.

## Acceptance

Export the M6 review drawing from Output. One PDF/X-4 stock page must contain all six printed panels with their real exterior artwork clipped to the 3 mm bleed. Each original trim path must appear once as a 0.25 pt overprinting stroke on the named CutContour separation. Compare the PDF's page boxes, embedded output profile, ink plates, and every copy position with Output. Check bounds and nearest clearances independently, and keep existing destinations intact on failure.

## Output contract

Open the [editable six-copy sheet](../media/m6-nested-sheet.vivid), choose **Output → Preflight → Export sheet PDF…** and choose a destination. The CLI and MCP use `nest.export` with a PDF path. Desktop export uses the cancellable save worker and an immutable snapshot. The native document, single-panel exports and linked artwork stay editable.

The target is one stock page, no printer's marks, 1:1 scale, four process channels and the named spot separation. MediaBox, TrimBox and BleedBox all measure the stock. Each panel's shaped bleed is inside the sheet. A cut follows the original trim path, including the narrower recess that the print bleed fills. The 0.25 pt stroke has 100% spot tint, overprint enabled and overprint mode 1.

PDF/X-4 uses the drawing's assigned CMYK destination when present. Otherwise this export uses the built-in **VectorCraft Generic CMYK (SWOP-like)** output profile. The writer preserves process numbers already in that CMYK space and converts RGB artwork. The example embeds the generic profile. A shop-specific press condition or particular cutter/RIP was not supplied.

The sheet must have positive, covered bleed on its supported linked panel and room for every requested copy. Reusing the CutContour ink in printed artwork is ambiguous and reports an error. The exporter finishes the layout, native PDF and warning checks before replacing a destination. An unsupported job, unresolved source, cancellation or incomplete sheet cannot silently produce a partial delivery.

## Independent inspection

[Full stock PDF](../media/m7-nested-sheet.pdf) · [Composite rendering](../media/m7-sheet-composite.png) · [CutContour plate rendered by Ghostscript](../media/m7-cut-separation.png).

| Measurement | PDF result |
| --- | --- |
| Page and boxes | One PDF 1.6 page, identified as PDF/X-4, 170 × 105 mm, zero rotation, 1 PDF unit per point |
| Source and copies | Six upright instances of the M6 review panel, each with its three original printed paths |
| Bleed | 3 mm beyond the trim at the outer extents, with the same rounded offset curves as the independently verified single-panel M5 proof |
| Nearest clearances | 5.000 mm between bleed envelopes, 7.000 mm from an envelope to stock |
| Separations | C, M, Y, K and CutContour. Six closed stroke paths on the cut plate, each with the mask's original anchors and Bézier handles |
| Output intent | Embedded four-channel CMYK ICC profile, 239,024 bytes, referenced by the PDF/X output intent |
| Overprint | Ghostscript's four 360 dpi process separations were pixel-identical to a reference made by omitting the spot-only forms |

The bleed envelopes start at **7.000, 58.217 and 109.433 mm** from the left in both rows, and **7.000 and 43.400 mm** from the top. The verifier traversed PDF forms, transforms, clipping and ink operations. It compared every translated cut path, printable mask and printed vector path with the source mask, M5 proof, and the M6 desktop Output placement report. All coordinate checks used a 0.002 pt tolerance. Raster checks also inspected the physical extent of every copy on the process and spot plates.

## macOS export

The bundled release opened a copy of the M6 review drawing in Output. The accessibility tree reported “170 × 105 mm · 6 / 6 placed” and six individual linked copies. Activating **Export sheet PDF…** opened the native Save dialog. Saving produced the [published PDF](../media/m7-nested-sheet.pdf), and the application announced “Exported sheet PDF.” The open drawing matched the original native file byte for byte after export.

The [actual Output window](../media/m7-output-export.png) shows the 5 mm spacing, 7 mm margin and 3 mm bleed used for the PDF. A separate pixel measurement on the native screen capture found horizontal gaps of 5.01 and 5.09 mm, a vertical gap of 5.10 mm, and left and top margins of 6.86 and 6.87 mm at screen resolution. The exact PDF vector measurements appear above. The screen capture omits the status bar containing the local save path.

## CLI and agent verification

The release CLI and a headless MCP session exported the same source through the registered `nest.export` command. The independent audit measured the same six placements and five separations in each PDF. The agent rejected a destination outside its write root. Moving two source-mask anchors 22 pt to the right left room for four copies. Export reported the two missing copies and preserved the previous PDF byte for byte. Undo restored the original six placements. Separate CLI checks rejected a panel that painted with the reserved cut ink and a panel with zero bleed, preserving the previous destination both times. A second 130 × 85 mm stock setting exported two copies with the requested 8 mm spacing and 9 mm margin.

## Quality gates

All 186 targeted tests passed (82 engine, 37 egui and 67 PDF). PDF coverage included colour conversion, output intents, spot tints and overprint. The new regression exports the M6 fixture, reimports the PDF, locates the named cuts at the expected dimensions and positions, and checks that an incomplete layout preserves the previous destination. The existing tests cover linked mask edits, clipping, undo, recovery, preflight, workspace behaviour and the engine command registry.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -p vectorcraft-engine -p vectorcraft-ui-egui -p vectorcraft
cargo test --locked --lib -p vectorcraft-engine -p vectorcraft-ui-egui -- \
  production_cut production_nest every_command_is_reviewed tests::clip:: tests::clippaint:: \
  tests::recovery:: panels::preflight:: workspaces::
cargo test --locked --lib -p vectorcraft-pdf -- tests::output:: overprint pdfx
cargo xtask layers
cargo xtask assets
cargo xtask brands
cargo xtask ui-commands --check
```

Formatting, crate layering, asset attribution, brand checks and the UI command catalogue passed. Clippy completed with the same 43 distinct diagnostic and source-file pairs (58 occurrences) as M6. Verification targeted the changed crates and the PDF output path. The full-workspace inherited failures remain recorded in the M0 baseline.

## Reproduce

Build with `cargo xtask bundle`. From the repository root, export a separate copy and extract the Output geometry for the independent audit.

```sh
mkdir -p target/m7-review
cli=dist/Vivid.app/Contents/MacOS/vivid-cli
"$cli" --safe-mode run --in docs/vivid/media/m6-nested-sheet.vivid \
  --cmd nest.export --params '{"path":"target/m7-review/sheet.pdf"}' \
  --cmd nest.inspect > target/m7-review/events.jsonl
python3 -c 'import json,sys; print(json.dumps(next(e["result"] for l in sys.stdin if l.startswith("{") and (e:=json.loads(l)).get("command")=="nest.inspect")))' \
  < target/m7-review/events.jsonl > target/m7-review/layout.json
python3 docs/vivid/milestones/verify_m7_pdf.py \
  target/m7-review/sheet.pdf target/m7-review/layout.json target/m7-review/plates
pdfinfo -box target/m7-review/sheet.pdf
```

The audit requires pypdf, Pillow, NumPy and Ghostscript. Poppler independently renders the published composite. The verifier uses the original M5 single-panel proof and the M6 drawing as references. It checks the emitted PDF/X identification, ICC, page geometry, vector paths and rendered separations. It does not certify a particular printer, cutter or substrate.
