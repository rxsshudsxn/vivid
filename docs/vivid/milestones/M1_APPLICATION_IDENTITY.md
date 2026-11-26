# M1 · Application identity and brand system

25 November 2026. Dedicated branch `codex/vivid-m1-application-identity`, based on the completed M0.1 commit `31f62cf356`. The operator approved M1 application identity and reserved the comprehensive interface redesign for M2 and agent interaction for M3.

## Scope and baseline

M0 verified the Rust desktop, CLI and MCP implementation. M0.1’s conditional recommendation permits identity work. The D05 default-import discrepancy, D06 print-reference limitation, PDF traversal failure and unverified agent approval cases remain release risks. The D01 raster follow-up is deferred. This milestone changes application identity, local storage, theme and native extension. The existing document schema, command registry and image payload representation remain the basis of native files.

Acceptance requires a macOS bundle and Finder registration, a new profile, separate live agent credentials and address, explicit file roots, native round trips, legacy and Illustrator opens, SVG and PDF exchange, undo and redo, actual window captures and a user-approved icon.

## Build and launch

From the repository root on macOS with the M0 Rust toolchain and Xcode command line tools:

```sh
cargo build --locked --release -p vectorcraft -p vectorcraft-cli
cargo xtask bundle
open dist/Vivid.app
dist/Vivid.app/Contents/MacOS/vivid-cli --version
```

Cargo retains the upstream package names. The bundle executable is `Vivid`, the standalone desktop executable is `vivid`, the CLI is `vivid-cli`, and MCP initialize identifies the server as `vivid-mcp`. The macOS bundle identifier is `app.vivid.desktop`; Finder’s owned document type is `app.vivid.desktop.document`. VectorCraft and DrawCraft files are alternate associations.

The macOS profile is `~/Library/Application Support/Vivid`. Preferences, recent files, recovery, libraries, the single-instance rendezvous and logs use this profile. `VIVID_CONFIG_DIR` selects an isolated profile; `VIVID_NO_PREFS` is for ephemeral verification. Launching a new Vivid profile does not import VectorCraft or DrawCraft preferences. Subtle uses its own `app.subtle.desktop` bundle. The local macOS packaging target writes `dist/Vivid.app` beside the upstream bundle.

The default `.vivid` extension uses the existing v4 envelope. Keeping its established magic, generator compatibility and document version avoids a serialization migration. Opening a newer inner document schema is refused before migration. Preserve the original source when importing artwork; Save As writes a new native file. Explicit exports continue to use the format registry.

## Connect Codex

Choose an existing artwork directory and a local token file readable only by the current user. The desktop and Codex must use the same path and folder scopes. For example, from the repository root on macOS:

```sh
vivid_art="$PWD/local-fixtures"
vivid_out="$PWD/local-evidence"
vivid_token="$HOME/Library/Application Support/Vivid/control-token"
vivid_cli="$PWD/dist/Vivid.app/Contents/MacOS/vivid-cli"
mkdir -p "$vivid_out" "$(dirname "$vivid_token")"
(umask 077; set -C; openssl rand -hex 32 > "$vivid_token")
dist/Vivid.app/Contents/MacOS/Vivid --new-instance --control 17979 \
  --control-token-file "$vivid_token" \
  --automation-read-root "$vivid_art" --automation-read-root "$vivid_out" \
  --automation-write-root "$vivid_out"
```

Create the token once. In a second terminal with the same variables, register the local executable. The configuration stores the token file path.

```sh
codex mcp add vivid --env "VIVID_CONTROL_TOKEN_FILE=$vivid_token" -- \
  "$vivid_cli" mcp --connect 127.0.0.1:17979 \
  --automation-read-root "$vivid_art" --automation-read-root "$vivid_out" \
  --automation-write-root "$vivid_out"
codex mcp get vivid
```

Start a new Codex session. Use document inspection to check the active document title and UID before editing. A headless session uses the same executable with `mcp --headless` and its own explicit read/write roots. Explicit live mode reports a connection failure if the desktop is unavailable.

## Distribution

The macOS updater uses Vivid’s fork repository and bundle identity. The development desktop starts with automatic release checks off. Manual checks target the fork. Upstream credits, legal notices and compatible resource URI schemes retain their names. The release scripts support local ad-hoc signing. The inherited release workflow runs only in the upstream repository. Vivid public release, signing identities, notarization and cross-platform installers require separate release review. The desktop and CLI entry points inspected contain local diagnostic logging and an optional network update client. No analytics service was added.

## Verification and visual approval

The [design system](../DESIGN_SYSTEM.md) and [brand sheet](../BRAND.md) document the palette, component foundations, wordmark and three icon candidates. Build, native window, connection and regression results are recorded here as verified.

