# macOS interface refinement

Baseline `6a39536e2b`, macOS 27.0.1, branch `codex/vivid-macos-ui-refinement`, 2 December 2026. The operator approved one presentation and interaction milestone. The baseline includes the verified Output Sheet inspector and shared drawing rail.

Acceptance requires the two workspace choices to read as one control and retain keyboard focus and radio semantics. The two inspectors must use stable labels, units and action hierarchy. Light and dark appearances must reach document windows, dialogs and detached views. Representative 1440 × 900 and 860 × 600 windows at 100% and 125% must keep navigation and dismissal reachable. Every registered panel and dialog family needs an audit entry and a distinction between source review and actual desktop verification. Production geometry and saved documents are outside the change.

The review fixture is the original synthetic nested sheet already credited with M6. Each capture uses an isolated profile and a disposable copy. Baseline checks include 42 passing focused tests and 11 reproduced inherited frontend library failures. Inspect both native accessibility output and pixels.

## Implementation and evidence

The visible workspace switch uses one neutral track under the existing radio group. Its centre follows the window horizontally and the Home button vertically. The change keeps the original arrow-key, Return, Space and pointer handling. Production inspectors use a shared labelled measurement row with the original unit, range, numeric scrubbing and commit handling. The primary production action and agent registration use the shared primary button. Removing a prepared kit sheet uses the destructive treatment. The individual panel workflow retains its undoable neutral removal action. The status bar uses a quiet Sheet action.

Vivid supplies palette and density overrides to Craft. The legacy egui adapter reads resolved tokens, caches on their content key and updates the context style when the appearance changes. This carries typography, field edges, muted text, warnings, selected fills and popup elevation into app-owned egui surfaces. The previous set of local overrides inside the agent window was removed. The theme bridge retains the existing font families and the underlying type and icon assets. Colour swatches, guide identifiers, thumbnails and output plates keep their document paint.

