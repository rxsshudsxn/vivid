# macOS surface inventory

This inventory follows the desktop panel registry in `state.rs`, its dispatch in `panels.rs`, the dialog module index, and the window dialog pump. Each entry identifies its owning code. “Shared” means the implementation receives the updated Craft palette and metrics or the egui style bridge. It records source coverage. The desktop column records what was exercised in the running macOS bundle. A native panel check opened the named registration and matched its accessible heading or active tab. The [milestone](MACOS_UI_REFINEMENT.md) links the visual evidence and its limits.

## Dockable panels

| Panel | Registration | Owning view | Verification |
| --- | --- | --- | --- |
| Properties | `properties` | `panels/properties.rs` | Desktop screenshot and AX registration |
| Layers | `layers` | `panels/layers.rs` | Desktop screenshot and AX registration |
| Libraries | `libraries` | `panels/libraries.rs` | Desktop screenshot and AX registration |
| Color | `color` | `panels/color.rs` | Desktop screenshot and AX registration |
| Color Guide | `colorGuide` | `panels/color_guide.rs` | Desktop screenshot and AX registration |
| Swatches | `swatches` | `panels/swatches.rs` | Desktop screenshot and AX registration |
| Brushes | `brushes` | `panels/brushes.rs` | Desktop screenshot and AX registration |
| Symbols | `symbols` | `panels/symbols.rs` | Desktop screenshot and AX registration |
| Pattern Options | `patternOptions` | `panels/pattern_options.rs` | Desktop screenshot and AX registration |
| Stroke | `stroke` | `panels/stroke.rs` | Desktop screenshot and AX registration |
| Gradient | `gradient` | `panels/gradient.rs` | Desktop screenshot and AX registration |
| Transparency | `transparency` | `panels/transparency.rs` | Desktop screenshot and AX registration |
| Appearance | `appearance` | `panels/appearance.rs` | Desktop screenshot and AX registration |
| Graphic Styles | `graphicStyles` | `panels/graphic_styles.rs` | Desktop screenshot and AX registration |
| Artboards | `artboards` | `panels/artboards.rs` | Desktop screenshot and AX registration |
| Transform | `transform` | `panels/transform.rs` | Desktop screenshot and AX registration |
| Align | `align` | `panels/align.rs` | Desktop screenshot and AX registration |
| Pathfinder | `pathfinder` | `panels/pathfinder.rs` | Desktop screenshot and AX registration |
| Blend | `blend` | `panels/blend.rs` | Desktop screenshot and AX registration |
| Character | `character` | `panels/character.rs` | Desktop screenshot and AX registration |
| Paragraph | `paragraph` | `panels/paragraph.rs` | Desktop screenshot and AX registration |
| Glyphs | `glyphs` | `panels/glyphs.rs` | Desktop screenshot and AX registration |
| Character Styles | `charStyles` | `panels/text_styles.rs` | Desktop screenshot and AX registration |
| OpenType | `openType` | `panels/opentype.rs` | Desktop screenshot and AX registration |
| Paragraph Styles | `paraStyles` | `panels/text_styles.rs` | Desktop screenshot and AX registration |
| Tabs | `tabs` | `panels/tabs.rs` | Desktop screenshot and AX registration |
| History | `history` | `panels/history.rs` | Desktop screenshot and AX registration |
| Actions | `actions` | `panels/actions.rs` | Desktop screenshot and AX registration |
| Info | `info` | `panels/info.rs` | Desktop screenshot and AX registration |
| Document Info | `docInfo` | `panels/doc_info.rs` | Desktop screenshot and AX registration |
| Navigator | `navigator` | `panels/navigator.rs` | Desktop screenshot and AX registration |
| Separations Preview | `separations` | `panels/separations.rs` | Desktop screenshot and AX registration |
| Image Trace | `imageTrace` | `panels/image_trace.rs` | Desktop screenshot and AX registration |
| Magic Wand | `magicWand` | `panels/magic_wand.rs` | Desktop screenshot and AX registration |
| Flattener Preview | `flattenerPreview` | `panels/flattener_preview.rs` | Desktop screenshot and AX registration |
| Attributes | `attributes` | `panels/attributes.rs` | Desktop screenshot and AX registration |
| SVG Interactivity | `svgInteractivity` | `panels/svg_interactivity.rs` | Desktop screenshot and AX registration |
| Color Themes | `colorThemes` | `panels/color_themes.rs` | Desktop screenshot and AX registration |
| Color Wheel | `colorWheel` | `panels/color_wheel.rs` | Desktop screenshot and AX registration |
| Links | `links` | `panels/links.rs` | Desktop screenshot and AX registration |
| Production Preflight | `preflight` | `panels/preflight.rs` | Desktop screenshot and AX registration |
| Asset Export | `assetExport` | `panels/asset_export.rs` | Desktop screenshot and AX registration |
| CSS Properties | `cssProperties` | `panels/css_properties.rs` | Desktop screenshot and AX registration |
| 3D and Materials | `threeD` | `panels/three_d.rs` | Desktop screenshot and AX registration |
| Variables | `variables` | `panels/variables.rs` | Desktop screenshot and AX registration |
| Script Console | `scriptConsole` | `panels/script_console.rs` | Desktop screenshot and AX registration |
| Learn | `learn` | `panels/learn.rs` | Desktop screenshot and AX registration |
| VectorCraft Help… | `discover` | `panels/discover.rs` | Desktop screenshot and AX registration |
| Retype | `retype` | `panels/retype.rs` | Desktop screenshot and AX registration |
| Artwork Cleanup | `artworkCleanup` | `addons/cleanup.rs` | Desktop screenshot and AX registration |
| Color Effects | `colorEffects` | `addons/color.rs` | Desktop screenshot and AX registration |
| Fold Lines | `foldLines` | `addons/packaging.rs` | Desktop screenshot and AX registration |
| Fold Preview | `foldPreview` | `addons/packaging/preview.rs` | Desktop screenshot and AX registration |
| Anchor Inspector | `anchorInspector` | `addons/pathtools.rs` | Desktop screenshot and AX registration |
| Parametric Shape | `parametricShape` | `addons/pathtools/shape.rs` | Desktop screenshot and AX registration |
| Smart Pen | `smartPen` | `addons/pen.rs` | Desktop screenshot and AX registration |
| Unit Converter | `unitConverter` | `addons/units.rs` | Desktop screenshot and AX registration |