| Check | Observed result |
| --- | --- |
| macOS registration | Launch Services selected Vivid.app for the synthetic `Studio.vivid` document. Vivid and the M0 VectorCraft bundle ran concurrently as regular Dock applications under `app.vivid.desktop` and `ai.storyteller.vectorcraft`. Subtle was independently registered under `app.subtle.desktop`. Automatic approval review declined launching Subtle under the repository’s clean-room rule. Its Launch Services registration was verified without operating it. |
| Desktop identity | The accessibility tree named the application Vivid, its window “Studio.vivid — Vivid”, and its menu items About Vivid, Hide Vivid and Quit Vivid. An isolated profile wrote its own configuration and logs. An initial launch exposed a Medium Dark fallback in UI preference restoration. The UI default now uses the same Light setting as the engine. |
| Headless interoperability | MCP initialized as `vivid-mcp` with protocol 2025-06-18 and 33 tools. Shape and anchor edits, undo and redo, clipping, two artboards, and a native save/reopen passed. The native test file was 30,741 bytes. SVG, PDF and AI samples reopened. A four-artboard VectorCraft file kept its original hash after Save As. One private AI fixture opened with 1,233 objects. The M0.1 fidelity qualifications still apply. |
| Codex | A temporary Codex app-server configuration called `doc_inspect` through headless Vivid and returned a document UID and one artboard. The check used no model turn and made no persistent configuration changes. |
| Format | All 43 native-format library tests passed, including rejection of an unsupported future document schema. |
| MCP library | All 185 tests passed on macOS with loopback sockets available. |
| Palette | The shared Craft theme parser resolved the checked-in definition as “Vivid Studio”. |

The operator selected **A · Monogram** and then requested the folded-ribbon language of Subtle. After the [two-finish review](../media/ribbon-review.png), the operator specified Subtle’s ribbon treatment in a V shape. The [flat construction](../media/ribbon-v.png) established the fold. After supplying the full-size reference, the operator explicitly approved the [dimensional ribbon V](../../../assets/vivid/app-icon.png) for the application.

The M1 screenshots use an [original synthetic test drawing](../media/studio-proof.svg). To recreate the document from the repository root:

```sh
mkdir -p target/m1-proof
dist/Vivid.app/Contents/MacOS/vivid-cli convert docs/vivid/media/studio-proof.svg target/m1-proof/Studio.vivid
open -a "$PWD/dist/Vivid.app" "$PWD/target/m1-proof/Studio.vivid"
```

Regenerating the approved icon produced byte-identical 128 and 512 pixel PNGs and ICNS. The asset, brand and crate-layer gates passed, as did all 84 xtask tests and the macOS property-list syntax check.

### Actual macOS windows

A new profile started in Light and saved that preference. A separate Dark profile used neutral charcoal surfaces. On normal exit the isolated configurations persisted Light and Dark respectively. macOS captured the 2880 × 1800 Vivid window in each appearance. The About menu opened the branded dialog with the descriptor, version 0.24.1 and upstream attribution. Accessibility inspection identified the document window and the About dialog. Both appearances use the same document fitted to the window. On 26 November the release bundle with the approved ribbon was launched again for all three captures. The accessibility tree identified the About dialog, and byte inspection of the executable found both approved PNG sizes. Its resource ICNS matched the checked-in ICNS byte for byte.

[Light window](../media/m1-light.png) · [Dark window](../media/m1-dark.png) · [About dialog](../media/m1-about.png)

### Live agent verification

With the operator’s temporary M1 token, a real Codex app-server session connected to the running desktop over the loopback control channel. Its `doc_inspect` call returned UID 2 and two artboards. An independent control request and MCP inspection agreed on the active document’s UID and five objects. A client offering a different read root was refused before serving tools.

Through live MCP, object edits, path edits, undo and redo, clipping, native save and reopen, legacy save-as without source changes, and SVG/PDF/AI exchange passed. The representative AI file again opened with 1,233 objects. Live screenshot and accessibility lookup passed with Vivid in the foreground. The first screenshot attempt with the window in the background timed out after eight seconds. Bringing the same app forward and repeating the workflow succeeded.

A separate headless launch refused missing roots and a scoped launch refused permission-granting plug-in flags. The Codex checks used a temporary registration.

Launch Services registered the revised bundle. The [128 px Finder icon](../media/m1-finder-icon.png) is the image returned by macOS for the application, including the platform’s edge treatment. Its two pearl faces and softly lit pink turn match the approved image.

### Regression scope

The M0 reference remains 24,336 passed, 23 failed and 55 ignored, with 10 inherited Clippy diagnostics. M1’s native-format library and packaging suites passed (43 and 84 tests), as did all nine macOS desktop entry-point integration tests. The first CLI suite run passed 38 of 40 tests. It exposed a missing scope summary on stderr and a help assertion that still expected the previous default extension. The CLI reports its configured roots again and the test checks both native extensions. Rerunning the 40 integration cases against the final release CLI passed all 40. The rebuilt CLI also repeated the full headless editing and file-exchange check.

The expanded run covered every engine and egui library case. The table counts unique cases after rerunning failures against the corrected build. Workspace-wide regression parity remains unverified.

