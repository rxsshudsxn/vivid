# Home folder list clipping

4 December 2026 · `codex/vivid-home-folder-clipping` · base `935eb22589` · Apple Silicon, macOS 27.0.1.

## Reproduction

Pin a folder with 50 subfolders in Home, open it and resize the window to 1250 × 800 points. In the previous build the second row was partly visible and most of the window was empty. The accessibility tree exposed four entry buttons.

## Fix and acceptance

The folder list shared a scrollable page with a second scroll area sized inside a zero-height content column. Home now scrolls as one page. Directory entries use the first rendered button's height and spacing to position visible rows. Each folder has its own scroll position.

Check that the list fills the window, reveals more rows as the window grows and lets the operator scroll to and open the last subfolder. The existing folder-browser regression now exercises a directory with 25 subfolders at two window heights.

## Desktop verification

The rebuilt release bundle showed rows through Panel 15 at 1250 × 800. Resizing to 820 × 550 reduced the visible range. A wheel scroll reached Panel 50, which opened into its own empty-folder view. Screenshots and matching accessibility trees for both sizes, the final row and its opened folder are in `local-evidence/home-clipping/`. The test used an isolated profile and synthetic folders.

`cargo fmt --all -- --check`, `cargo xtask bundle` and all 12 Home tests passed. The focused regression command was `cargo test --release --locked --offline -p vectorcraft-ui-egui --lib tests::home::`. All-target Clippy for the UI crate completed with warnings outside the changed code. Full workspace CI was not run for this UI-only fix.
