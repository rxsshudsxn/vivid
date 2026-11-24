# M0 · VectorCraft foundation

Verified on 24 November 2026. The release desktop and CLI built and ran. Both MCP modes completed the editing and file workflows, and all ten 50,000-path performance budgets passed. Upstream CI stopped at Clippy. The [native test report](M0_TEST_RESULTS.md) lists the observed failures and reruns.

## Scope and fork identity

M0 is the operator-approved baseline for the unmodified macOS desktop, CLI and agent interfaces. Acceptance requires exercising the listed editing and interchange operations in the running desktop, verifying both MCP backends, recording the upstream gates and measuring release-build workloads. This record supersedes the proposed M1 baseline in the initial roadmap.

| Record | Value |
| --- | --- |
| VectorCraft fork point | `4fbca02f5bb2101e55c7598124a7d79a9f05ad08`, package version 0.24.1 |
| Vivid starting revision | `0fa1cceb8e80d0e31924de8a6d8b6e609f28d529`, documentation initialisation |
| Local milestone branch | `codex/vivid-m0-foundation` |
| Origin | `https://github.com/rxsshudsxn/vivid.git` for fetch and push. Remote main advertised the fork point on 24 November 2026. |
| Upstream | `https://github.com/storytold/vectorcraft.git` for fetch and push. Remote main advertised `18d2939ffccf68ac1aa66e78622461fcee0002d5` during M0. |
| Host | macOS 27.0.1 (26A434), Apple M4 with 4 performance and 6 efficiency cores, 24 GiB RAM. Rust 1.95.0 (59807616e), Cargo 1.95.0, Apple Command Line Tools. |

`git merge-base HEAD upstream/main` returned the fork point using the local tracking ref. `git diff --name-only upstream/main HEAD` at milestone start listed only AGENTS.md and the six initial Vivid documents. Read-only `git ls-remote --heads <remote> main` queries independently established the advertised remote tips. All M0 application evidence refers to the fork-point sources and lockfile.

## Future upstream integration

For an approved update, fetch upstream, record the old and candidate full SHAs, and inspect the range against the last integrated base. Review changes to Cargo pins, notices, native format, command schemas, automation and any fork-owned modules. Integrate the selected revision on a dedicated branch, preserving upstream ancestry and recording conflict decisions. Keep dependency upgrades and Vivid features in separate changes. Re-run the baseline workflows, migration fixtures, performance workloads and applicable gates against that branch. Record inherited failures using the same input on the selected upstream revision. Submit the result for review before merging or publishing.

## Repository, dependencies and licences

The upstream tree contains 3,192 tracked files. The root workspace and lockfile define builds. `.cargo`, `.config` and `.github` hold build aliases, test configuration and workflows. `crates/` holds 26 libraries, `apps/` the desktop, CLI and web entry points, and `xtask/` the gates and packaging helper. `assets/`, `examples/`, `contributors/`, `licenses/` and `docs/` carry resources, fixtures, credits, notices and engineering guidance. `packaging/` contains macOS, Windows, Linux, FreeBSD and web packaging. The current [layer table](../../../xtask/src/layers.rs) and Cargo metadata count 30 workspace members and 29 default members.

The locked macOS workspace graph, including development dependencies, resolves **584 packages** (30 workspace, 93 Git and 461 registry). All 584 declare a licence in Cargo metadata, across 37 distinct licence expressions. Reproduce with `cargo metadata --locked --filter-platform aarch64-apple-darwin --format-version 1`. This graph includes tests and build tools. A distribution inventory must filter for the actual shipped binaries and assets.

