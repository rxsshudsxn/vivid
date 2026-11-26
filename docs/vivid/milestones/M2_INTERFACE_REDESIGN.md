# M2 · Design and Output workspaces

The operator approved M1 at `4287eca6f264d05bbe2b1e7cb6d1719a03a495ef`. M2 runs on the dedicated branch `codex/vivid-m2-interface-redesign`. The original task list is preserved in commit `41eb1cfeab`. Desktop verification took place on Apple silicon, macOS 27.0.1 and Rust 1.95.0 on 26 November 2026. The macOS build is ready for visual review.

## Scope and implementation

The approved scope was to give drawing more space, put the existing output tools together and switch between them on one open document. Persistent production instances, Cut, Bleed and Nest remain deferred. The [M0.1 artwork decisions](M0_1_COMPATIBILITY.md) still govern imported production artwork.

- **Design** opens on a fresh desktop profile. A compact drawing rail sits on the left. Properties and Layers share one inspector on the right. Command search stays in the title bar. Window provides access to additional panels, including Appearance. Existing profiles resume their previous workspace and can select Design from the title bar.
- **Output** shows rulers and a single inspector. Artboards sits above the Separations and Preflight tabs. The Artboards group starts at 176 pt so ink plates and proof controls remain visible. Resizing and rearranging use the existing dock. The same drawing remains editable.
- **Switching** uses the existing `window.workspace` command. The two controls form a radio group centred in the macOS toolbar. With the group focused, Left and Right move keyboard focus and Return or Space chooses. Window → Workspace also exposes the modes, inherited presets and saved layouts. If an older user layout already has the name Design or Output, it retains its name and command target. Automation can address the built-ins by the stable IDs `vivid:design` and `vivid:output`.

The changes are in the [application bar](../../../crates/ui-egui/src/chrome.rs), [workspace definitions and tests](../../../crates/ui-egui/src/workspaces.rs), [panel docking](../../../crates/ui-egui/src/panel_docking.rs) and desktop preferences. Both modes use the existing Rust renderer, document, commands and undo stack. Output uses the existing [separations](../../../crates/ui-egui/src/panels/separations.rs) and [preflight](../../../crates/ui-egui/src/panels/preflight.rs) panels. The [design system](../DESIGN_SYSTEM.md) records the two layouts.

## Build and reproduce the review

Run from the repository root on macOS with the [M1 build prerequisites](M1_APPLICATION_IDENTITY.md). These commands create a review drawing from the public [studio artwork](../media/studio-proof.svg) and launch a separate Vivid instance with its own preferences.

```sh
cargo xtask bundle
mkdir -p target/m2-review/profile
dist/Vivid.app/Contents/MacOS/vivid-cli convert docs/vivid/media/studio-proof.svg target/m2-review/Studio.vivid
VIVID_CONFIG_DIR="$PWD/target/m2-review/profile" dist/Vivid.app/Contents/MacOS/Vivid --new-instance "$PWD/target/m2-review/Studio.vivid"
```

Choose **Design** or **Output** in the centre of the toolbar and fit the artboard in each. The four captures below show the revised toolbar in actual 2880 × 1800 macOS windows on the same synthetic document.

| Appearance | Design | Output |
| --- | --- | --- |
| Light | [Design window](../media/m2-design-light.png) | [Output window](../media/m2-output-light.png) |
| Dark | [Design window](../media/m2-design-dark.png) | [Output window](../media/m2-output-dark.png) |

## Desktop acceptance results

| Check | Observed result |
| --- | --- |
| Canvas area | At a 1440 × 900 pt window, the canvas measured 1154 × 824 pt in Design and 1008 × 800 pt in Essentials. Design provided 18% more canvas area. |
| Draw and switch | A clean ten-object drawing kept its document ID, revision, layers, artboards, selection and clean state through a workspace switch. A live agent created a path and moved an anchor. The edit and selection survived switching to Output. |
| Undo, redo and reopen | Undo in Output reversed the anchor edit. Redo restored the edited geometry. Saving a new native file, closing it and reopening restored the same layer and object data, including the path ID, in a new document session. |
| Artboards and separations | Selecting each of two artboard rows updated the active canvas artboard. In separations preview, hiding and showing the Cyan plate changed its engine-reported visibility both times. |
| Preflight | Selecting the overflow warning for a deliberately undersized text frame selected the corresponding live document object. The packaged CLI ran the same registered PDF preflight on the saved drawing. Its report explicitly limits resolution coverage in nested content and does not certify an exported file. |
| Accessible navigation | The workspace group exposes Design and Output as radio buttons with selected state. Moving left from Output gave Design keyboard focus, then Return activated it. The panels expose named tabs. Reopening Appearance from the panel command and resetting the layout both worked. |
| Profile and window size | Relaunching with the same isolated profile restored Output. At 860 × 600 pt with 125% UI scaling, the switch and both output tabs remained accessible. The drawing can be panned or fitted at this size. |
| Agent connection | The packaged MCP server identified itself as `vivid-mcp`. Its live document inspection, edit, undo, redo, save and open operated on the same session as the window. Verification used scoped local drawing directories and a temporary credential, removed after use. |

## Quality gates and remaining review

- The release bundle built, launched and passed `plutil -lint dist/Vivid.app/Contents/Info.plist`. Formatting, asset attribution, brand and dependency-layer checks passed with `cargo fmt --all -- --check` and `cargo xtask assets`, `brands` and `layers`.
- The targeted egui library run covered workspaces, layout migration, panel docking, Home, Artboards, Separations, Preflight and the title-bar regression. **102 passed and one inherited case failed.** All 13 workspace tests passed, including the three new cases for editing continuity, pointer and keyboard focus, and legacy layout names. To repeat the selection, run the following from the repository root.

```sh
cargo test --locked -p vectorcraft-ui-egui --lib -- workspaces:: layout_migration:: panel_docking:: tests::home:: panels::artboards:: panels::separations:: panels::preflight:: chrome::tests::the_app_bar_gives_up_its_right_hand_controls_in_order
```

- The failing case, `chrome::tests::the_app_bar_gives_up_its_right_hand_controls_in_order`, already failed in [M0](M0_TEST_RESULTS.md) and [M1](M1_APPLICATION_IDENTITY.md). Its assertion remains enabled. Clippy completed for the changed desktop/UI targets with existing warnings. No diagnostic pointed to a changed line. Verification was scoped to the macOS workspace change. The full cross-platform CI suite and private import corpus were outside this run.
- In a separate screenshot pass, one redundant remote click timed out after both dark windows were captured. The complete live workflow had passed. Both appearances were subsequently captured with accessibility active before drawing, and all four window trees exposed the workspace and panel controls. The cause of the single timeout was not established.
- Visual acceptance is the outstanding decision. Review the amount of space for drawing in Design and the division between artboard navigation and plate inspection in Output. M3 requires separate approval.

## Toolbar review revision

The operator requested that the workspace switch replace the visible Vivid title at the centre of the toolbar. The switch and the window shared the same measured horizontal midpoint in both workspaces, in light and dark at 1440 × 900 pt, and in light at 860 × 600 pt with 125% UI scaling. The window kept its native document title for macOS and accessibility. Each capture exposed both workspace radio buttons. All 23 workspace and native-menu tests passed, including the new resize regression. Formatting, Clippy, brand and layer checks completed. Clippy reported existing warnings outside the changed lines.