Apple’s public guidance informed the grouping of mutually exclusive choices, stable toolbar positions and emphasis on the action the user is most likely to take. The implemented graphics and widget layouts come from Vivid and its existing dependencies. [Toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars) · [Segmented controls](https://developer.apple.com/design/human-interface-guidelines/segmented-controls) · [Buttons](https://developer.apple.com/design/human-interface-guidelines/buttons)

[Surface-by-surface inventory](MACOS_UI_SURFACES.md) covers the 57 registered dockable panels, dynamically named library panels, all 170 declared dialog and supporting modules, and app-owned surfaces outside those registries. The inventory treats a sampled panel in a native window separately from end-to-end coverage of all its editing operations.

| View | Baseline | Refined |
| --- | --- | --- |
| Light design | [Window](../media/ui-refinement/before-light-design.png) · [AX tree](../media/ui-refinement/before-light-design.txt) | [Window](../media/ui-refinement/after-light-design.png) · [AX tree](../media/ui-refinement/after-light-design.txt) |
| Light output | [Window](../media/ui-refinement/before-light-output.png) · [AX tree](../media/ui-refinement/before-light-output.txt) | [Window](../media/ui-refinement/after-light-output.png) · [AX tree](../media/ui-refinement/after-light-output.txt) |
| Light agent | [Window](../media/ui-refinement/before-light-agent.png) · [AX tree](../media/ui-refinement/before-light-agent.txt) | [Window](../media/ui-refinement/after-light-agent.png) · [AX tree](../media/ui-refinement/after-light-agent.txt) |
| Dark design | [Window](../media/ui-refinement/before-dark-design.png) · [AX tree](../media/ui-refinement/before-dark-design.txt) | [Window](../media/ui-refinement/after-dark-design.png) · [AX tree](../media/ui-refinement/after-dark-design.txt) |
| Dark output | [Window](../media/ui-refinement/before-dark-output.png) · [AX tree](../media/ui-refinement/before-dark-output.txt) | [Window](../media/ui-refinement/after-dark-output.png) · [AX tree](../media/ui-refinement/after-dark-output.txt) |
| Dark agent | [Window](../media/ui-refinement/before-dark-agent.png) · [AX tree](../media/ui-refinement/before-dark-agent.txt) | [Window](../media/ui-refinement/after-dark-agent.png) · [AX tree](../media/ui-refinement/after-dark-agent.txt) |
| Print Settings | [Window](../media/ui-refinement/before-print.png) · [AX tree](../media/ui-refinement/before-print.txt) | [Window](../media/ui-refinement/after-print.png) · [AX tree](../media/ui-refinement/after-print.txt) |
| Detached Preferences | [Window](../media/ui-refinement/before-preferences.png) · [AX tree](../media/ui-refinement/before-preferences.txt) | [Window](../media/ui-refinement/after-preferences.png) · [AX tree](../media/ui-refinement/after-preferences.txt) |

The packaged release executable and `target/release/vivid` had the same SHA-256, `16673477e3c358e85c7a2a4439dc152fea057e4977dbc5c36ba89a500296c7b6`.

## Native window measurements

All 32 Design and Output combinations passed the toolbar bounds check. It used the actual macOS window size, persisted scale and the accessibility frames of Home, Design, Output, Search, Safe Mode and Connect Agent. The workspace switch was horizontally centred and level with Home in every case. The minimum gap between the measured controls was 4 pt at 100% and 5 pt at 125%. Search collapsed to its icon and retained its accessible name. Both **Add to Codex** and **Done** fit within the light 1440 × 900 and dark 860 × 600 agent review windows. [Window measurements](../media/ui-refinement/window-checks.csv)

| Appearance | 1440 × 900 | 860 × 600 |
| --- | --- | --- |
| Light, Modern | 100% and 125% | 100% and 125% |
| Medium Light, Modern | 100% and 125% | 100% and 125% |
| Medium Dark, Classic | 100% and 125% | 100% and 125% |
| Dark, Modern | 100% and 125% | 100% and 125% |

Each cell includes Design and Output, a screenshot and its corresponding accessibility tree. The working captures and individual element bounds are under `target/ui-refinement/after/`.

## Desktop interaction checks

The packaged release passed 82 desktop checks in a separate sweep. All 57 named panel registrations were opened. Each panel has a screenshot and a corresponding macOS accessibility tree. The remaining checks exercised command search, the tool drawer, the canvas context menu, keyboard opening and Escape dismissal with focus restored to Connect Agent, the artwork outline, expanded Nest and Bleed sections, Sheet dimensions, single and mixed selections, an overset-text preflight warning, and cancelling an unsaved-document prompt. The expanded Nest exposes named numeric fields for sheet width, sheet height, copies, copy spacing and edge margin. [Expanded Nest inspector](../media/ui-refinement/after-nest.png) · [Accessibility tree](../media/ui-refinement/after-nest.txt)

Native dialog coverage included New Document, Colour Picker, Print Settings, Document Setup, two-page PDF Import, Save PDF, Export As, Export for Screens and Preferences. The sweep also opened a floating Gradient panel, detached a document, restored a named layout, and switched to an alternate built-in workspace. An authenticated synthetic agent sent progress, received a stop request and reported the stopped and failed states in the desktop window. The scope is the desktop interaction and feedback; no external client registration was required.

The review used the actual app with a fresh profile. An initial automation click on a transitioning disclosure hit Export Cut Plate and opened the native save chooser. Repeating the sweep with the named macOS accessibility press produced a clean run of all 82 checks. No export was confirmed. The disposable input matched the source fixture byte for byte at exit, and every temporary control token was removed. The working screenshots, accessibility trees and per-check results are in `target/ui-refinement/sweep-after/`.

**Remaining macOS limitation.** Preferences opens and draws the new palette, but its title sits under the window traffic lights on both builds. The native accessibility tree exposes the detached Preferences window and window buttons while omitting its inner form. The separately floating Gradient window also exposes only its window node. Docked Gradient exposes its contents. The shared Preferences window and viewport accessibility adapter own this behaviour. The [known issue](../KNOWN_ISSUES.md) gives the acceptance check for an upstream fix. Specialist dialogs, selection variants and platform settings still awaiting individual native verification are identified in the [surface inventory](MACOS_UI_SURFACES.md).

## Reproduce

1. Build the application from the milestone branch with `cargo xtask bundle`. Copy `docs/vivid/media/m6-nested-sheet.vivid` to a temporary folder.
2. Launch `dist/Vivid.app/Contents/MacOS/Vivid --new-instance --safe-mode <fixture-copy>` with `VIVID_CONFIG_DIR` set to a different empty temporary folder for each case.
3. In Preferences → User Interface select the appearance and scale. Resize the window to the specified logical size and fit the artboard with Cmd+0. Switch to Output, open Sheet, then open Connect Agent. Compare against the paired evidence.
4. Focus Output and press Left. The focus moves to Design before activation. Press Return to switch. Open Connect Agent from the keyboard and dismiss it with Escape. The trigger regains focus.
5. For the panel sweep, activate each registration through `window.panel.dock` on the End side and `window.panel.activate`. Read the accessibility tree and compare the visible body. Use `window.panel.float` for a native floating panel and the Arrange menu for a detached document. The live review used a disposable authenticated connection whose read and write roots contained only the review artwork.
6. In Design, give two rectangles different fills and select them together. In Output, expand Nest to check right-aligned values, then open Sheet to inspect physical dimensions. Open New, Print Settings, PDF options and Export for Screens and dismiss each one without exporting or printing.

## Regression results

The full frontend library suite ran 3,808 tests. Of these, 3,798 passed. All ten failures below also failed on the M8 comparison run. The intermittent canvas worker failure seen in that run passed here. The new contrast and appearance-switching tests passed. The first implementation exposed compact-rail overflow, options-bar truncation, an effect-row drag regression and a field-edge contrast failure. Restoring the compact geometry contracts and increasing the dark field-edge contrast resolved all four on the full rerun. Every original test remains enabled.

- `canvas::tests::cmd_enter_ends_text_editing_and_keeps_the_text`
- `chrome::tests::the_app_bar_gives_up_its_right_hand_controls_in_order`
- `menus::tests::help_f1_opens_discover_without_a_document`
- `menus::tests::the_bar_starts_at_file`
- `palette::tests::a_dialog_opened_without_a_press_closes_a_flyout_the_drawer_and_a_menu`
- `palette::tests::rows_show_where_each_result_lives`
- `panels::variables::tests::the_data_set_box_refuses_an_empty_or_taken_name`
- `tests::picks::keyboard_shortcuts_export_text_writes_the_working_set_as_text`
- `tests::picks::the_window_stays_open_while_a_sheet_is_on_it`
- `tests::selectall::the_in_window_edit_menu_acts_on_the_field_it_was_opened_from`

Run the library comparison with `cargo test --locked -p vectorcraft-ui-egui --lib`. The local logs are `target/ui-refinement/final-tests.log` and `target/m8-sheet-ui-suite.log`. The WebAssembly compile check passed for all 25 packages in the repository gate. The crate layering gate found no violation among 30 crates.

All 13 frontend integration binaries ran, with 69 tests passing and two failing. The working-space colour picker failure is recorded in M0. Safe Mode’s plug-in isolation assertions pass up to the final title assertion, which expects the upstream name “VectorCraft” where the fork displays “Vivid”. Both integration failures reproduced in a separate checkout of the exact baseline `6a39536e2b`, including the “151” red field and the native title mismatch. The logs are `target/ui-refinement/integration-tests.log` and `target/ui-refinement/baseline-integrations.log`. All-target Clippy completed. Comparing the warning texts, files and multiplicities with the M8 Clippy output found the same 56 diagnostics across the dependency build and test targets.

Formatting, the frontend crate check, the brand check and asset attribution for all 444 files passed. The full workspace test suite and the platform release pipelines were outside this frontend comparison.

The artwork used for visual verification is synthetic. The split views, outlined selection, preflight overflow and agent activity captures use throwaway drawing state. Activity tests send deterministic progress, stop and failure messages through the real authenticated desktop endpoint. The operator's agent settings, documents and default profile are outside the test roots.

## Review correction · Output panel shortcuts

The right-hand strip reported in review was the inherited editor panel dock. A profile that named Output but omitted the dock opened with the generic editor layout. A workspace switch could then remember that layout under Output. The existing production inspector already contains Cut, Bleed, Nest and Preflight, alongside Sheet and Separations.

Restore the production layout when either the current Output dock or its remembered layout exactly matches the unmodified generic editor dock. Reuse the existing layout migration so manually arranged panel groups and named workspaces retain their settings. A synthetic profile reproduced the original column, including Brushes and Color Guide. Resetting Output in that isolated window demonstrated the intended layout through the native menu.

The 15 workspace tests and 15 docking tests passed. They include a regression starting with a missing dock, restoring a remembered editor layout across a workspace switch, and preserving a customised Output inspector. Formatting and crate layering passed. All-target Clippy produced the same 56 warning texts and locations by file as the preceding milestone build.

The full frontend library rerun passed 3,798 of 3,809 tests. Ten failures matched the preceding refinement build. The eleventh was the canvas worker interaction test, which failed again in isolation at the same assertion recorded in the M8 baseline. The logs are `target/ui-refinement/output-toolbar-full-tests.log`, `target/ui-refinement/output-toolbar-worker-retest.log` and `target/m8-sheet-ui-suite.log`.

The rebuilt macOS bundle opened the production inspector both from a profile specifying only Output and after switching from Design with the old editor dock saved for Output. Sheet, Separations, Cut, Bleed, Nest and Preflight were present. The design-panel icon column was absent in both captures. [Output screenshot](../media/ui-refinement/output-panel-shortcuts.png) · [Accessibility tree](../media/ui-refinement/output-panel-shortcuts.txt)
