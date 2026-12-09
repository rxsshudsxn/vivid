# M4 · Linked cut contours

The operator accepted M3 and authorised M4 on 27 November 2026. The milestone branch is `codex/vivid-m4-cut`, based on `59c4a68e4301c0665ddbf75a6647c11c528c2fff`. The baseline check ran on Apple silicon, macOS 27.0.1 (26A434).

The operator accepted M4 at `d442ebe7d7` on 29 November 2026.

## First cut workflow

A designer selects the boundary to manufacture, switches to Output and previews its cut centreline at physical size. Editing the original must update the cut, including after saving and reopening. The exported plate must preserve the preview’s curves and scale.

The first supported contour is a single closed native path with line or cubic segments, selected directly or as a clipping group’s mask. An opening onto the outside edge can be part of that closed outline. Open centreline paths, interior holes represented by separate subpaths and compound objects remain outside this scope. Never close a gap, trace visible pixels or choose the bounding rectangle as a substitute.

**Placement decision.** The operator chose one contour linked in place to the selected boundary. Separate Production Panels and their placement, duplication and sheet-assignment rules are deferred. [Decision record](../DECISIONS.md)

## Implementation and acceptance

| Task | Evidence required |
| --- | --- |
| Resolve the chosen source | Use its document-local node ID. Check closure, finite geometry, unsupported appearance and clipping context. Reject unsupported selections with an explanation. |
| Persist the relationship | Specify migration and compatibility. Verify rename, transform, path editing, duplication, deletion, undo, redo, native reopen and recovery. An unresolved source must be visible before export. |
| Preview in Output | Render the resolved centreline on the same document. Preserve source colour and appearance. Cancelling the operation must leave artwork and history intact. |
| Export a cut plate | Use the same resolved geometry. Independently inspect the named spot ink, painted paths, sheet dimensions, coordinates and cubic control points in the delivered PDF. Record measured differences in points and millimetres. |
| Verify normal entry points | Exercise the registered command through the app, CLI and MCP. Build and launch the macOS app, capture Output and its accessibility tree, run affected-crate tests and compare failures with the accepted baseline. |