| Library | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Engine | 8,359 | 0 | 15 |
| egui frontend | 3,767 | 22 | 0 |
| Native format | 43 | 0 | 0 |
| MCP | 185 | 0 | 0 |

The first engine run had 34 failures. All 34 and the new source-preservation regression passed on the rebuilt executable. The plug-in instruction-budget case timed out with an unoptimized Wasmi interpreter and passed with Wasmi at optimization level 2. Its instruction and time limits stayed in force. The egui batch run initially had 30 failures. Eight passed on targeted reruns. The other 22 match the [M0 egui library cases](M0_TEST_RESULTS.md#failing-test-cases) by name. M0's separately failing colour-picker integration target was outside this library run.

Ordinary Save returned native data for copies of SVG, PDF and VectorCraft documents while their source bytes stayed identical. Explicitly editing attached arrowhead, bevel and New Document profile resources still saved to those resources. All 52 associated editing and source-protection checks passed. The native Place filter includes `.vivid`. The macOS application menu retained the literal Vivid name across 20 languages, including languages with a translation for the colour adjective “vivid”.

Run the library checks from the repository root with `cargo test --locked --lib --no-fail-fast -p vectorcraft-engine -p vectorcraft-ui-egui -p vectorcraft-format -p vectorcraft-mcp` on macOS. For this comparison, the early run hit a shared-volume limit below 1 GiB. After recovering M1 compiler scratch space, the UI harness ran from its crate directory in batches of at most 45 exact case names. The engine used an unoptimized test profile with reduced debug data. Its final targeted rerun optimized the four Wasmi packages at level 2.

Changed-package Clippy with all targets, `--keep-going` and `-D warnings` stopped at the same ten diagnostic locations recorded in [M0](M0_FOUNDATION.md#inherited-clippy-findings). They originate in color, pathops, trace and js. Dependent packages did not all reach linting. Formatting, asset provenance, brand strings, cursor coverage, crate layering, PDF dependency pins, the generated UI command catalogue and the macOS property list passed.

The approved icon uses the exact raster the operator reviewed. Its [editable vector construction](../../../assets/vivid/ribbon-dimensional.svg) is a separate, resolution-independent interpretation of the silhouette and lighting.

The approved raster SHA-256 is `a23f8c383ccc205e4608dea101ed090b5ba60f53552137ee46bf1e587446bf6f`. Packaging scales that image and normalizes the near-opaque tile interior for macOS. Both embedded PNG sizes have transparent corners and an opaque centre.

### Final bundle verification · 26 November

The release bundle built from the M1 implementation at `a096d7c8d5` reported version 0.24.1. Its property list passed validation, its ICNS matched the approved resource, and both embedded PNG sizes matched the generated images. All nine desktop and 40 CLI entry-point tests passed against the packaged executables. The final bundle passed the native, legacy, SVG, PDF and Illustrator workflow in both headless and live mode. Codex independently inspected document UID 1 with one artboard headlessly and UID 6 with two artboards in the foreground desktop.

The M0 and M1 release CLIs each passed all ten unchanged performance budgets on the 50,000-path scene, back to back on the same ten-core Mac at a reported load average of 5.2. An earlier run during compilation exceeded four budgets. Reproduce with `dist/Vivid.app/Contents/MacOS/vivid-cli perf --paths 50000`.

| Operation | M0 | M1 | Budget |
| --- | ---: | ---: | ---: |
| Fit page render | 40.65 ms | 39.72 ms | 100 ms |
| Render at 400% zoom | 11.94 ms | 12.62 ms | 16 ms |
| Native save | 38.26 ms | 38.42 ms | 300 ms |
| Native open | 122.78 ms | 121.14 ms | 300 ms |
| SVG export | 95.37 ms | 94.73 ms | 500 ms |

### Home hover and Dock sizing · visual review

The operator reported shimmering when crossing Home controls and an oversized Dock tile. In an isolated macOS window, the New button and Letter template retained their accessibility bounds while their paint changed after pointer entry. Home now paints its hover highlight immediately. A regression test enters a Learn button and a template tile under full system motion, checks that each visibly highlights, then compares the first hovered frame with the settled frame. All 12 Home tests passed. Formatting, asset attribution and brand checks passed. Package Clippy completed with warnings in other source files.

In the rebuilt release, all nine macOS captures of each hovered control had identical pixels inside its accessible bounds, starting with the first capture after pointer entry. In the earlier build the first capture of each control differed from its settled appearance.

The macOS icon packager now adds transparent space around the runtime PNG. The visible charcoal tile changed from 126 px to 103 px at the centreline of the 128 px icon and from 503 px to 413 px at 512 px. The release executable contained both generated PNGs. Finder added a second surround in a trial that also inset the ICNS. The final bundle uses the original ICNS, verified byte for byte, and Finder again rendered a single charcoal tile after refreshing the bundle registration. The approved master retains the SHA-256 recorded above.
