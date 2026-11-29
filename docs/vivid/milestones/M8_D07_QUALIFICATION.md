# M8 · Real-job print-and-cut qualification

M7 was approved at `7d92224032`. M8 started on 29 November 2026 on `codex/vivid-m8-d07-qualification` with a qualification run on the packaged M7 application, macOS 27.0.1, Apple silicon. **Hold D07 for cutter output.** Both PDF trials are private review proofs. This checkpoint changes documentation only.

## M8 tasks and acceptance

| Task | Acceptance | Status |
| --- | --- | --- |
| 1. Establish the real job | Reimport the original from a private copy, save and reopen natively, use page 1 as assembly reference and export page 2 alone. | Passed for this run. |
| 2. Identify the pieces | Map cut geometry to the intended artwork at its existing position. Keep each oval slot open to the outer edge. Give each occurrence of 17 and 51 its own production identity, with both digits moving together. | Original outlines and lower slot retained in the proofs. Mapping and persistent identities are open. |
| 3. Qualify the cutter plate | Resolve the missing cut and verify one full-strength named cut separation, continuous at every intended boundary, with independent raster and vector comparisons and no process knockout. Add a synthetic regression for the failure once isolated. | Blocked by the D07 plate result below. |
| 4. Verify panel bleed and layout | Measure real exterior-art coverage per panel, around slots and adjacent pieces. Flag insufficient art, interfering bleed or unsupported boundaries. Compare placements, minimum spacing and stock margins against Output; preserve the existing arrangement for this job. | Pending. The current repeat-sheet command cannot represent this mixed-panel page. |
| 5. Verify persistence and delivery | Source edits, undo and native reopen preserve piece identities, page roles and settings. Desktop and automation must export the same approved job. Verify the target stock, process profile, cut plate and bleed before any physical trial. | Native import round trip checked. Production round trip and shop proof remain open. |

## Page 2 run

A SHA-256 check before and after testing matched the original to the M0.1 fixture manifest. The app saved a fresh native copy and reopened both artboards. The artboard dimensions and inspected cut-node identities, types and bounds survived the round trip. The bundled app opened the private native copy, selected the second artboard and displayed it in Output. The native window capture and its accessibility tree are in the private evidence directory.

Through headless MCP, the ordinary artboard export wrote a one-page PDF and a PDF/X-4 proof for artboard range 2. Neither included the assembly reference. Both matched the 1,200.00 × 2,566.34 mm cut sheet. The PDF/X-4 output embedded the generic CMYK profile. Page 2 showed 32 simple and 10 compound cut objects in the inspected native hierarchy. Independent PDF parsing matched all 42 source spot strokes individually with all 759 line and cubic segments. The greatest endpoint or handle difference was 0.00136 pt (under 0.0005 mm). The closest cut centreline to a stock edge was 3.47 mm, measured at true curve extrema. This measures the existing trim geometry. Panel bleed and inter-panel spacing still need qualification.

The lower oval retains the channel connecting its circular recess to the outside. The three 17s and three 51s occupy six distinct positions with two digit contours at each. Counting 42 strokes does not establish the number of manufactured pieces or persistent decal groups.

## Two PDF/X-4 trials

| Check | Artboard export as imported | Same export after enabling overprint on the 42 page-2 cut strokes |
| --- | --- | --- |
| Reported export warnings | None | None |
| Vector cuts | 42 strokes, all 759 segments matched | Same |
| Stroke overprint in emitted PDF | Off, as in the source | On, mode 1 for all 42 strokes |
| Effect on process plates | Removing just the cut painting operations from a disposable PDF changed all four process plates at 36 dpi | All four process plates were pixel-identical with and without the cut painting operations |
| Spot separation vs original | 99.9605% inked-pixel overlap at 36 dpi | 99.2994% overlap. A local 216 dpi comparison confirmed a 121-pixel horizontal gap (14.23 mm) where the source and first proof are continuous |

Ghostscript rendered each separation. The overlap metric is the intersection divided by the union of inked pixels at grayscale below 245. The local detail uses the same physical crop at all three stages. The gap exists in the rendered spot plate even though the complete centreline is encoded. The responsible painting operation or transparency interaction still needs isolation. A cutter that reads only vector commands and a RIP that consumes separations may interpret these files differently. No physical cutter was driven.

The M7 linked-sheet command refused the unprepared native job before writing a PDF. A page-2 compound cut object was rejected by the single-path link command. Linking a simple cut stroke succeeded; the bleed and nesting commands then required a clipping boundary. An ordinary artboard export therefore provides a useful as-placed proof, but gives no assurance of per-panel bleed or clearance. Do not infer the approved 3 mm bleed of the synthetic M7 panel for D07.

## Repeat and inspect privately

1. In the ignored `local-evidence/m8` directory, `trial.py` imports the M0.1 D07 source copy with the bundled CLI's headless MCP, saves and reopens the native file, and runs the two page-range exports and the linked-workflow checks. It verifies the original digest. The valid PDF command is `document.exportPdf` with `range: "2"`, `preserveEditing: false` and `preset: "PDF/X-4:2010"`.
2. `overprint.py` reopens the review drawing, verifies the 42 candidate IDs on page 2, runs `object.setOverprint` with those IDs and `stroke: true`, exports with overprint preserved, and undoes the temporary edit. The source drawing on disk is untouched.
3. `audit-final.py` matches transformed cut vectors and measures extrema. `final-process.py` tests knockout against an otherwise identical file with the 42 cut paints removed. `detail.py` reproduces the high-resolution comparison. These inspections use pypdf, Pillow, NumPy and Ghostscript. The private `review.html` links the native screenshot, PDFs, spot plate and enlarged details.
4. The release bundle built with `cargo xtask bundle`. File integrity, native reopen, desktop Output, command refusal, page selection, colour separation, and vector and raster checks ran on this build. No production code changed, so the M7 Rust and lint baselines apply; the full workspace suite was not rerun. Git ignore checks cover all source copies, private proofs and screenshots.

The next engineering task is a minimal synthetic reproduction of the disappearing cut, followed by a fix whose regression checks both the rendered spot and the four process plates. Keep D07 private throughout.
