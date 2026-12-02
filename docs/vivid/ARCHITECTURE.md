# Vivid architecture

## Inspected VectorCraft foundation

The fork began at `4fbca02f5b`. These are source-level observations at that revision. The [M0 Foundation report](milestones/M0_FOUNDATION.md) records the exact fork point, native runtime evidence, dependency and licensing assessment, and upstream integration procedure.

| Responsibility | Existing implementation | Vivid integration point |
| --- | --- | --- |
| Document and identity | [Document crate](../../crates/doc/src/lib.rs) and [document operations](../../crates/doc/src/document.rs) model artboards, layers, nodes, resources and document metadata. | Store production relationships with the artwork. Inspect node identity and duplication semantics before choosing a link representation. |
| Geometry and display | [Geometry](../../crates/geom), [path operations](../../crates/pathops) and [renderer](../../crates/render) are separate crates. | Reuse native curves, offsets, transforms and rendering. Keep geometry independent of egui and use the same computed contours for preview and export. |
| Editing | The [engine session](../../crates/engine/src/lib.rs) exposes `Session::execute`. The [command registry](../../crates/engine/src/cmd.rs), [history](../../crates/engine/src/history.rs) and [recovery commands](../../crates/engine/src/cmd/recovery.rs) provide existing edit boundaries. | Add production edits as registered commands with documented parameters, validation and undo semantics. |
| Interfaces | [egui](../../crates/ui-egui), the [desktop host](../../apps/vectorcraft), the [CLI](../../apps/vectorcraft-cli) and the [MCP backends](../../crates/mcp/src/backend.rs) already exist. MCP can connect to the desktop or use a headless session. | Keep workspace chrome in egui. Surface the active connection and document so a user can distinguish a live edit from a headless one. Enforce explicit automation read and write roots. |
| Native storage | The [format adapter](../../crates/format/src/lib.rs) distinguishes file-envelope and document versions, reads legacy DrawCraft files and exposes atomic file writes. | Specify both version policies before writing Vivid data. Exercise old inputs, unknown fields, unsupported versions and interrupted saves. |
| Print | The [PDF crate](../../crates/pdf), [preflight command](../../crates/engine/src/cmd/preflight.rs) and [desktop print path](../../apps/vectorcraft/src/printing.rs) provide existing output machinery. | Extend export policy for the approved print target. Validate the exported artifact as well as the source document. |

The workspace declares its Rust packages and shared dependencies in [Cargo.toml](../../Cargo.toml). Keep fork-specific types and policy close to their owning layer. Use the existing [layer check](../../xtask/src/layers.rs) when adding dependencies and retain the [upstream attribution](../../ATTRIBUTION.md), [asset register](../../ASSETS.md) and [notices](../../NOTICE).

## Target document contract

Design and Output read and edit the same `Document`. A production instance needs a persistent reference to its source, its placement and the parameters used to generate its output. A source rename or reorder must preserve that relationship. Duplication, deletion and undo need explicit link semantics. A preview cache may be discarded and rebuilt from the saved inputs. Switching workspaces must never bake a preview into the source artwork.

