# Studio Grotesk interface

## Scope and acceptance

Apply the approved Studio Grotesk finish and Soft Native input fields to Home, Design and Output. The macOS interface should use a regular grotesk face with stronger headings, neutral primary actions and selection, and a distinct keyboard focus ring. Editable fields should have a softer radius than buttons. Respect the active appearance, density and text scale.

Verify a release macOS bundle with all three workspaces open in light and dark appearance, check the corresponding accessibility trees, and compare UI regressions with the project Home baseline.

## Implementation

The macOS interface resolves Helvetica Neue Regular and Bold by PostScript name from the installed font collection. Existing glyph fallback covers other scripts and keyboard symbols. Production documents continue to resolve their requested artwork fonts through the document text engine.

Home, Design and Output share the new Craft size tokens. Primary actions use dark ink on Paper and reverse in dark appearance. Fields have 7 pt corners, a recessed neutral surface and a separate focus outline. Home's project heading uses the display type role. Inherited and custom editor workspaces retain their compact toolbar measurements so additional actions fit.

## Reproduce the desktop review

1. Run `cargo xtask bundle` on macOS. Open `dist/Vivid.app` using an isolated Vivid profile.
2. In Modern appearance, choose Light. Inspect Recent projects and Project folders on Home. Open a native drawing with a prepared sheet and choose Design. Fit the drawing to the window.
3. Choose Output, fit the sheet, select a piece, and choose Cut in the job inspector. Inspect its spot name, offset and apply action. Repeat in Dark with the same drawing and window dimensions.
4. For each view, capture the app window and inspect its macOS accessibility tree. Window controls, focus state and field names should remain available as appearance changes.

The review build uses Cargo's release profile with thin LTO disabled, optimisation level 1 and 64 codegen units to reduce local build pressure. The equivalent build command is:

```sh
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_OPT_LEVEL=1 \
  CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64 CARGO_BUILD_JOBS=4 cargo xtask bundle
```

## Desktop evidence

Six captures of the running Vivid.app are in the private `local-evidence/studio-grotesk/` directory. Each 2880 × 1800 PNG has a corresponding `.ax.txt` accessibility tree. The paired images present the same workspace in Light and Dark.

| Workspace | Captures | Observed controls and content |
| --- | --- | --- |
| Home | `light-home.png`, `dark-home.png` | Projects heading, recent file list, sort selector, folder locations, neutral New project action. The accessibility tree contains no editing toolbar. |
| Design | `light-design.png`, `dark-design.png` | Original kit arrangement fitted to the artboard, Properties, Units, Preset and Fill controls. |
| Output | `light-output.png`, `dark-output.png` | K06 selected among 29 pieces on a 1230 × 1726 mm sheet. The inspector exposed the Spot ink text field, Cut offset incrementor and Apply cut button. |

The captures used temporary profiles and private native copies. Native artwork and screenshots remain outside Git. The initial build and test run was interrupted under storage pressure. The completed bundle and subsequent checks use the rebuild in the ignored verification directory.

## Regression results

The final frontend library run passed 3,799 of 3,809 tests. The ten failing test names match the ten listed in the [macOS UI refinement report](MACOS_UI_REFINEMENT.md#regression-results). The previously intermittent canvas worker test passed. The private verification log is `local-evidence/studio-grotesk/verification/tests-final.log`.

During implementation, the existing input-method tests caught a one-frame delay retiring the hidden document editor when switching to Home or closing a document. Both passed on the isolated pre-change baseline at `e734d89b34`. The frontend now preserves marked text and requests another layout pass when the active editor disappears mid-composition. Both tests passed individually and in the final suite.

Formatting, brand checks, asset attribution and crate-layer checks passed. All-target frontend Clippy completed with existing warnings. The full workspace test suite was outside this frontend verification.