The D07 assembly reference belongs on page 1. Page 2 is the cut sheet. Oval slots must remain open to the outer edge, and each 17 and 51 is a separate decal. Track any unsupported topology before qualifying that job. D06 remains print-reference-only. [Owner’s artwork decisions](M0_1_COMPATIBILITY.md#owner-decisions-from-the-private-artwork-review)

## Baseline experiment

The existing native path stores anchors, curves, closure and fill rule. A clipping group stores its mask as the first child. The inherited Mirror & Cut, Line Cut and Rectangle Cut commands modify artwork geometry. Production Cut needs to resolve a source without applying those edits to it. [Native node kinds](../../../crates/doc/src/node/kind.rs) · [Editing commands](../../../crates/engine/src/cmd/cut.rs)

The following original test outline measures 144 × 72 pt (50.8 × 25.4 mm). Its top edge turns into a slot with a cubic end. It provides a known shape for comparing a future Cut preview and plate.

```sh
mkdir -p target/m4-kickoff
cli=dist/Vivid.app/Contents/MacOS/vivid-cli
"$cli" --safe-mode run --cmd file.new --params '{"width":180,"height":108,"units":"pt"}' \
  --cmd path.create --params '{"d":"M18 18 L66 18 L66 42 C66 50 78 50 78 42 L78 18 L162 18 L162 90 L18 90 Z"}' \
  --cmd document.inspect --export target/m4-kickoff/boundary.vivid
"$cli" --safe-mode run --in target/m4-kickoff/boundary.vivid --cmd document.inspect \
  --export target/m4-kickoff/boundary.svg --export target/m4-kickoff/boundary.pdf
pdfinfo target/m4-kickoff/boundary.pdf
pdftocairo -svg target/m4-kickoff/boundary.pdf target/m4-kickoff/pdf-path.svg
```

Before and after native reopen, the path had ID 2, eight anchors, closure and bounds (18, 18) to (162, 90) pt. The exported SVG retained the original path sequence. Poppler reported one 180 × 108 pt PDF page and recovered the same line endpoints and cubic controls. Its additional move after closure draws no segment. This establishes source geometry and ordinary PDF export on the M3 binary. The baseline binary could establish ordinary PDF geometry. The implementation below adds the source link and dedicated cut plate.

## macOS review

The review drawing contains one slotted boundary and two printed stripes. In Output, **Link selected boundary** linked source ID 2 on artboard ID 1. In Design, moving the two right-hand anchors 30 pt left was one path edit. Returning to Output showed the new width immediately. The left edge, the slot and the two printed stripes retained their positions.

| Measurement | Before edit | After edit | Edited PDF |
| --- | ---: | ---: | ---: |
| Sheet size | 180 × 108 pt | 180 × 108 pt | 180 × 108 pt |
| Contour width | 144 pt / 50.800 mm | 114 pt / 40.217 mm | 114 pt / 40.217 mm |
| Contour height | 72 pt / 25.400 mm | 72 pt / 25.400 mm | 72 pt / 25.400 mm |
| Right edge, from page left | 162 pt | 132 pt | 132 pt |
| Slot bottom, from page top | 48 pt | 48 pt | 48 pt |

[Output before the source edit](../media/m4-cut-before.png) · [Output after the edit](../media/m4-cut-after.png) · [Edited cut plate PDF](../media/m4-cut-plate.pdf) · [Editable native proof](../media/m4-slotted-panel.vivid)

The macOS accessibility tree reported **Slotted panel · 144 × 72 pt**, then **Slotted panel · 114 × 72 pt**, together with the Export and Unlink buttons. Pixel measurements of the teal centreline independently confirmed the visible change in width at the same zoom. A native save, close and reopen produced the same source ID, artboard ID, bounds and curve coordinates. Opening the Export cut plate save sheet and choosing Cancel preserved the link.

The background desktop export wrote one page. pypdf found one stroke, a 0.25 pt line width, a named `/Separation /CutContour` with a CMYK alternate and tint 1. Poppler recovered the expected lines, closing edge and cubic controls with **0 pt (0 mm)** coordinate difference on this fixture. Ghostscript at 288 dpi produced four blank CMYK process plates and a nonblank CutContour plate. Neither printed stripe appeared on the cut plate. Headless MCP re-linked and exported the same source, and refused a destination outside its write root. The bundled CLI reopened the edited native file and exported its current contour.

## Clipping boundary review

In Output, select **Printed panel** and choose **Use clipping boundary**. The cut source is **Panel mask** (node 5), the first child of group 6. The other three children form the printed artwork. Removing a mask or changing which child clips the group invalidates the link. The previous native path workflow remains available when a path is selected.

In the packaged macOS app, moving the two right-hand mask anchors from x = 162 to x = 132 pt changed the Output contour from **144 × 72 pt** to **114 × 72 pt**. The slot and left edge stayed in place. The accessibility tree reported both dimensions. At the same zoom, the teal right edge moved 271 screen pixels while its top, left and bottom coordinates stayed fixed. To repeat the edit in reverse, open a copy of the edited fixture, direct-select the two right-hand anchors and move them 30 pt right. Return to Output to see the original width. To inspect the full field and bands, release the clipping mask on the copy and then undo.

[Before mask edit](../media/m4-mask-before.png) · [After mask edit](../media/m4-mask-after.png) · [Artwork revealed by releasing the mask](../media/m4-mask-released.png) · [Edited cut plate](../media/m4-mask-plate.pdf) · [Editable proof](../media/m4-clipped-panel.vivid)

After save, close and reopen, all three printed paths matched their complete original native nodes, including geometry and appearance. Releasing the mask exposed both diagonal bands across the former right and left edges and the field inside the former slot. The release capture omits the bottom status bar containing the local file path. Cut disabled export and produced no plate while the link was broken. Undo restored the link to group 6 and mask 5.

The desktop, bundled CLI and headless MCP produced matching PDF page boxes, painting operations and spot colour spaces. The desktop plate has one 180 × 108 pt page and one 0.25 pt stroke in the named `CutContour` separation. Poppler recovered every line endpoint and cubic control point at the expected coordinate (0 pt difference). Ghostscript at 288 dpi found ink on the spot plate only. The inherited PDF creator and producer metadata say VectorCraft. Physical cutter output remains unverified.

To re-export the saved mask link and examine its geometry independently:

```sh
mkdir -p target/m4-clip-proof
dist/Vivid.app/Contents/MacOS/vivid-cli --safe-mode run --in docs/vivid/media/m4-clipped-panel.vivid \
  --cmd cut.inspect --cmd cut.export --params '{"path":"target/m4-clip-proof/mask.pdf"}'
pdftocairo -svg target/m4-clip-proof/mask.pdf target/m4-clip-proof/mask.svg
gs -q -dSAFER -dBATCH -dNOPAUSE -sDEVICE=tiffsep -r288 \
  -sOutputFile=target/m4-clip-proof/plate-%d.tif target/m4-clip-proof/mask.pdf
```

## Using Cut

1. Select one closed path or one clipping group. Choose **Output** and open the **Preflight** tab.
2. For a path, choose **Link selected boundary**. For a clipping group, choose **Use clipping boundary**. The teal line shows the tool centreline. The panel identifies the source and gives its dimensions in the drawing’s units.
3. Edit the source in Design. For a clipping group, edit the original mask’s anchors. Return to Output to see the revised outline. **Unlink contour** removes the link and preserves the source artwork. Both linking and unlinking take one undo step.
4. Choose **Export cut plate…** and give the plate its own PDF filename. The result contains one stroked spot separation on a page the size of the linked artboard. The stroke is 0.25 pt, centred on the path. Machine interpretation of the ink name and cutting tolerances require a cutter-specific test.

## Native contract

The version 4 native envelope retains its existing format. A document extension named `vividCut` contains `version: 1`, the document-local source node ID and the stable artboard ID. The **Use clipping boundary** command writes version 2 with the mask ID as `source` and the group ID as `clipGroup`. Opening a version 1 path link needs no conversion. Existing documents without the extension open without a cut link. An unknown version or additional field makes Cut report an incompatibility. The native document retains the original extension on save. There is no second editable copy of the geometry.

The link survives source renames and follows the physical coordinates of transformed paths. A duplicate gets its own ID. A missing source, hidden ancestor, missing artboard or contour outside the linked artboard stops plate generation. Undo can restore the source. Unlinking is available for a broken link in either supported version. Releasing the group, removing its mask or replacing the first child invalidates a clipping link. Undo can restore the relationship. Link creation refuses ambiguous artboard ownership unless the caller supplies the artboard index. The panel supplies its active artboard.

Both the preview and PDF use the same resolved centreline. A standalone plate is assembled from an immutable source snapshot, with one `CutContour` spot stroke. The PDF uses a cyan alternate for composite preview. Ordinary artwork, crop marks, fills and other process colours are excluded. Desktop encoding runs on the background export worker and participates in export cancellation. File access uses the existing automation roots and atomic file writer.

| Registered command | Behaviour |
| --- | --- |
| `cut.link` | Link the current selection. Optional `artboard` is a zero-based index. |
| `cut.linkClippingBoundary` | Link the selected clipping group to its current native mask. Accepts the same optional artboard index. |
| `cut.inspect` | Report the source identity, current name, artboard identity, bounds in pt, spot ink and SVG path in document coordinates. |
| `cut.unlink` | Remove the production reference from the document. |
| `cut.export` | Write the current artboard’s cut plate to `path`. The desktop button opens a native save dialog. |

## Scope limits

One linked outline per document. Native lines and cubic curves, including a slot that opens into the outer edge, can form that outline. For a clipping group, Cut follows the complete native mask of that specific group, including when the group is nested inside another group’s clipped contents. The chosen mask must be a single closed path. Compound or multiple-subpath masks, image or text masks, opacity masks, effects, paths outside printable layers and open paths are refused. The export checks for crossings with the engine’s bounded path intersection routine. Each permitted path must have at least three anchors and enclose an area. Independent holes and multi-decal jobs such as the full D07 sheet still need a later production workflow. M4 supplies a digital plate proof.

## Repeat the digital proof

Build with `cargo xtask bundle` on macOS. From the repository root, create the synthetic outline with the first CLI command in **Baseline experiment**, then run the following commands. The two `cut.inspect` results share a source ID. Only the right edge changes from x = 162 pt to x = 132 pt.

```sh
mkdir -p target/m4-proof
cli=dist/Vivid.app/Contents/MacOS/vivid-cli
"$cli" --safe-mode run --in target/m4-kickoff/boundary.vivid \
  --cmd select.set --params '{"ids":[2]}' --cmd cut.link --cmd cut.inspect \
  --cmd select.anchors --params '{"id":2,"anchors":[[0,5],[0,6]]}' \
  --cmd path.moveAnchors --params '{"dx":-30,"dy":0}' --cmd cut.inspect \
  --cmd cut.export --params '{"path":"target/m4-proof/cut.pdf"}' \
  --export target/m4-proof/edited.vivid
open -na dist/Vivid.app --args --new-instance "$PWD/target/m4-proof/edited.vivid"
pdfinfo target/m4-proof/cut.pdf
pdftocairo -svg target/m4-proof/cut.pdf target/m4-proof/paths.svg
gs -q -dSAFER -dBATCH -dNOPAUSE -sDEVICE=tiffsep -r288 \
  -sOutputFile=target/m4-proof/plate-%d.tif target/m4-proof/cut.pdf
```

Select **Output** to inspect the linked drawing. In the independent SVG, the eight anchors lie at (18,18), (66,18), (66,42), (78,42), (78,18), (132,18), (132,90) and (18,90) pt. The cubic between the third and fourth anchors has controls at (66,50) and (78,50) pt. Compare the single path with the spot TIFF from Ghostscript. PDF metadata includes an export timestamp. Use page coordinates, painting operators and rendered separations when comparing repeated exports.

The intersection check detects crossings within the inherited path solver’s tolerance. Coincident runs and general cutter constraints such as minimum feature size, kerf, material thickness and device registration are outside this digital proof. Inspect a candidate outline for retraced sections before sending it to a cutter.

## Regression and quality checks

The clipping-boundary follow-up passed 19 engine and 19 UI tests. These covered direct mask editing, masked artwork outside the cut, release and replacement, nested clipping groups, mask eligibility, native reopen, cut export and the Preflight workspace. The three new mask regressions are in the engine suite. The full native-format and MCP libraries passed again (43 and 186 tests). All-target Clippy reported the same 43 distinct diagnostic and source-file pairs as the first M4 run.

```sh
cargo test --locked --lib -p vectorcraft-engine -p vectorcraft-ui-egui -- \
  production_cut tests::clip:: tests::clippaint:: every_command_is_reviewed panels::preflight:: workspaces::
```

The targeted engine run passed all 64 Cut, command-registry review and recovery tests. Four new regressions cover source edits, duplication, native and recovery persistence, deletion, undo and redo, unsupported topology, future metadata, cancellation, protection of the opened source and rebasing a moved artboard to page coordinates. The translated-artboard test reimports the generated PDF and compares the geometric bounds and sheet dimensions.

```sh
cargo test --locked --lib -p vectorcraft-engine -- production_cut every_command_is_reviewed tests::recovery::
cargo clippy --locked --all-targets -p vectorcraft -p vectorcraft-ui-egui -p vectorcraft-engine
```

The all-target Clippy run finished successfully with 43 distinct diagnostic-message and source-file pairs. Forty-two were present in the last M3 UI run. The remaining diagnostic, `nonminimal_bool` in `crates/engine/tests/command_sweep.rs:428`, is in the M3 activity Clippy log and the source line is unchanged from upstream. M4 introduced no new Clippy diagnostic. These targeted checks do not replace the M0 workspace failure inventory.

The final workspace, Artboards, Preflight and Separations filters passed 67 UI tests. The full native-format library passed 43 tests, and the full MCP library passed 186 with local loopback access. The format check, dependency layering, asset attribution, brand scan and UI command catalogue checks passed. The full workspace suite was not rerun.