- The shared Craft codecs, PDF stack and framework resolve at `a4b6d3b6ca04a65d5972339b808d1049a14c7167`. The patched egui and winit families resolve at `f5025284445ea19c35f746d96fc0b75468b3f560` and `a517b3846ee8457d84ee4975110bfda6797c44dc`. The full lock also contains two winprint revisions and a transitive upstream VectorCraft revision (`6b3a6b8788ebcb420d69449199cbdf323888d27e`) for geometry/path operations. Check crate identity before passing types across these boundaries.
- The [MIT](../../../LICENSE-MIT) and [Apache](../../../LICENSE-APACHE) texts cover the workspace under its declared dual licence. Preserve [NOTICE](../../../NOTICE), [ATTRIBUTION](../../../ATTRIBUTION.md), the [asset ledger](../../../ASSETS.md) and the [third-party texts](../../../licenses). These cover font, icon, hyphenation, image codec and PDF resource terms. The [ArtCraft marks licence](../../brand/LICENSE-brand.txt) requires removal or replacement of its marks before distributing a modified product. M0 is a local baseline.
- The graph includes Unicode and font conditions, IJG, BSD/ISC and MPL-2.0 among its declarations. In particular, `colored 2.2.0` and `option-ext 0.2.0` declare MPL-2.0. Retain the distinctions between development tooling, runtime dependencies and bundled data when preparing release notices. The PDF backend narrative and the linesweeper entry in NOTICE name historical revisions. Use Cargo.lock for current package identity and retain provenance notices.

## Implementation assessment

| Area | Source finding and consequence |
| --- | --- |
| Document and IDs | [Document](../../../crates/doc/src/lib.rs) owns artboards, layer trees and resources. [ID allocation](../../../crates/doc/src/document.rs) uses a document-local u64 counter. On load, `fix_next_id` raises the counter above existing IDs and repairs missing or duplicate IDs in stored resource art. Resolve an ID within its document. Copy, paste, import and undo need explicit reference handling. |
| Symbols and linked instances | A [symbol instance](../../../crates/doc/src/node/kind.rs) carries a symbol name and affine transform. [Symbol lookup](../../../crates/doc/src/symbols.rs) resolves shared definition art and measures nested instances. Linked external files have their own [resource model](../../../crates/doc/src/links.rs). Neither relationship alone identifies an arbitrary source node for production. |
| Clipping groups and compound paths | Groups and layers may designate their first stored child as a mask. [Clip handling](../../../crates/doc/src/node/clip.rs) accounts for path and compound geometry. Compound nodes retain editable child paths, a fill rule and the parent appearance. Preserve holes, mask transforms and order when deriving physical boundaries. |
| Offset operations | [Path offsets](../../../crates/pathops/src/offset.rs) combine curve stroking and bounded planar arrangement with joins, tolerance and complexity limits. Expose the input class, join policy and failure reason when reusing this for physical work. |
| Colour and spot inks | [Colour management](../../../crates/color/src/cms.rs), document profiles, [ink handling](../../../crates/doc/src/inks.rs) and [PDF spot support](../../../crates/pdf/src/lab_spot.rs) carry information beyond display RGB. Track an output ink by identity and separation, including its alternate colour. |
| PDF export | The [PDF writer](../../../crates/pdf/src/export.rs) and [PDF/X checks](../../../crates/pdf/src/pdfx.rs) handle output settings, page boxes, profiles and standard-specific constraints. The [preflight report](../../production-preflight.md) documents its narrower coverage. Inspect delivered files independently for each approved production target. |
| Commands and MCP | [Session::execute](../../../crates/engine/src/session/execute.rs) dispatches [registered commands](../../../crates/engine/src/cmd.rs) by ID. Each command declares its parameters, availability and handler. Tools and UI adapt gestures to edits. The [MCP catalogue](../../../crates/mcp/src/tools/definitions.rs) offers command discovery, batches, inspect, render and file operations. Its [backend](../../../crates/mcp/src/backend.rs) dispatches to a local session or authenticated loopback desktop. Use an explicit mode to establish which document changed. |
| Undo and redo | [History](../../../crates/engine/src/history.rs) stores structurally shared document and selection snapshots under a memory budget. Derived production state must participate in the same edit and history accounting. |
| Background work | Desktop [save/export workers](../../../crates/ui-egui/src/background.rs) process snapshots, report progress and deliver results to the UI. The [render worker](../../../crates/ui-egui/src/render_worker.rs) is separate. New long-running commands need explicit cancellation and revision checks across desktop and headless callers. |
| Save and recovery | The [native adapter](../../../crates/format/src/lib.rs) supports legacy envelopes, retained foreign data and atomic writes. It rejects newer envelope versions. The inner document version has separate migrations and is not an equivalent compatibility check. [Recovery](../../../crates/engine/src/cmd/recovery.rs) stores a native snapshot, metadata and shared image blobs under a locked desktop recovery area. Include production links in native serialisation and test interrupted writes, reopen and recovery. |