The Artboards registration selects the stock Sheet inspector in Output. Its Cut, Bleed and Nest companion sections share the physical measurement row. The registry also dispatches `library:<kind>:<id>` panels for swatches, brushes, graphic styles and symbols. Their dynamically named windows use the shared preset browser.

## Dialogs and supporting views

Each named module is listed so that a specialist or inherited dialog cannot disappear behind a general “dialogs checked” entry. The middle column records the Craft primitives seen in its implementation and child source files. “Host/adapter” means the module delegates presentation or builds data for another view. The direct egui column identifies calls such as input, collapsing rows, grids or custom drawing. Custom paint includes document previews and art samples.

| Module under `dialogs/` | Shared view families found | Direct egui | Verification |
| --- | --- | --- | --- |
| `action_batch` | Dialog, Form, Actions | — | Visual outstanding · 3 passing module checks |
| `action_insert_menu_item` | Dialog, Form, List, Actions | — | Visual outstanding · 5 passing module checks |
| `action_new` | Dialog, Form, List, Actions | — | Visual outstanding · source reviewed |
| `action_playback` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `action_select_object` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `action_set_options` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `action_stop` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `actions` | Dialog, Form, List, Actions | — | Visual outstanding · source reviewed |
| `artboard_options` | Dialog, Form, Actions | — | Visual outstanding · 10 passing module checks |
| `attributes_panel_options` | Dialog, Form | — | Visual outstanding · 1 passing module check |
| `blend_options` | Dialog, Form, Preview | — | Visual outstanding · 3 passing module checks |
| `brush_art_options` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `brush_delete` | Dialog | — | Visual outstanding · 3 passing module checks |
| `brush_options` | Dialog, Form, Preview | — | Visual outstanding · 21 passing module checks |
| `brush_replace_art` | Dialog | — | Visual outstanding · 4 passing module checks |
| `bullets_numbering` | Dialog, Form, List, Actions | — | Visual outstanding · 10 passing module checks |
| `char_style_options` | Dialog, Form, List, Preview | — | Visual outstanding · 25 passing module checks |
| `check_spelling` | Dialog, List, Actions | — | Visual outstanding · 26 passing module checks |
| `circle_options` | Dialog | — | Visual outstanding · source reviewed |
| `color_balance` | Dialog, Form, Preview | — | Visual outstanding · 2 passing module checks |
| `color_group_options` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `color_guide_options` | Dialog, Form, List | — | Visual outstanding · source reviewed |
| `color_picker` | Dialog, Form, Preview | — | Desktop screenshot and AX · 8 passing module checks |
| `command` | Dialog, Form, Preview | — | Visual outstanding · 8 passing module checks |
| `composite_fonts` | Dialog, Form, List, Actions | — | Visual outstanding · 13 passing module checks |
| `confirm` | Dialog | — | Visual outstanding · source reviewed |
| `corners` | Dialog, Form, List | — | Visual outstanding · 4 passing module checks |
| `custom_dictionary` | Dialog, List, Actions | — | Visual outstanding · 2 passing module checks |
| `dimension` | Dialog, Form, Preview, Actions | — | Visual outstanding · 2 passing module checks |
| `document_setup` | Dialog, Form, List, Preview, Actions | — | Desktop screenshot and AX · 21 passing module checks |
| `duotone` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `dxf_import` | Dialog, Form, Preview | — | Visual outstanding · 3 passing module checks |
| `dxf_options` | Dialog, Form | — | Visual outstanding · source reviewed |
| `edit_selection` | Form, List | — | Visual outstanding · 3 passing module checks |
| `edit_views` | Host/adapter | — | Visual outstanding · 1 passing module check |
| `effect` | Dialog, Form, Preview | — | Visual outstanding · 6 passing module checks |
| `effect_adjust` | Dialog, Form | — | Visual outstanding · source reviewed |
| `effect_gallery` | Dialog, Form, List, Preview, Actions | — | Visual outstanding · 3 passing module checks |
| `effect_params` | Dialog, Form | — | Visual outstanding · source reviewed |
| `effect_rows` | Dialog, Form, Preview | — | Visual outstanding · source reviewed |
| `envelope` | Dialog, Form, Preview, Actions | — | Visual outstanding · 6 passing module checks |
| `eps_options` | Dialog, Form, Preview, Actions | — | Visual outstanding · source reviewed |
| `expand` | Dialog, Form | — | Visual outstanding · 10 passing module checks |
| `export_as` | Dialog, Form | — | Desktop screenshot and AX |
| `export_for_screens` | Dialog, Form, List, Preview, Actions | — | Desktop screenshot and AX |
| `export_host` | Dialog, Form, List | — | Visual outstanding · source reviewed |
| `eyedropper` | Dialog, Form | — | Visual outstanding · 1 passing module check |
| `file_info` | Dialog, Form, List, Actions | — | Visual outstanding · 3 passing module checks |
| `find_links` | Dialog, Form, Actions | — | Visual outstanding · 11 passing module checks |
| `find_replace` | Dialog, Form, Actions | — | Visual outstanding · 7 passing module checks |
| `flare_options` | Dialog, Form, Preview | — | Visual outstanding · 5 passing module checks |
| `flatten` | Dialog, Form, Preview | — | Visual outstanding · 3 passing module checks |
| `flattener_presets` | Form, Actions | — | Visual outstanding · 3 passing module checks |
| `form` | Dialog, Form, List | — | Visual outstanding · 4 passing module checks |
| `free_distort` | Dialog, Form, Preview, Actions | — | Visual outstanding · source reviewed |
| `freehand` | Dialog, Form, Preview | — | Visual outstanding · 8 passing module checks |
| `gradient_stop` | Dialog, Form, Actions | — | Visual outstanding · 4 passing module checks |
| `graph_data` | Dialog, Form, List, Actions | — | Visual outstanding · 10 passing module checks |
| `graph_design` | Dialog, Form, List, Actions | — | Visual outstanding · 3 passing module checks |
| `graph_type` | Dialog, Form, List | — | Visual outstanding · 16 passing module checks |
| `graphic_style_options` | Dialog, Form | — | Visual outstanding · 1 passing module check |
| `halftone` | Dialog, Form, Preview | — | Visual outstanding · source reviewed |
| `host` | Dialog | — | Visual outstanding · source reviewed |
| `hpgl_options` | Dialog, Form, List, Actions | — | Visual outstanding · source reviewed |
| `hyphenation` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `import_pdf` | Dialog, Form, Actions | — | Desktop screenshot and AX |
| `indexed_color` | Dialog, Form, Preview | — | Visual outstanding · 1 passing module check |
| `javascript_files` | Dialog, Form, List, Actions | — | Visual outstanding · 3 passing module checks |
| `justification` | Dialog, Form, Preview | — | Visual outstanding · 6 passing module checks |
| `kinsoku_sets` | Dialog, Form, Actions | — | Visual outstanding · 8 passing module checks |
| `layer_color` | Form | — | Visual outstanding · source reviewed |
| `layer_options` | Dialog, Form, Preview, Actions | — | Visual outstanding · 11 passing module checks |
| `layers_panel_options` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `liquify` | Dialog, Form | — | Visual outstanding · 1 passing module check |
| `live_paint_bucket` | Form, Preview | — | Visual outstanding · source reviewed |
| `live_paint_gaps` | Dialog, Form, Preview | — | Visual outstanding · 4 passing module checks |
| `live_paint_selection` | Form | — | Visual outstanding · source reviewed |
| `missing_fonts` | Dialog, Form, Actions | — | Visual outstanding · 13 passing module checks |
| `missing_links` | Dialog, Form, Actions | — | Visual outstanding · 9 passing module checks |
| `navigator_panel_options` | Dialog, Form | — | Visual outstanding · 1 passing module check |
| `new_brush` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `new_color_group` | Dialog, Form | — | Visual outstanding · source reviewed |
| `new_document` | Dialog, Form, List, Preview, Actions | — | Desktop screenshot and AX · 10 passing module checks |
| `new_swatch` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `new_text_style` | Dialog | — | Visual outstanding · source reviewed |
| `object_dialogs` | Dialog, List, Preview | — | Visual outstanding · source reviewed |
| `object_mosaic` | Dialog, Form, Actions | — | Visual outstanding · 9 passing module checks |
| `objects_on_path_options` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `office_export` | Dialog, Form | — | Visual outstanding · source reviewed |
| `option_form` | Dialog, Form, Preview | — | Visual outstanding · 2 passing module checks |
| `package` | Dialog, Form | — | Visual outstanding · source reviewed |
| `para_style_options` | Dialog, Form, List, Actions | Yes | Visual outstanding · 12 passing module checks |
| `path_ops` | Dialog, Form, List, Preview | Yes | Visual outstanding · source reviewed |
| `pathfinder_options` | Dialog, Form | — | Visual outstanding · source reviewed |
| `pdf_presets` | Form, Actions | — | Visual outstanding · 2 passing module checks |
| `perspective_grid` | Dialog, Form, List, Actions | — | Visual outstanding · source reviewed |
| `perspective_options` | Dialog, Form, List | — | Visual outstanding · source reviewed |
| `perspective_plane` | Dialog, Form, List | — | Visual outstanding · 2 passing module checks |
| `perspective_presets` | Dialog, Form, List, Actions | — | Visual outstanding · source reviewed |
| `pixel_snap_options` | Dialog, Form | — | Visual outstanding · source reviewed |
| `place` | Dialog, Form | — | Visual outstanding · source reviewed |
| `placement_options` | Dialog, Form | — | Visual outstanding · source reviewed |
| `plugin` | Dialog, Form, Preview, Actions | — | Visual outstanding · source reviewed |
| `png_options` | Dialog, Form | — | Visual outstanding · source reviewed |
| `preset_manager` | Dialog, Form, List, Actions | — | Visual outstanding · source reviewed |
| `preview` | Preview | — | Visual outstanding · 3 passing module checks |
| `preview_folders` | Host/adapter | — | Visual outstanding · source reviewed |
| `print` | Dialog, Form, List, Preview, Actions | — | Desktop screenshot and AX |
| `print_presets` | Actions | — | Visual outstanding · source reviewed |
| `profile_mismatch` | Dialog, Form, Actions | — | Visual outstanding · 3 passing module checks |
| `proof_setup` | Dialog, Form, Preview, Actions | — | Visual outstanding · 13 passing module checks |
| `psd_import` | Dialog, Form | — | Visual outstanding · 11 passing module checks |
| `psd_options` | Host/adapter | — | Visual outstanding · source reviewed |
| `raster_effects` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `rearrange_artboards` | Dialog, Form, List | — | Visual outstanding · 2 passing module checks |
| `recolor` | Dialog, Form, List, Preview, Actions | — | Visual outstanding · 65 passing module checks |
| `relink` | Dialog, Form, List, Actions | — | Visual outstanding · 5 passing module checks |
| `rename_artboards` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `revolve` | Dialog, Form, List, Actions | Yes | Visual outstanding · 14 passing module checks |
| `revolve_gizmo` | Dialog, Form, Preview, Actions | — | Visual outstanding · 12 passing module checks |
| `revolve_lights` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `safe_mode` | Dialog, Form | — | Visual outstanding · source reviewed |
| `saturate` | Dialog, Form, Preview | — | Visual outstanding · 1 passing module check |
| `save_brush_library` | Form | — | Visual outstanding · source reviewed |
| `save_for_web` | Dialog, Form, List, Preview | — | Visual outstanding · 33 passing module checks |
| `save_library` | Dialog, Form, List | — | Visual outstanding · source reviewed |
| `save_options` | Dialog, Form, List, Preview, Actions | — | Visual outstanding · 15 passing module checks |
| `save_pdf` | Dialog, Form | — | Desktop screenshot and AX · 33 passing module checks |
| `save_style_library` | Form | — | Visual outstanding · source reviewed |
| `save_swatch_library` | Dialog, Form | — | Visual outstanding · source reviewed |
| `save_symbol_library` | Form | — | Visual outstanding · source reviewed |
| `saved_names` | Dialog, Form, List, Actions | — | Visual outstanding · source reviewed |
| `screen_formats` | Form, List, Actions | — | Visual outstanding · source reviewed |
| `script_check` | Host/adapter | — | Visual outstanding · source reviewed |
| `script_run` | Dialog, Form, Actions | Yes | Visual outstanding · source reviewed |
| `shape_builder_options` | Form, Preview | — | Visual outstanding · 3 passing module checks |
| `shapes` | Dialog, Form, List, Preview | — | Visual outstanding · 13 passing module checks |
| `shortcut_import` | Dialog, List, Actions | — | Visual outstanding · source reviewed |
| `simplify_slider` | Form, Preview, Actions | — | Visual outstanding · source reviewed |
| `slices` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `smart_punctuation` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `smooth_slider` | Host/adapter | — | Visual outstanding · source reviewed |
| `spot_colors` | Dialog, Form | — | Visual outstanding · source reviewed |
| `svg_filter` | Dialog, Form, List, Actions | — | Visual outstanding · 5 passing module checks |
| `svg_options` | Dialog, Form, Preview, Actions | — | Visual outstanding · 20 passing module checks |
| `swatch_conflict` | Dialog, Form, Actions | — | Visual outstanding · source reviewed |
| `swatch_options` | Dialog, Form, Preview | — | Visual outstanding · 1 passing module check |
| `symbol_delete` | Dialog, Form | — | Visual outstanding · source reviewed |
| `symbol_options` | Dialog, Form, List | — | Visual outstanding · source reviewed |
| `symbolism_options` | Dialog, Form | — | Visual outstanding · 2 passing module checks |
| `tate_chu_yoko` | Dialog, Form | — | Visual outstanding · 3 passing module checks |
| `text_export` | Dialog, Form | — | Visual outstanding · source reviewed |
| `text_import` | Dialog, Form | — | Visual outstanding · 3 passing module checks |
| `three_d` | Dialog, Form, Preview | — | Visual outstanding · source reviewed |
| `three_d_classic` | Dialog, Form, Preview, Actions | — | Visual outstanding · 1 passing module check |
| `three_d_materials` | Dialog, Form, List, Actions | — | Visual outstanding · source reviewed |
| `three_point_arc_options` | Dialog | — | Visual outstanding · source reviewed |
| `tiff_bmp_tga` | Dialog, Form | — | Visual outstanding · source reviewed |
| `tile_edge_color` | Form | — | Visual outstanding · 2 passing module checks |
| `tool_options` | Dialog, Form | — | Visual outstanding · source reviewed |
| `tools` | Dialog, Form, List | — | Visual outstanding · source reviewed |
| `tracing_presets` | Dialog, Form, List, Actions | — | Visual outstanding · 7 passing module checks |
| `track_cube` | Form, Actions | — | Visual outstanding · 7 passing module checks |
| `transform` | Dialog, Form, Preview | — | Visual outstanding · 7 passing module checks |
| `transform_each` | Dialog, Form, Preview, Actions | — | Visual outstanding · 4 passing module checks |
| `variables` | Dialog, Form, List | — | Visual outstanding · 9 passing module checks |
| `variation` | Dialog, Form | — | Visual outstanding · source reviewed |
| `warichu` | Dialog, Form | — | Visual outstanding · 3 passing module checks |
| `warp_effect` | Dialog, Form | — | Visual outstanding · source reviewed |
| `width_point` | Dialog, Form, Actions | — | Visual outstanding · 30 passing module checks |

