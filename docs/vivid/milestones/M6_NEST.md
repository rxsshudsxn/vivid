# M6 · Linked sheet nesting

M5 was approved at `aa6a86c716`. M6 branch `codex/vivid-m6-nest` starts there. The reference panel is the original Vivid synthetic clipped panel with 3 mm bleed from M5.

## Acceptance

In Output, arrange repeated linked copies of one clipping group on rectangular stock. Offer stock size, quantity, an equal edge margin and spacing in millimetres. Preserve orientation. Measure the outside of the print envelope, report pieces that cannot fit, and repeat the layout after source edits. Verify actual edge and neighbouring distances independently. Check native save/reopen, undo, cancellation and stale results. The source artwork stays editable in Design.

## Saved sheet and preview

Choose **Output → Production Preflight → Nest panel on sheet** for an M4 linked clipping group. The sheet uses the M5 printed panel, including its bleed when enabled. In Design the original mask and the artwork extending past it remain editable. Change **Sheet width**, **Sheet height**, **Copies**, **Copy spacing** or **Edge margin** in Output. **Remove sheet** is undoable.

The native document stores version 1 of `vividNest`, with the stable source mask, group, artboard and five stock settings. A copy is addressed by its one-based ordinal within that linked sheet. Origins and bounds are derived deterministically from the saved inputs. There is no duplicated artwork in the layer tree. Earlier documents open without a sheet. Unknown settings versions produce an error. Removing or replacing the original link requires restoring it or deliberately starting a new sheet.

Upright copies fill rows from the upper left. Each footprint is the axis-aligned envelope of the printable mask, expanded by the M5 bleed when enabled. All four edges use the same margin. The first version supports one panel type, up to 1,000 copies and a fixed orientation. Curved pieces may have more space between paths than the guaranteed envelope clearance. A larger mask may reduce the placed quantity. The M5 restrictions on proven print coverage apply. This preview does not change the source artboard or turn the single-panel PDF export into a sheet export.

The existing Cutting Tools Nest Shapes command moves original selected objects and remains independently available. The linked sheet uses three registered commands. `nest.set` updates the stock recipe in one undo step, `nest.remove` removes it and `nest.inspect` reports copy ordinals and extents in document points from the stock origin. The desktop prepares the layout and native panel texture on a cancellable worker holding one immutable document snapshot. A subsequent snapshot replaces the job handle and cannot display its predecessor's result.

## Clearance measurements

The proof uses 170 × 105 mm stock and the M5 fixture's 3 mm bleed. For the edit, move the two right-edge anchors on mask 5 by +22 pt (7.76 mm) in X. The surrounding printed paths keep their coordinates. The verification script enumerates each envelope, measures its distance to all four stock edges and checks the nearest distance between every potentially closest pair. It also checks copy count, ordinal continuity, non-overlap and one-to-one scale against the source bounds.

| State | Placed / requested | Minimum pair clearance | Minimum edge clearance |
| --- | --- | --- | --- |
| Original source | 6 / 6 | 3.000 mm | 5.000 mm |
| Increased spacing and margin | 6 / 6 | 5.000 mm | 7.000 mm |
| Widened source, same stock | 4 / 6 | 5.000 mm | 7.000 mm |

To reproduce the edit and verify the post-edit geometry from a clean checkout, build with `cargo xtask bundle` and run the following from the repository root.

```sh
dist/Vivid.app/Contents/MacOS/vivid-cli --safe-mode run \
  --in docs/vivid/media/m5-bleed-3mm.vivid \
  --cmd nest.set --params '{"widthMm":170,"heightMm":105,"quantity":6,"spacingMm":5,"marginMm":7}' \
  --cmd select.anchors --params '{"id":5,"anchors":[[0,5],[0,6]]}' \
  --cmd path.moveAnchors --params '{"dx":22,"dy":0}' \
  --cmd nest.inspect | python3 docs/vivid/milestones/verify_m6_sheet.py
```

## Regression coverage

The engine tests cover clearance against all four edges and other copies, reflow after changing the two mask anchors, preserved source geometry and IDs, round trip through native save, undo, oversized margins, invalid spacing, loss of the cut link and cancellation during placement. The desktop worker test holds its job queue, edits the source, releases the older job first, and checks that only the current snapshot reaches the displayed result. The command registry review, clipping, recovery, Preflight and workspace tests also ran.

Formatting, dependency layering, brands and the UI command catalogue passed. All-target Clippy on the engine, egui frontend and desktop app completed with the same 43 diagnostic/source-file pairs as M5 (58 occurrences including duplicates). The M0 full-workspace failure inventory remains the baseline. This milestone used targeted regression tests.

## macOS review

On 29 November 2026 the release desktop was built and launched with a clean Vivid profile. Clicking **Nest panel on sheet** produced six copies. Typing **5** in **Copy spacing** and **7** in **Edge margin**, committing with Return, and saving updated both the native fields and the saved stock settings. Live desktop commands selected anchors 5 and 6 of subpath 0 on the named Panel mask and moved them 22 pt to the right. Output changed to four placements and displayed “2 copies do not fit on this sheet.” Native Undo returned to six, Redo returned to four, and closing and reopening without a control listener returned to four. The temporary control token was removed.

The geometry verifier measured 5.000 mm nearest-neighbour clearance and 7.000 mm minimum sheet-edge clearance on the live desktop reports both before and after the mask edit. A separate pixel measurement on the two native window captures found the sheet edges and copy gaps within 0.14 mm of those distances. The numeric result uses vector bounds. Native save preserved the link identities and all three original printed paths byte-for-byte in their JSON representation, including artwork beyond the mask. Headless MCP reproduced the same placements as the release CLI, including undo and redo.

| Review artifact | Observation |
| --- | --- |
| [Six-copy drawing](../media/m6-nested-sheet.vivid) | Open in Vivid and switch to Output. The source artboard is 180 × 108 pt. The nesting stock is 170 × 105 mm. |
| [Before the edit](../media/m6-sheet-before.png) | 114 × 72 pt cut mask, three columns and two rows. The accessibility tree contained six named copy images. |
| [After the edit](../media/m6-sheet-after.png) | 136 × 72 pt cut mask, two columns and two rows. The tree contained four named copy images and the unplaced-count message. |

Both screenshots show the running macOS app. Each capture was paired with a native accessibility tree that exposed the sheet summary and the five numeric inputs. The lower 52 pixels were cropped from the published captures to omit the local save path.

The final targeted test invocation passed **81 engine and 37 UI tests**. Asset attribution passed for all 422 asset files.

```sh
cargo test --locked --lib -p vectorcraft-engine -p vectorcraft-ui-egui -- \
  production_nest production_cut every_command_is_reviewed tests::clip:: \
  tests::clippaint:: tests::recovery:: panels::preflight:: workspaces::
cargo clippy --locked --all-targets -p vectorcraft-engine -p vectorcraft-ui-egui -p vectorcraft
open -na dist/Vivid.app --args --new-instance "$PWD/docs/vivid/media/m6-nested-sheet.vivid"
```