## Proposed native integration

| Feature | Owning layer and first contract to test |
| --- | --- |
| Production Panels | Add panels in `ui-egui` using existing docking, theme, focus and accessibility machinery. Have panels query the engine and invoke registered commands. Verify equivalent document changes using MCP and CLI. |
| Output Layouts | Keep versioned layouts in `doc`, with source references, instance placements, stock and physical units. Resolve them through the engine. Test two placements of one source through rename, duplication, deletion, undo, save and recovery. |
| Cut | Resolve visible eligible source geometry with its transforms, masks and fill rule. Use `geom` and `pathops` for contours. Persist parameters and source identity. Test holes, winding and rejected inputs before exporting a named cut separation. |
| Bleed | Use native offsets for the coverage boundary and apply a content-specific coverage policy. A larger boundary alone cannot supply missing image pixels. Check coverage at corners and inside clipped artwork, then check the exported page boxes. |
| Nest | Run a deterministic placement solver on a bounded snapshot away from the UI thread. Use resolved cut footprints, explicit clearance, stable ordering and allowed rotations. Commit one undoable layout only if the input revision is current. Report unplaced quantities and test cancellation. |

The renderer, exporters and agents should consume the same resolved layout. Keep physical geometry free of egui dependencies. M0 introduces no production schema, panel or solver.

## Reproducing the build and launch

From the repository root on macOS, use the locked workspace and both default-feature binaries. The repository's thin-LTO release profile is the reference for timings. The optional external craft-fonts checkout was omitted.

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo build --release --locked -p vectorcraft -p vectorcraft-cli
cargo xtask bundle
mkdir -p target/m0/live target/m0/headless target/m0/profile
export VECTORCRAFT_CONFIG_DIR="$PWD/target/m0/profile"
dist/VectorCraft.app/Contents/MacOS/VectorCraft --new-instance
```

For a live agent run, set up the following temporary local token in the desktop terminal. In the MCP terminal export the same file path and configuration directory. Keep the token outside both automation roots and remove its file after quitting both processes.

```sh
export VECTORCRAFT_CONTROL_TOKEN_FILE="$PWD/target/m0/session-token"
(umask 077 && set -C && openssl rand -hex 32 > "$VECTORCRAFT_CONTROL_TOKEN_FILE")
```

Start the desktop with the first command below and the MCP client process with the second, in a different terminal. The server takes both file roots on the desktop in remote mode. For a separate headless session, use the third command with the roots on the CLI process.

```sh
target/release/vectorcraft --new-instance --control 27896 \
  --automation-read-root "$PWD/target/m0/live" --automation-write-root "$PWD/target/m0/live"
target/release/vectorcraft-cli mcp --connect 127.0.0.1:27896
target/release/vectorcraft-cli mcp --headless \
  --automation-read-root "$PWD/target/m0/headless" --automation-write-root "$PWD/target/m0/headless"