## Additional entry points

| Family | Ownership and review scope |
| --- | --- |
| Home, templates, recent items and New Document | Dashboard and preset browser. Home uses Craft lists, the document dialog uses responsive fields and the host footer. |
| Contextual Properties | Artboard, document, guides, anchors, single path, clipping group or contents, text, placed image, trace, graph, dimension, objects on path, live shape, multi-selection, repeat, blend and symbol actions. Raw More properties disclosure inherits the root style. |
| Tool drawers, rail and colour wells | Single/double drawing rails, paint and mode controls, sheet rail, flyouts, command search and custom toolbars. Swatches, document colours, brush previews, spot samples, highlight overlays and thumbnails have independent content paint. |
| Menus and transient surfaces | App commands, native macOS menu bar, context menus, tooltips, popovers, disclosure rows, colour picker and docked/floating panel menu. Craft owns item measurement and focus. |
| Agent | Title control, setup by client, manual setup, activity, progress, cancellation, failure and review. App-owned setup and activity contain raw egui controls. Descriptions and session permissions share the original command path. |
| Production | Output viewport, Sheet, single-panel and kit controls, spot colours, source-linked palette, preflight findings, separations and export actions. Numeric changes go through the existing commands. |
| Applications and files | Preferences, native open/save/folder services, missing files/fonts, confirmations, recovery, unsaved changes, Safe Mode, job status, scripts and add-on parameter dialogs. The OS owns system picker visuals. |
| Workspaces and windows | Saved custom arrangements, inherited presets, floating groups, detached document windows and separate preference windows. Viewports receive the Craft frame environment. The egui context carries the fallback style. |

The drawing renderer, guide colour choices, layers’ user-assigned colours, gamut plots, icon artwork and print/separation previews are content. They retain their own colour data. Changes to reusable generic widget layout, scrolling, native child-window accessibility adapters and menu rendering belong to the pinned shared libraries if required.

## How to interpret the coverage

A panel registration check verifies the expected native tab or heading and records the window and accessibility tree. It does not exercise every tool offered inside the panel. The dialog module counts cover passing tests declared under that module. Other frontend tests may exercise the same code from an integration entry point.

The native fixture exercises the empty, single path, text, clipping-group and mixed-selection Properties states. More specialised inspectors such as trace, dimensions, blend and symbol instances retain their source audit and relevant automated tests. Their desktop pixel review is outstanding. Review of dynamically named library panels covers the shared preset browser and registered Libraries panel. Each possible installed library is outside the native sample.

The default file, save and folder pickers belong to macOS. The review uses synthetic paths for the app-owned PDF import, export and print settings dialogs. The system print handoff, each third-party import or export extension, VoiceOver speech, macOS Increase Contrast, inactive-window switching across applications and individual tooltip delays remain outstanding. The frontend recovery tests cover restore, discard, background writes and failure messages. A live crash/recovery session remains outstanding.
