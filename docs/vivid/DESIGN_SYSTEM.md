# Vivid design system

Vivid uses the existing egui shell and Craft theme resolver. The [Vivid Studio tokens](../../assets/vivid/theme.json) define the light and dark endpoints of Modern appearance. The medium brightness levels, other accent options and Classic remain available through Preferences. New profiles start in Light.

| Token | Value | Use |
| --- | --- | --- |
| Paper | `#F7F6F3` | Default panel and toolbar surface, reversed wordmark on dark |
| Charcoal | `#0F0F10` | Primary text, dark surround, icon tile |
| Signal Pink | `#FF2D8A` | Terminal dot, brand detail and accent seed |
| Mist | `#E6E5E8` | Light canvas surround and dividers |
| Stone | `#B9B8BF` | Neutral border and muted text on dark |

Use a deeper pink for small active controls on Paper. Use Charcoal for primary text and a separate darker neutral for secondary text. Show selection with a pressed surface or outline and the selected accessibility state. Retain egui’s keyboard focus ring independent of selection. The inherited status tokens distinguish warnings, errors and successful operations with a label or icon. Production cut paths, spot inks, separation names and artwork colour belong to the document model.

| Component | Foundation |
| --- | --- |
| Type | Use the inherited licensed UI sans, semibold for headings and monospace for numeric diagnostics. Source Sans 3, Inter and JetBrains Mono are credited upstream. Wordmark lettering is outlined. Retain UI scaling and the platform fallback. |
| Spacing | Use shared density and scaling tokens. Compact forms use 4 pt between inline items, 8 pt between controls and 12 pt between sections. |
| Borders and radii | Use a single thin divider between adjacent panels. Buttons and fields use 5 pt corners. Menus use 7 pt and floating windows use 9 pt. |
| Buttons and inputs | Prefer one visible primary action. Pair toggle colour with pressed state. Keep translated field names, tab order and numeric scrubbing from the existing widgets. |
| Toolbars and panels | Use surface and divider tokens. Keep tools in their existing groups and preserve the keyboard path to each command. Use existing symbol sizes and density settings, typically 16 pt artwork on a larger hit target. |
| Agent connection | Place the outlined plug button **Connect Agent** at the far right of both macOS workspaces, after command search. Open a centred dialog with a five-client selector and three steps covering desktop availability, client setup and two copyable read-only prompts. Lead with **Add to Codex** or the selected client’s equivalent. **Manual setup** and optional **File access…** sit below the primary action. **Other** shows its configuration directly. The toolbar reads **Agent Ready** while any authenticated MCP client is present and returns to **Connect Agent** on disconnect. The panel names the active drawing and distinguishes **Disconnected**, **Waiting for a client** and an attached client. A supported path move shows the object name and both positions with actions to select it and undo the move. |
| Light and dark | The canvas surround follows the theme. An artboard and exported artwork take their colours from document data in either appearance. |

## Desktop workspaces

Agent activity uses a text label in the toolbar and a list in the Agent panel. Each entry keeps the drawing name from the start of the request. Batch progress counts finished steps. A stop request stays visible until Vivid receives the result. An uncertain outcome stays available for inspection and acknowledgement. The native accessibility status region announces changes to the newest request.

Home uses the full window for projects. Its header offers **New project…** and **Open file…**. Recent projects identify their containing folder. Project folders open a local directory in place. When documents are open, their names above the library take the user back to the editor. Tool rails, inspectors, status hints and tutorial content belong in the editing workspaces.

While editing, the macOS title bar centres **Design** and **Output** as a group, with Home on the left and command search on the right. The two segments form one keyboard stop. Use the arrow keys to move focus and Return or Space to choose. In either Vivid workspace, command search stays in the title bar. Window → Workspace also lists inherited presets and user layouts.

Design starts with six tools for selection, direct selection, paths, shapes, text and panning. The shape slot has a flyout. **More tools** opens the full tool drawer. The 240 pt Properties inspector follows the selection. An empty selection shows the active artboard’s dimensions, units and appearance. A single path shows Transform and Appearance. Text also shows typography controls. **More properties** opens the secondary settings.

**Artwork outline** beside Home reveals a left-hand artboard selector and the Layers tree. Selecting an object reveals its containing hierarchy. The title-bar search becomes an icon on narrower windows. Rendering timings are available through **Help → Copy Troubleshooting Info**.

Output uses the same docked tool rail as Design for Selection, Hand and Zoom. Fit to view and Sheet sit below them. The 348 pt inspector opens on the production tools and also offers Sheet and Separations. The default Output layout has no additional right-hand icon strip. Sheet gives the physical stock dimensions. For roll stock, editing the width re-nests all placed pieces and the resulting length is read-only. Design uses Artboard for the editable drawing surface. Both workspaces retain their own panel arrangements. Window gives access to the full panel list.

The Output job library lists source pieces beside one sheet. Each prepared piece has a thumbnail, dimensions and copy count. Search filters the rows. Click selects a source and Shift-click or Command-click toggles it. Sources identifies the native drawing. In narrow windows the library opens from the canvas header.

The right inspector switches between Inspect, Colour, Cut, Bleed, Nest and Export. Each tool acts on the selection or job shown. Preview controls above prepared sheets switch artwork, cut paths, bleed and bounds independently of the saved production settings. Bleed visibility applies to artwork with a native bleed definition.



## macOS control conventions

The app resolves the user's appearance and density once in Craft. The app sizes file sets the compact title, document tab and status bars to 34, 28 and 26 pt and the compact heading to 16 pt. Compact control heights stay at 24 and 20 pt so the double-column tool rail and contextual options bar fit all their actions. Comfortable density retains the shared size preset. Both use the same corner system. Existing fonts, international fallback, glyphs and keyboard symbols stay in the platform stack.

Design and Output share one neutral segmented track on the toolbar midline. A tinted face marks the selected workspace. The keyboard focus outline follows the focused segment. Search collapses to its icon in narrow Vivid windows. The Sheet size action uses quiet styling in the status bar.

Use a solid primary button for applying the selected production tool or adding the chosen agent. Use a neutral filled button for secondary actions, a quiet button for utilities, and the destructive variant for removing a prepared kit sheet. A surface change under the pointer, a pressed fill, a focus outline and the accessible selection state communicate different interactions. Invalid fields and findings retain their message and severity.

New production measurement rows use the labelled Field and NumberField pair. Align the editable value and its unit at the trailing edge, and keep the full accessible label when space requires the visible label to elide. Design, Preflight and export use their existing Craft form models. Menu, dialog and floating elevation come from Craft. App-owned egui surfaces consume the same resolved palette, role sizes, elevation and spacing. Drawing previews, swatches and printed colours remain authored document content.

The surface inventory records each implementation and its review status. [macOS coverage](milestones/MACOS_UI_SURFACES.md)