```

MCP uses newline-delimited JSON-RPC on stdio. Send `initialize` with protocol version `2025-06-18`, then `notifications/initialized`, `tools/list` and `tools/call`. For example, call `command_run` with `{"id":"file.new","params":{"width":320,"height":240}}`, then `doc_inspect`. Identify the backend using the CLI stderr banner and confirm the same document UID and edit in the running desktop. The older upstream control-protocol introduction predates token authentication.

## Desktop, CLI and agent results

The default-feature desktop and CLI release build completed in 40 min 11 s, including dependency fetches. The upstream `xtask bundle` produced `dist/VectorCraft.app`. Both executables are arm64 Mach-O. The bundled desktop SHA-256 is `1527a9d553361c9ae70da2976f5441726e5cfd2e39df223950fb72036c3387e7`, and the CLI SHA-256 is `563982b224ed13ff6760aadcd9850ac1c537b7297921554a00b750d8963a02bf`. The desktop build warned about unused `discard_marked_text` in `apps/vectorcraft/src/app.rs:235`. Cargo also reported unused egui_demo_lib, egui_inspection and egui_system_font_provider patches.

Run `dist/VectorCraft.app/Contents/MacOS/vectorcraft-cli --version` to identify the bundled CLI. The CLI reported 0.24.1. `info examples/feature-sheet.vectorcraft` read four artboards. `commands` returned 1,605 entries, including 522 marked UI-only. A separate stdio client negotiated MCP 2025-06-18 and listed 33 tools in both explicit modes. The sequence below ran in a headless session and again through MCP against the actual macOS bundle. Each used a fresh fixture directory. The opener returned an empty warning list for each exchange fixture. Desktop verification used command-level edits through the native session, with a window capture and accessibility inspection.

| Check | Reproducible input | Observation |
| --- | --- | --- |
| Document and shape editing | `file.new` at 320 × 240 pt, `layer.new` named M0 artwork, rectangle at (30, 35) sized 160 × 105 pt, fill `#2574aa`, move by (15, 10) | Inspection returned (45, 45) with the original width and height. |
| Path editing, undo and redo | `path.create` with `M40 60 L130 45 L155 125 L40 135 Z`, then `path.moveAnchor` moving anchor 0 to (20, 65) | Left bound went from 40 to 20 pt, back to 40 after undo, then to 20 after redo. |
| Clip, layers and artboards | Select the rectangle and path, run `object.clippingMask.make`, then `artboard.new` at (350, 0) sized 180 × 140 pt | Two layers and two artboards. Clip Group 5 contained the original nodes 3 and 4. |
| Native save and reopen | `save_file` with `compress:false`, `file.close`, then `open_file` | 30,738-byte file. A new session document UID had the same inspected layer tree, IDs and artboard records. |
| SVG export and import | Export artboard 0 and open the emitted SVG | 577 bytes. XML contains the 320 × 240 viewBox and edited contour in a clipPath. Reimport reported five objects. |
| PDF export and import | Export artboard 0 and open the emitted PDF | 2,158 bytes, four objects on reimport. Independent `pdfinfo` inspection reported one 320 × 240 pt page, PDF 1.7. |
| Illustrator import | Save the two-artboard document with `file.saveAs`, `format:"ai"`, `options:{"aiVersion":"7"}`. Open the first per-artboard file. | The locally generated 5,429-byte legacy AI input carried PostScript and Illustrator directives. Reimport reported format `ai` and five objects. Coverage is limited to this synthetic legacy case. |

In the final live run the new document was UID 8 and the reopened document was UID 9. A second authenticated TCP client queried `document.inspect` directly and matched UID 9, all five objects and the complete layer tree reported by MCP. The inspected window capture shows the blue rectangle constrained by the four-sided mask. Queries against the same frame's accessibility tree returned Selection Tool (toggled button), Layers (tab), Artboards (group) and Properties (tab panel). The raw capture and node descriptions remain in `target/m0/live/verified/desktop.png` and `access.json` beside the local fixtures. A screenshot requested without a path tried to write `window.png` outside the confined directory and was refused. Supplying a path inside the write root to `ui.screenshot` succeeded.

## Release performance baseline

Measurements used the built CLI on the M4 host after compilation stopped. The three commands ran sequentially. Times are milliseconds. The synthetic suite reported 10 cores and load average 3.2. Timings are a local comparison point for future runs on similar hardware.

```sh
target/release/vectorcraft-cli perf --paths 50000
target/release/vectorcraft-cli perf --paths 1000 --native-io --artboards 2
target/release/vectorcraft-cli bench examples/neon-drive.vectorcraft --size 2880x1800 --iters 5
```

| 50,000-path workload | Measured | Upstream budget |
| --- | ---: | ---: |
| Fit page, 2880 × 1800 | 41.43 | 100 |
| Pan refresh | 43.40 | 100 |
| 400% zoom | 11.84 | 16 |
| Hit test per click | 0.05 | 2 |
| Native save / open | 40.39 / 131.66 | 300 each |
| SVG export | 98.99 | 500 |
| Unite 1,000 paths | 31.39 | 150 |
| Handle / segment drag, 5,000-anchor path | 0.73 / 0.61 | 8 each |

On the 91-node example, the warmed renderer averaged **2.8 ms/frame** with 8 worker threads and **7.2 ms/frame** in the zero-worker configuration. Both drew 84 objects. The two-artboard application I/O workload used 1,000 synthetic paths, one warmup and five samples. Its medians exclude disk I/O.

