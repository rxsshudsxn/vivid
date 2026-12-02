# Vivid design system

Vivid uses the existing egui shell and Craft theme resolver. The [Vivid Studio tokens](../../assets/vivid/theme.json) define the light and dark endpoints of Modern appearance. The medium brightness levels, other accent options and Classic remain available through Preferences. New profiles start in Light.

| Token | Value | Use |
| --- | --- | --- |
| Paper | `#F7F6F3` | Default panel and toolbar surface, reversed wordmark on dark |
| Charcoal | `#0F0F10` | Primary text, dark surround, icon tile |
| Signal Pink | `#FF2D8A` | Terminal dot, brand detail and accent seed |
| Mist | `#E6E5E8` | Light canvas surround, hover and dividers |
| Stone | `#B9B8BF` | Neutral border and muted text on dark |

Use a deeper pink for small active controls on Paper. Use Charcoal for primary text and a separate darker neutral for secondary text. Show selection with a pressed surface or outline and the selected accessibility state. Retain egui’s keyboard focus ring independent of selection. The inherited status tokens distinguish warnings, errors and successful operations with a label or icon. Production cut paths, spot inks, separation names and artwork colour belong to the document model.

| Component | Foundation |
| --- | --- |
| Type | Use the inherited licensed UI sans, semibold for headings and monospace for numeric diagnostics. Source Sans 3, Inter and JetBrains Mono are credited upstream. Wordmark lettering is outlined. Retain UI scaling and the platform fallback. |
| Spacing | Use shared density and scaling tokens. Use 4 pt within a related control, 8 pt between controls and 16 pt between sections as layout guidance for future changes. |
| Borders and radii | Use a single thin divider between adjacent panels. Buttons retain the 4 pt app radius. Preserve field and popover radii from the platform theme. |
| Buttons and inputs | Prefer one visible primary action. Pair toggle colour with pressed state. Keep translated field names, tab order and numeric scrubbing from the existing widgets. |
| Toolbars and panels | Use surface and divider tokens. Keep tools in their existing groups and preserve the keyboard path to each command. Use existing symbol sizes and density settings, typically 16 pt artwork on a larger hit target. |
| Agent connection | Place the outlined plug button **Connect Agent** at the far right of both macOS workspaces, after command search. Open a centred dialog with a five-client selector and three steps covering desktop availability, client setup and two copyable read-only prompts. Lead with **Add to Codex** or the selected client’s equivalent. **Manual setup** and optional **File access…** sit below the primary action. **Other** shows its configuration directly. The toolbar reads **Agent Ready** while any authenticated MCP client is present and returns to **Connect Agent** on disconnect. The panel names the active drawing and distinguishes **Disconnected**, **Waiting for a client** and an attached client. A supported path move shows the object name and both positions with actions to select it and undo the move. |
| Light and dark | The canvas surround follows the theme. An artboard and exported artwork take their colours from document data in either appearance. |

## Desktop workspaces

Agent activity uses a text label in the toolbar and a list in the Agent panel. Each entry keeps the drawing name from the start of the request. Batch progress counts finished steps. A stop request stays visible until Vivid receives the result. An uncertain outcome stays available for inspection and acknowledgement. The native accessibility status region announces changes to the newest request.

The macOS title bar centres **Design** and **Output** as a group, with Home on the left and command search on the right. The two segments form one keyboard stop. Use the arrow keys to move focus and Return or Space to choose. In either Vivid workspace, command search stays in the title bar. Window → Workspace also lists inherited presets and user layouts.

Design starts with six tools for selection, direct selection, paths, shapes, text and panning. The shape slot has a flyout. **More tools** opens the full tool drawer. The 240 pt Properties inspector follows the selection. An empty selection shows the active artboard’s dimensions, units and appearance. A single path shows Transform and Appearance. Text also shows typography controls. **More properties** opens the secondary settings.

**Artwork outline** beside Home reveals a left-hand artboard selector and the Layers tree. Selecting an object reveals its containing hierarchy. The title-bar search becomes an icon on narrower windows. Rendering timings are available through **Help → Copy Troubleshooting Info**.

Output uses the same docked tool rail as Design for Selection, Hand and Zoom. Fit to view and Sheet sit below them. The 310 pt inspector opens on the production tools and also offers Sheet and Separations. Sheet gives the physical stock dimensions. For roll stock, editing the width re-nests all placed pieces and the resulting length is read-only. Design uses Artboard for the editable drawing surface. Both workspaces retain their own panel arrangements. Window gives access to the full panel list.
