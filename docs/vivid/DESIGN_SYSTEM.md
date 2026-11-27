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
| Agent connection | Place the outlined plug button **Connect Agent** at the far right of both macOS workspaces, after command search. Open a centred dialog with a five-client selector and three steps covering desktop availability, client setup and two copyable read-only prompts. Keep manual configuration visible under **Other**. The toolbar reads **Agent Ready** while any authenticated MCP client is present and returns to **Connect Agent** on disconnect. The panel names the active drawing and distinguishes **Disconnected**, **Waiting for a client** and an attached client. A supported path move shows the object name and both positions with actions to select it and undo the move. |
| Light and dark | The canvas surround follows the theme. An artboard and exported artwork take their colours from document data in either appearance. |

## Desktop workspaces

Agent activity uses a text label in the toolbar and a list in the Agent panel. Each entry keeps the drawing name from the start of the request. Batch progress counts finished steps. A stop request stays visible until Vivid receives the result. An uncertain outcome stays available for inspection and acknowledgement. The native accessibility status region announces changes to the newest request.

The macOS title bar centres **Design** and **Output** as a group, with Home on the left and command search on the right. The two segments form one keyboard stop. Use the arrow keys to move focus and Return or Space to choose. In either Vivid workspace, command search stays in the title bar. Window → Workspace also lists inherited presets and user layouts.

Design starts with the compact drawing rail and a single 240 pt inspector with Properties and Layers tabs. Output gives its 310 pt inspector to Artboards, Separations Preview and Production Preflight. The default Output layout gives the drawing rail’s space back to the canvas. Users can reopen panels from Window, rearrange them and return to the arrangement they left in each workspace.