M1 adopted the existing v4 file envelope for `.vivid`. M4 introduced a version 1 `vividCut` document extension containing a source node ID and an artboard ID. A clipping-boundary link uses version 2 and also stores the owning clipping group ID. The engine checks that the original mask still clips that group when resolving the boundary for preview and export. M5 stores a positive distance in millimetres on version 3 of this link. Its disposable preview and print document use the same offset mask and coverage calculation. Setting the distance to zero restores the version 2 clipping link. M6 persists a version 1 `vividNest` repeat sheet with the original group, mask and artboard IDs. A copy is identified by its ordinal within that sheet. Its position follows from the current printable bounds and saved stock settings. [Linked sheet contract](milestones/M6_NEST.md) [Cut schema and command contract](milestones/M4_CUT.md#native-contract)

M7 builds a disposable stock-sized print document from the M6 layout. It applies each placement translation to the isolated bleed artwork and to the original trim path. The native PDF/X-4 writer embeds the CMYK output intent and preserves the overprinting CutContour separation. [Full sheet PDF](milestones/M7_SHEET_PDF.md)

M8 adds an optional vector continuation method to `bleed.set`. It requires a backmost solid vector field whose path matches the linked mask. The preview worker extends that field behind the panel, exposes existing exterior vectors through the rounded offset and paints the original face through its original mask. The cut exporter always resolves the source mask. Version 4 of `vividCut` stores the explicit method and retains it when the distance is zero. Versions 1–3 retain their original behaviour. Selecting the default method on a clipping link restores version 2 or 3 according to the distance. [D01 qualification](milestones/M8_D07_QUALIFICATION.md)

In the legacy row layout, a single-source sheet uses version 1 of `vividNest`. Adding a second clipping group upgrades that layout to version 2. Its `secondPanel` stores the second group, original mask, artboard, bleed distance, method and quantity. The first panel continues to use its original cut and bleed link. Removing the second entry restores the version 1 representation. Each placement identifies its source group and its copy number within that group. The sheet worker resolves each group’s current geometry and renders one preview per source. Upright placements share stock, spacing and margins and wrap by the tallest bleed envelope in the row. The PDF writer pairs each artwork instance with its own translated trim path.

New Output sheets use version 3 of `vividNest`. Preview, inspection and PDF export resolve placements from the outward bleed path, or the original cut path when bleed is zero. The packer projects each contour into vertical strips, expands its profile for clearance and uses the space beside sloping edges. The saved recipe keeps identities and stock settings. Versions 1 and 2 reproduce their previous row placements. **Nest by shape** on a legacy sheet runs `nest.set` with `{"packing":"contour"}` as an undoable migration.

A qualified kit with existing native bleed art and spot cut paths can store a version 1 `vividOutputPlacements` recipe through `nest.setPlacements`. Each entry names the editable source group, clipping frame and cut path IDs, and a frame position in stock points. The source artboard owns all drawing objects. A background worker renders one combined artwork and cut preview. The recipe determines its coordinates. Prepared pieces use source coordinates until a sheet exists, then use the saved or computed stock placements. Cut, Bleed and Nest are independently expandable inspector sections with a shared selection. The PDF commands still support an isolated cut plate, bleed artwork and the combined sheet. Version 1 placements are fixed. Geometry changes require clearance review before another shop run.

Version 2 of `vividOutputPlacements` stores optional per-piece cut and bleed settings and an optional roll recipe. Opening a version 1 layout preserves its saved placement. Applying a tool upgrades the recipe in a single undoable edit. A roll records source group IDs, print width, uniform margin, gap, repeat count and whether quarter turns are permitted. Length and positions are derived. Design keeps the source layers, node identities and artboard coordinates.

The registered commands are `cut.preparePieces`, `cut.setPieces`, `bleed.setPieces` and `nest.repack`. The latter three validate a snapshot before applying the result. Desktop validation uses a cancellable job and checks the source again at commit. Native preview and PDF export derive their geometry from the same recipe. Auto bleed checks available coverage against the prepared vector backing. Solid colour converts the selected sRGB colour into the document print space for CMYK output. Mirror reflects artwork across flattened boundary segments and uses rotated corner patches. Vector continuation extends a solid backing under the existing exterior vectors. Generated extensions are clipped outside the face. The original document owns all editable content.

Preserve supported VectorCraft and DrawCraft input, including resources and retained foreign data. A migration must be version-specific and testable. If an edit or save cannot faithfully represent artwork, identify the affected content and keep the original recoverable.

## Target command and job lifecycle

For example, a Nest request from any interface should follow this path.

1. The engine validates the source references, stock dimensions, units, permitted rotations and quantities.
2. A cancellable worker computes placements from a snapshot. Explicit tolerances, stable input ordering and defined tie-breaks make repeat runs reproducible.
3. Before applying the result, the engine checks that the target document and relevant inputs still match. A cancelled or stale job produces a visible result status and leaves no partial layout.
4. The engine commits accepted placements as one undoable operation. The renderer and exporter consume the same document result. Recovery preserves committed links and settings.

Inspect existing [cancellation](../../crates/doc/src/cancel.rs), session history and host worker paths before introducing new job machinery. Keep expensive agent commands, geometry, export and file work off the UI thread. The job API, schema fields and nesting algorithm remain design choices for their respective milestones.

## Output selection and linked colours

The Output canvas resolves each transformed picking outline back to its source group ID. Its camera uses the Design canvas navigation host and stores the Design view while a sheet is visible. The inspector uses source IDs for Cut, Bleed, Nest and colour replacement.

`output.colors` reads model-aware paint identities from the selected artwork. Embedded pixel colours are requested separately. `output.replaceColor` prepares a replacement from an immutable document snapshot and commits the result through session history. Editable source groups retain their IDs and positions. Changed images use new content-addressed blobs so other pieces can continue using the original. The prepared-piece command excludes the frame and registered cutter paths.
