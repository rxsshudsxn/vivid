# Output job workspace

3 December 2026 · Base revision `b4a9ab3ecc`, branch `codex/vivid-output-job-workspace`, Apple silicon macOS.

## Scope and acceptance

The operator supplied five screenshots as a visual reference. A piece library, a single sheet and a task inspector stay in place while the operator selects pieces or switches tasks. Search should narrow the library without changing the selection. The inspector should expose inspection, selected colours, cut, bleed, nesting and export. Stock and artwork settings come from the drawing. Filtering the preview must never change an export or move the source artwork.

The existing prepared-piece controls, proof worker, canvas navigation and preflight panel are the integration points. Verify using a disposable native drawing, review the macOS accessibility tree alongside the screenshot, and exercise the existing navigation and production tests.

## Interaction

- The library lists prepared source pieces with native artwork thumbnails, physical dimensions and placed copy counts. It also lists the linked panels on older fixed sheets. Before preparation, visible clipping groups can be selected for Cut. A compact window offers the library from a button.
- Search affects the list. A row click selects the corresponding source, and Shift-click or Command-click extends the selection. The canvas, library and inspector use the same source IDs. Colours apply to the editable source and its linked copies.
- The inspector keeps Inspect, Colour, Cut, Bleed, Nest and Export in one location. Switching tools changes the settings panel. Preflight is available under Export, and the existing Sheet and Separations panels are available in the dock.
- The preview uses saved stock and placements to display artwork and cut paths. Native bleed definitions can be shown or hidden with artwork. Bounds can be shown on prepared and fixed sheets. Version 1 pieces have their bleed baked into the artwork, so their bleed control is unavailable.
- The Sources section identifies the open native drawing and the source artboard on a prepared kit. Existing production controls determine which settings are available. Reference-only capabilities such as raster bleed DPI presets, independent end margins and free-angle nesting are outside this UI change.

## Production verification

The baseline bundle and the rebuilt release CLI each opened the same private 29-piece Kawasaki native document in safe mode and ran `nest.export`. Each reported a 1,645,471-byte PDF with named ink `CutContour`. Ghostscript `tiffsep` at 72 dpi produced pixel-identical Cyan, Magenta, Yellow, Black and CutContour plates across both exports. The PDFs have different timestamp and identifier metadata. The comparison PDFs and separated plates are under the ignored `local-evidence/output-job-workspace/` directory.

`cargo test --locked --offline -p vectorcraft-engine --lib tests::production_cut` passed all 21 tests. The added regression compares nested cut-only, trimmed artwork and artwork-with-bleed previews. It checks each copy's placement and verifies that the full export drawing still matches the original. Formatting, layer boundaries, asset attribution and brand checks passed.

## Reproduce on macOS

1. Run `cargo xtask bundle` and open `dist/Vivid.app`.
2. Open a copy of the native kit and choose Output. Select a piece in the library, then switch inspector tools. The same piece should remain selected on the sheet.
3. In Nest, inspect the saved stock, edge margin, gap, copies and rotation. Under Export, use **Export sheet PDF…** to write the complete job.
4. For independent verification, run the packaged CLI's `--safe-mode run --in FILE --cmd nest.export --params '{"path":"PROOF.pdf"}'` against the same kit. Use Ghostscript's `tiffsep` device to compare process and spot separations against the baseline.

## UI quality gates

The final complete `vectorcraft-ui-egui` library run had 3,799 passes and 10 failures. Every failure also occurred in the preceding UI refinement baseline. The first run reproduced all 11 baseline failures. The canvas worker interaction test passed on the final run. Compare the test names in `target/output-job-ship-ui.log` and `target/ui-refinement/output-toolbar-full-tests.log`. The focused Output tests passed, including marquee selection, pinch zoom, physical sheet sizing, undo and PDF options. `cargo clippy --locked --offline -p vectorcraft-engine -p vectorcraft-ui-egui --all-targets` completed with existing diagnostics. The final UI-only Clippy rerun also completed, and no diagnostic points to the changed files. The normalized PDF bodies were byte-identical after removing only timestamps and document/instance identifiers.

## Desktop review

The macOS review used disposable copies of the 29-piece kit on its saved 1,230 × 1,726 mm sheet. The original and the first reviewed copy on disk have the same SHA-256. Both light and dark windows showed the same selection across all six inspector tools. Searching for K26 showed its single row while K01 remained selected on the sheet. Hiding artwork showed the cut outlines in place. At 800 × 650 the library became a button and the sheet stayed available. The first visual pass exposed missing printed measurement labels and a wrapped Export tool at the old default width. The inspector now draws the field captions explicitly and defaults to 348 pt.

Private window captures and their paired accessibility trees are under `local-evidence/output-job-workspace/`. The six capture names for each appearance end in `inspect`, `colour`, `cut`, `bleed`, `nest` and `export`. The folder is excluded from Git.

The shipping bundle passed the six-tool desktop walkthrough in both appearances. At a 1,440 × 900 window size all six inspector controls shared one row. The Nest action measured 332 × 24 pt, and Stock width, Edge margin, Gap between pieces and Copies per piece were visible beside their values. Fit to view showed the complete sheet. The final dark search, cut-only and compact captures include their accessibility trees.