| Native save configuration | Save | Open | Bytes |
| --- | ---: | ---: | ---: |
| Default, with PDF | 14.72 | 4.46 | 938,145 |
| PDF disabled | 3.79 | 3.64 | 653,367 |
| Preview and gzip, with PDF | 26.12 | 4.85 | 394,582 |
| Preview and gzip, PDF disabled | 13.00 | 3.74 | 207,121 |

## Upstream quality gates

Build inputs, including tests and lint configuration, matched the fork point. The CI driver was run with two Cargo jobs, incremental compilation disabled and dev/test debug info disabled to limit disk use. Cargo uses its built-in test runner on this host. The optional external corpus directory was absent. Some upstream tests return successfully when their corpus is absent, so their harness totals do not measure coverage of those samples. No test filters, lint overrides or source changes were used to obtain the CI result.

| Gate | Result observed on macOS |
| --- | --- |
| `cargo xtask ci` | Failed at workspace Clippy after formatting passed. The driver skips all later stages after its first failing stage. |
| `cargo fmt --all -- --check` | Passed independently and inside CI. |
| `cargo xtask assets`, `brands`, `cursors` | Passed independently. All 368 checked asset files have ledger entries. |
| `cargo xtask pdf-deps` | Passed independently. Shared PDF dependency and patched backend revisions match. |
| `cargo xtask ui-commands --check`, `layers` | Passed independently. The generated command catalogue matches, and all 30 members satisfy the layer rules. |
| `cargo xtask wasm` | Passed independently for the upstream wasm-safe set and web app using the installed wasm32-unknown-unknown target. |
| Build tooling and font feature graph | All 84 `cargo test --locked -p xtask` tests passed. The four upstream feature-tree comparisons for UI and MCP passed with default features enabled and disabled. |
| Without bundled fonts | The text embedder test and UI font-installation test each passed with `--no-default-features`. The intervening UI Clippy command failed on the two pathops and four trace findings listed below. |
| Native workspace tests | All 104 targets exercised. The 103 with complete results recorded 24,336 passed, 23 failed and 55 ignored upstream. The import robustness harness aborted after 210 of 251 cases passed. Its partial counts are separate. See the [full test results](M0_TEST_RESULTS.md). |
| Workspace doctests | All 26 reported library targets completed. Cargo discovered zero runnable documentation tests. |
| Translation inventory | The UI library’s `i18n::tests::untranslated_report` completed and emitted its catalog report. This gate permits missing translations. |

### Inherited Clippy findings

Reproduce with `cargo clippy --workspace --all-targets --keep-going -- -D warnings` using Clippy 1.95.0. The ten unique diagnostics below also affect dependent targets. Cargo reported some again for the same crate's library tests. The unmodified files and lockfile are identical to the fork-point tree.

| File under `crates/` | Locations | Diagnostic |
| --- | --- | --- |
| `color/src/oklab.rs` | 54, 72 | Nonminimal boolean expression and needless range loop, respectively |
| `trace/src/logo/pipeline.rs` | 550 at columns 16 and 29 | Two nonminimal boolean expressions |
| `trace/src/subpixel.rs`, `trace/src/raster.rs` | 367 and 255, respectively | Nonminimal boolean expressions |
| `pathops/src/addons/pathtools/bridge.rs`, `pathops/src/addons/stencil.rs` | 301 and 91, respectively | Nonminimal boolean expressions |
| `js/src/heap.rs`, `js/src/xml.rs` | 684 and 356, respectively | Collapsible match and nonminimal boolean expression, respectively |

## Review boundary

M0 establishes a working local macOS and agent baseline with inherited failures. All 23 failing assertions were in the egui library or its working-colour picker integration test. The separate import robustness run aborted before 41 cases had a reported outcome. No new application failures were attributable to the M0 change. The milestone changes documentation only, and the sources, tests, build configuration and lockfile used for verification match the recorded VectorCraft fork point.

The exchange checks used locally generated artwork. The PDF check covers one ordinary page, and the AI check covers a legacy version 7 file. Production print certification, broader third-party file compatibility and crash-recovery testing remain outside this runtime evidence. Recovery and proposed production features are covered by the source assessment above.

The verified bundle is at `dist/VectorCraft.app`. The live and headless fixtures, accessibility observations and raw logs are local build artifacts under `target/m0/`. The temporary live token was removed after the authenticated test session ended. Further milestone work requires operator approval.
