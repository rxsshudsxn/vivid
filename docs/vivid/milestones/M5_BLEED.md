# M5 · Adjustable artwork bleed

M4 was accepted on 29 November 2026 at `d442ebe7d7`. M5 starts from that commit on `codex/vivid-m5-bleed`.

## Scope and acceptance

Use the mask linked by M4 and the existing printed artwork behind it. Store a physical distance on the link. A zero distance restores ordinary clipping. Output should show the additional artwork around the original cut line. The source mask, content paths and separate cut plate must survive adjustments, undo and native reopen.

The first print target is one linked clipping group with opaque solid vector fills and an unpainted mask. Independently inspect the exported vector clipping path and printed colours at two distances, including a straight edge and a corner. Report missing exterior artwork and unsupported appearances before export.

## Using Bleed

1. In Output → Preflight, use a clipping boundary as the cut source.
2. Enter the distance in **Bleed distance** in millimetres and press Return. The teal cut line marks trim. Additional printed artwork outside it shows the bleed. Set the distance to zero to see the original clip again.
3. Choose **Export bleed PDF…** to export that group's printed artwork on its linked artboard at full size. **Export cut plate…** produces the separate tool path.

The ring between the original and expanded mask must be covered by the group's visible, supported printed paths. A coverage warning gives the document-space bounds of the uncovered region. Extend the original art or reduce the distance. Missing artwork, unsupported artwork or an offset that crosses the artboard stops PDF delivery.

## macOS and PDF evidence

The packaged Vivid.app opened a copy of the accepted M4 fixture in Output. The native accessibility tree exposed **Bleed distance** as an editable numeric control. Entering 1 and then 3 mm produced **Artwork covers the bleed** and enabled **Export bleed PDF…**. The two screens show the same zoom and the same 114 × 72 pt cut. At 3 mm, print from either side covers the narrow slot while its original cut outline remains visible.

[1 mm in Output](../media/m5-bleed-1mm.png) · [3 mm in Output](../media/m5-bleed-3mm.png) · [3 mm editable drawing](../media/m5-bleed-3mm.vivid) · [3 mm PDF from the desktop Save sheet](../media/m5-bleed-3mm.pdf)

The native File and Edit menus saved, undid and redid the adjustment. After close and reopen at 3 mm, the complete native layer tree matched the M4 input, including the original mask and the printed paths outside it. Group 6 and mask 5 retained their identities. Window captures were checked alongside the macOS accessibility tree. The published screenshots omit the bottom status bar containing a local path.

At 720 dpi, Poppler rendered the following distances from the original trim centreline. Measurements are from the flat right side and along the 45° outward diagonal of the top-right rounded corner. Pixel sampling in both the Output screenshots and the rendered PDFs found each stripe's original colour on both sides of trim.

| Distance set | Straight edge | Rounded corner |
| --- | ---: | ---: |
| 1 mm | 0.988 mm | 0.998 mm |
| 3 mm | 2.999 mm | 2.993 mm |

The desktop, CLI and headless MCP 3 mm PDFs matched in page box and drawing operations. They contain a 180 × 108 pt page, a vector clip and three filled print paths. Both separately exported cut plates matched the accepted M4 plate’s page and drawing operations. Moving the field 35 pt to the right uncovered a strip along the left edge. Inspection reported its bounds, export refused the job and Undo restored coverage. MCP also refused an export outside its write root. These are digital checks on the synthetic panel. Physical press or cutter output requires a separate test.

## Document and output contract

The optional `bleedMm` in `vividCut` version 3 belongs to the existing group, mask and artboard IDs. Versions 1 and 2 open with bleed off. Zero removes the distance on a clipping link. Undo and native save use only these inputs. The expanded path is recomputed from the active source, including after reopen.

The geometry engine computes an outward offset with round joins in document points. Coverage uses filled-region subtraction with the native fill rule for each printed path. The background preview replaces only the mask geometry in a copy-on-write snapshot. Export takes the same prepared mask and isolates its group and ancestors for a one-page PDF. Other objects remain visible as context in Output. Existing artwork export and the single-ink cut PDF continue to read the authoritative document.

The PDF uses the original artboard as the sheet. The rounded vector clip describes the shaped bleed. The M4 cut plate describes trim. The bleed PDF contains the printed artwork only. This milestone covers opaque solid-filled native paths directly inside the clipping group. Images, text, gradients, visible strokes, painted masks and clipping groups nested under another mask require separate coverage qualification.

## Repeat the PDF check

Build and launch with `cargo xtask bundle` on macOS. Work from a copy of the synthetic M4 proof. These commands export both distances using the bundled CLI and run an independent 720 dpi print check. The Python environment needs Pillow and pypdf, with Poppler's pdftoppm on PATH.

```sh
mkdir -p target/m5-proof
cli=dist/Vivid.app/Contents/MacOS/vivid-cli
for mm in 1 3; do
  "$cli" --safe-mode run --in docs/vivid/media/m4-clipped-panel.vivid \
    --cmd bleed.set --params "{\"mm\":$mm}" --cmd bleed.inspect \
    --cmd bleed.export --params "{\"path\":\"target/m5-proof/$mm.pdf\"}" \
    --export "target/m5-proof/$mm.vivid"
  python3 docs/vivid/milestones/verify_m5_pdf.py "target/m5-proof/$mm.pdf" "$mm"
done
open -na dist/Vivid.app --args --new-instance "$PWD/target/m5-proof/3.vivid"
```

## Regression checks

The final affected-crate run passed 80 engine and 36 UI tests, covering Cut, Bleed, clipping, recovery, Preflight and workspace switching. The new regressions exercise two distances, mask editing, undo, reopen, intact exterior artwork, incomplete coverage, unsupported art and protection of an existing PDF on failure.

```sh
cargo test --locked --lib -p vectorcraft-engine -p vectorcraft-ui-egui -- \
  production_cut every_command_is_reviewed tests::clip:: tests::clippaint:: \
  tests::recovery:: panels::preflight:: workspaces::
cargo clippy --locked --all-targets -p vectorcraft-engine -p vectorcraft-ui-egui -p vectorcraft
```

All-target Clippy finished with the same 43 diagnostic and source-file pairs as M4. Formatting, layering, brand scan, asset attribution and UI catalogue checks passed. These targeted gates leave the M0 full-workspace failure inventory in effect.
