# Project Home

4 December 2026 · Base revision `641be63c2c` · Branch `codex/vivid-project-home`

## Scope

Home previously rendered inside the active workspace dock. This left the editing tools, inspectors and status hints around the start screen even with no document open. Recent files shared that screen with tutorials, templates and community links.

Home now occupies the window body. Its two main actions are **New project…** and **Open file…**. Recent projects open through the existing document-opening path. Each entry identifies its containing folder. Open documents have their own row so an unsaved drawing is reachable by name. Workspace presets and dock layouts are restored when editing resumes. Tutorials remain available through the Learn panel.

## Filing

**Add folder…** saves a shortcut to a real directory in Vivid’s local preferences. Directories containing recent files also appear in Project folders. Enter a folder to see its subfolders and supported artwork, open a file, go up one level, refresh the listing or return to all projects. Enumeration runs on the job worker, reads one directory at a time and observes the file-access scope. Unpinning a folder removes its shortcut. All artwork remains in its existing location.

## Reproduce on macOS

1. Build with `cargo xtask bundle`. Launch `dist/Vivid.app` with no open documents and the standard Home preference enabled.
2. Choose **Add folder…** and select a folder containing a subfolder and artwork. Open the subfolder and its drawing. Check that the editing toolbar and document panels appear.
3. Return to Home, choose **All projects** if browsing a folder, and use the drawing’s name under **Open documents** to resume editing. Under **Recent projects**, right-click an entry to reveal it in Finder or manage the recent list.
4. Relaunch with the same Vivid profile and check the folder shortcut. Switch appearance in Preferences to check both light and dark.

## Checks

The focused Home run passed all 13 matching tests, including open-document restoration, browsing a nested folder, opening an uppercase SVG extension, handling a missing recent file and keeping hover highlights steady. The Learn button, tool-column layout and responsive title-bar tests now open a document before inspecting its editing controls.

```sh
cargo test --locked --offline -p vectorcraft-ui-egui --lib tests::home
cargo test --locked --offline -p vectorcraft-ui-egui --lib
cargo clippy --locked --offline -p vectorcraft-ui-egui --all-targets
cargo fmt --all -- --check
cargo xtask assets
cargo xtask brands
cargo xtask layers
```

Formatting, asset attribution, brand checks and crate layering passed. Clippy completed with existing warnings in other files. The corresponding Home checks and full-suite logs are under `target/home-project-ship-*.log`.

The complete UI library run had **3,798 passes and 11 failures**. The failing names match the previous UI refinement run in `target/ui-refinement/output-toolbar-full-tests.log`. Ten also failed in `target/output-job-ship-ui.log`. The additional intermittent failure is the canvas worker interaction test. It also failed in isolation in `target/home-project-worker-retest.log`.

## Desktop review

The release bundle opened in isolated light and dark profiles on macOS. Each profile used two native drawings and an original synthetic SVG. At 1320 × 820, the Home accessibility tree exposed the file and folder controls. The toolbar, inspector, status strip and tutorials were absent. Opening **Studio projects → Decal kit → Side panel.vivid** restored the editor toolbar and Properties panel. Returning to Home showed the open drawing by name. The compact 780 × 625 window also exposed the project and folder actions. A separate check opened the second native drawing from Recent, opened and dismissed New Document, and read the persisted folder shortcut.

The actual window captures and accessibility trees are in the ignored local directory `local-evidence/project-home/`. Compare `light-home.png`, `dark-home.png`, `light-folder.png`, `light-document.png` and `compact-home.png` with their corresponding `.ax.txt` files.
