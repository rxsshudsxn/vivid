# M4 · Linked cut contours

The operator accepted M3 and authorised M4 on 27 November 2026. The milestone branch is `codex/vivid-m4-cut`, based on `59c4a68e4301c0665ddbf75a6647c11c528c2fff`. The baseline check ran on Apple silicon, macOS 27.0.1 (26A434).

## First cut workflow

A designer selects the boundary to manufacture, switches to Output and previews its cut centreline at physical size. Editing the original must update the cut, including after saving and reopening. The exported plate must preserve the preview’s curves and scale.

The proposed first input is a single explicitly selected, closed native path with line or cubic segments. An opening onto the outside edge can be part of that closed outline. Open centreline paths, interior holes represented by separate subpaths, clip groups and compound objects need explicit handling before they can be accepted. Never close a gap, trace visible pixels or choose the bounding rectangle as a substitute.

**Placement decision.** The smallest workflow follows the selected source in place. A separately placeable Production Panel would additionally need its own identity, transform, duplication rules and sheet assignment. M2 deferred that document-model decision. The operator has been asked which placement workflow M4 should deliver. [Decision record](../DECISIONS.md)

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

Before and after native reopen, the path had ID 2, eight anchors, closure and bounds (18, 18) to (162, 90) pt. The exported SVG retained the original path sequence. Poppler reported one 180 × 108 pt PDF page and recovered the same line endpoints and cubic controls. Its additional move after closure draws no segment. This establishes source geometry and ordinary PDF export on the M3 binary. Linked updates, production preview, spot-plate export and cutter behaviour remain to be verified in M4.
