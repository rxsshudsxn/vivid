# Design artwork in Output

7 December 2026 · macOS 27.0.1 arm64 · codex/output-design-pieces · base 9cf19f4141

The requested workflow starts with ordinary artwork visible and selectable in Output. The previous library walked only clipping groups and the production tools required separately registered cut paths. Use the existing document, worker, preview, selection and command paths. Keep groups together, preserve existing production jobs and avoid editing Design or enabling cut ink merely by switching workspaces.

Acceptance covers unprepared artwork, matching library and canvas selection, changes after a Design edit, independent tool use, existing prepared jobs, undo and native persistence. Check the desktop library, inspector and proof with window captures and accessibility trees, run focused engine and UI tests, formatting and lint checks.

## Behaviour

- The new read-only `output.pieces` query and the desktop proof use the same source discovery. Each visible top-level object on a printable layer is a piece. A group, clip or compound stays together. Inspect uses the first selected source in library order and reports its first placement. Selection, search and view filters do not create production settings.
- A saved sheet keeps its layout. Additional sources appear with zero copies until the next nest. Undo restores the old roll. Legacy single-panel repeat jobs retain their specialised controls.
- Cut, bleed and nesting accept ordinary sources. An open line or a placed image without a supported perimeter can be selectable without a usable cut outline. Never use a picking rectangle to generate cut ink. Automatic bleed on ordinary geometry extends a simple solid field or reflects edges. Inspect the result before production.
- The inspector uses the existing theme and components. Inspect reports position and quantity. The roll controls set copies, side and end margins, gap and quarter turns. This change does not add free placement, per-copy locks, arbitrary rotation increments, ganging, custom raster resolution or a new cutting device workflow.

## Desktop evidence

Built the Apple Silicon macOS development bundle with `cargo xtask bundle`. Used isolated safe-mode windows, disposable input copies and macOS accessibility actions. No physical jobs, settings changes to the operator's profile or external services were needed.

1. Open a drawing with 12 independent groups of four shapes and 11 standalone rounded rectangles, created locally for this check. Switch from Design to Output and select all. The library, canvas and inspector report 23 pieces with no generated cut. The colour panel reports six paints. The Cut and Bleed inspector actions are available independently of preview visibility.
2. With all 23 selected, choose Auto nest at 1230 mm with 10 mm margins, a 5 mm gap, one copy each and no rotation. The result is 23 placements on a 1230 × 59 mm sheet. No cut or bleed setup was performed.
3. Open a copy of the saved Kawasaki production job. Its 29 artwork sources appear on the existing 1230 × 1726 mm sheet. Selection retains the prepared contour status.

Each final window capture in the ignored local evidence directory `local-evidence/output-design` has a paired accessibility tree. The filenames use `dark-` followed by inspect, colour, cut, bleed, nest, nested or kit. The disposable test artwork and private kit are excluded from the repository.

## Checks

- The final run of `cargo test --release --locked --offline -p vectorcraft-ui-egui -p vectorcraft-engine --lib -- tests::production_cut:: output:: production_nest::tests:: workspaces::tests::output` passed 34 engine and 9 UI tests with no failures. The initial margin assertion used a private helper and was changed to query `nest.inspect`. A prepared-job fixture needed explicit bleed before nesting. The separate raw-artwork case nests directly. No existing tests were disabled.
- Formatting, diff whitespace checks and release Clippy for all targets of both affected crates passed. Clippy reported warnings outside the edited files. The development bundle reported the existing unused desktop function `discard_marked_text` and unused dependency patches. Full workspace CI was not run.

## Correction for offset cuts

Measure bleed from the artwork boundary, or the original approved perimeter of a prepared piece. Apply the cut offset only when creating the plate. Keep the face unchanged when hiding bleed. For stock clearance and proof padding use the farther of the two outer edges. Previously the two distances were added. Saved roll recipes recalculate their placements when opened, so review any affected sheets before production.

To reproduce, create a filled square measuring 62.35 mm each way, apply a 3 mm outward cut and 5 mm automatic bleed, then export the cut, bleed and nested sheet PDFs. The previous build produced a 68.35 mm cut and 78.35 mm print on both exports. The expected printed width and height are 72.35 mm, leaving 2 mm beyond the cut on each side.

The rebuilt macOS bundle's CLI exported all three PDFs from a separate square using those settings. At 508 dpi (20 pixels/mm), horizontal and vertical centre lines measured 72.35 mm of print on both outputs and 68.35 mm between cut stroke centres. The old gap between artwork and bleed disappeared and the cut-only preview matched the previous render. The open unsaved job was left in the running version.

The same focused command above passed 36 engine and 9 UI tests. Formatting, whitespace and engine all-target release Clippy checks passed with warnings outside the changed files. A second check generated bleed before cut. At offsets of −2, 0, 3 and 7 mm the rendered bleed pages were identical, and only the 7 mm cut increased the required placement width to 76.35 mm. No hardware was used.

## Output document tab clearance

7 December 2026, follow-up to 5b8a82446b. With two drawings open, the Job library and proof header covered the lower part of both document titles. The automatic pane used the initial interaction height even when the actual document tabs were taller. Reserve the resolved tab height in Output, follow the large-tab preference and inset the proof controls from the library divider. Keep the existing visibility rules and keyboard navigation.

The macOS safe-mode review used two temporary SVG drawings with a circle and a rounded rectangle. At 1440 × 900 and 1050 × 690 points the titles and close buttons were visible above the library. At the smaller size the proof controls wrapped below the tabs. The paired accessibility trees identified both document tabs, their selected states, the library and all four preview toggles. The operator's unsaved documents were left open.

An initial shared change failed the Design test for releasing a drag over a floating window in one frame. The previous binary passed that test, so the correction is scoped to Output. The regression test checks both visible titles and the accessible tab strip against the document region while changing the tab preference in both directions.

All 94 focused UI tests passed, covering document windows, canvas panes, tab reordering, document dragging, Output and the whole-window smoke test. The macOS bundle, formatting, whitespace and release Clippy checks for all UI targets succeeded. Clippy warnings were outside the modified files. Full workspace CI was not run.
