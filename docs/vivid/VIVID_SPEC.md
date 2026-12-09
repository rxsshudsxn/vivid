# Vivid product specification

Vivid is a general-purpose vector design application for people who both draw artwork and prepare it for physical production. A designer should be able to edit a master illustration, lay out several copies on a sheet, revise the master and deliver the updated sheet from one document.

| Identity | Direction |
| --- | --- |
| Application | Vivid |
| Brand | vivid. |
| Descriptor | Agent-native vector design. |
| Positioning | Vector design, without the complexity. |
| Tagline | Anything but subtle. |
| Initial platform | macOS |
| Native extension | `.vi` (also opens existing `.vivid` projects) |

## The drawing and production workflow

**Design** opens onto a light, canvas-first workspace. Paths, type, layers, artboards, appearances and the rest of VectorCraft’s professional editing tools stay accessible. Keep controls for the current task close to the canvas and let users reach less frequent commands through menus, search and keyboard navigation.

**Output** is a workspace toggle in the same document. A user can place multiple instances of source artwork, give each its own placement and production settings, then return to editing the original. Each piece’s native paths, anchors, fills, strokes and clipping masks must be directly editable in Design within the same document. Design keeps the source artboard arrangement. Output provides native Cut, Bleed and Nest tools. A user can pick pieces on the preview or from the named list, apply cut and bleed settings to that selection, and re-nest it on stock. Each tool works with the agent disconnected. Cut, Bleed and Nest share one Output canvas and piece selection. Its preview combines artwork, bleed and cut contours at the source positions until a sheet exists, then shows the sheet. Expanding a tool’s settings keeps the canvas in place. Source edits must reach the instances. Links and placements must survive save, reopen, undo, redo and recovery. An unresolved source must be identifiable before export.

| Operation | Intended result | Observable acceptance example |
| --- | --- | --- |
| Cut | Derive editable production settings and a reproducible cut contour from eligible artwork. | Changing the source updates the contour. The original paths remain editable. An unsupported contour produces an actionable finding. |
| Bleed | Extend printable coverage past the intended trim or cut boundary by a specified physical distance. | Preview and export agree on coverage. Where the art cannot supply the requested bleed, the user sees the affected instance and reason. |
| Nest | Arrange linked instances by their actual outer bleed contours, or their cut contours at zero bleed. Allow adjacent pieces to occupy each other’s bounding rectangles while preserving physical spacing, stock margins and permitted orientations. | Running again with the same inputs gives the same placements. Placed pieces respect the constraints, and any unplaced quantity is reported. |
| Print-ready export | Deliver output against an explicit print specification and report limits before delivery. | A representative exported file is independently checked for physical dimensions, trim and bleed boxes, inks, profiles and cut paths as applicable to that job. |

## Agents and local operation

An external agent must be able to discover commands over MCP, identify the active document, inspect artwork, request an edit and observe its result in the desktop app. The same operation through the UI, CLI or MCP must produce equivalent document state and diagnostics. Long-running work must allow cancellation while the canvas remains responsive. Core editing, production, save and export must work locally without a mandatory account or subscription.

Output uses a single canvas for piece selection, drag selection, pan and zoom. Its inspector identifies the selected pieces and their artwork colours. Changing a colour on a selected piece edits its Design source and all linked copies as one undoable operation.

## Reference boundaries

VectorCraft supplies the licensed implementation. Paper.design informs the intended simplicity of interaction and agent connection. Adobe Illustrator provides a reference for the breadth of professional editing. Subtle informs the agent-native desktop approach. OUTPUT supplies only the conceptual vocabulary of Cut, Bleed and Nest. Implement these features in Rust from Vivid’s requirements. Keep proprietary code, assets, wording and branding out of the product and follow the clean-room rules in [AGENTS.md](../../AGENTS.md).

The [architecture](ARCHITECTURE.md) identifies integration points. The [roadmap](ROADMAP.md) proposes the order of work. The [decision log](DECISIONS.md) records choices and the [known issues](KNOWN_ISSUES.md) identify evidence still needed.
