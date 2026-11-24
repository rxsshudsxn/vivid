# M0.1 · Real-world compatibility and baseline risk

**CONDITIONAL GO for the VectorCraft foundation. Hold production release and unattended panel generation.** All seven supplied Illustrator documents opened. All ten artboards rendered and exported at the expected physical size. Six documents survived a native save, close and reopen with the same artwork and image data. One missing external image prevented a faithful native save. A different file lost its private editing hierarchy. The default D05 import visibly lost black detail in print. Explicitly opening its embedded print view recovered that detail with reduced editability.

The engine provides useful paths, clipping masks, object IDs, offsets and named separations. A professional workflow still needs an explicit choice of manufacturing boundary, a way to identify imports with reduced editability, and verification of the delivered plates. No production feature or importer change is part of M0.1.

| Record | Value |
| --- | --- |
| Investigation | 25 November 2026, Apple M4, macOS 27.0.1, VectorCraft 0.24.1 |
| Accepted Vivid base | `32f6920685df9498a92cd29fc865774bdc92cb4a` |
| Engine and lockfile | VectorCraft `4fbca02f5bb2101e55c7598124a7d79a9f05ad08` |
| Branch | `codex/vivid-m0-1-compatibility` |
| Inputs and evidence | User-supplied originals in `local-fixtures/`. Private ID mapping, file digests, native saves, exported PDFs, renders and review index in `local-evidence/m0-1/`. Both roots are Git-ignored. |

## Per-document results

IDs follow the sorted input paths in the private manifest. Dimensions are page width × height in millimetres, rounded to 0.1 mm. Each original PDF crop box matched its trim box. Both the imported native artboards and the exported PDF pages matched their corresponding source dimensions within 0.05 pt (under 0.02 mm). Page order and count matched across all seven files. The six successful native round trips also retained the exact native artboard records, including positions and names.

| File | Artboards in source order, mm | Objects / top-level layers | Native round trip | Printed PDF and visual finding |
| --- | --- | ---: | --- | --- |
| D01 | 4822.2 × 1806.2 · 1685.7 × 1505.7 | 1,071 / 1 | **Blocked** by missing external raster. Print-view derivative passed. | 2 pages exported directly. Native blue differs from the reference display. Three import warnings cover the low-resolution proxy, two expanded appearances and an artwork discrepancy. |
| D02 | 1459.2 × 1274.1 | 1,233 / 2 | Passed, also opened in the desktop | 1 page. Panel layout and lettering align at overview scale. Neutral background and dark blue differ in the native display. No import warnings. |
| D03 | 1459.2 × 1274.1 | 1,584 / 2 | Passed | 1 page. Fine outlines are visible in the reference and export. Native display colour differs. No import warnings. |
| D04 | 1590.6 × 1234.1 | 5,668 / 1 | Passed | 1 page. Broad layout agrees. One brush was omitted from the brush library and the importer warned of an appearance discrepancy. One editable gradient is present. |
| D05 | 4838.1 × 2212.3 · 1802.7 × 2349.8 | 2,552 / 1 | Passed | 2 pages. **Page 2 loses black detail** on the left arm of the upper fork-shaped panel in both the native view and the print PDF. The importer warned that the layer art differs from the saved page. The explicit print-view derivative restored the detail. |
| D06 | 405.7 × 752.6 | 685 / 1 | Passed for the imported subset | 1 page. The private editing stream exceeded the importer’s 512 MB decompression limit. Two warnings identify PDF fallback and lost off-artboard art. Paths and images remain editable, with no native groups or clipping groups. |
| D07 | 3544.7 × 1684.1 · 1200.0 × 2566.3 | 19,967 / 2 | Passed | 2 pages. The named cut plate survives independent separation. The composite preserves the broad layout, with visible blue differences in the native view. No import warnings. |

**D01 save boundary.** The missing linked image refers outside the granted artwork roots. The native saver refused to serialize that reference. The Links command reported the image still missing when asked to embed it. The original session could render and write a print PDF. For structural measurements only, a fresh session omitted the single missing image, saved an analysis copy and undid that edit. The restored inspected layer tree matched its pre-edit state. A faithful D01 native reopen remains unverified until the owner supplies and relinks the asset.

**Save verification.** A fresh safe-mode headless session opened each original with read access to the supplied files and write access to its own output directory. For D02–D07, the sequence was native save, explicit close, reopen, inspect, second native save, and all-artboard PDF export with editing attachment disabled. The reopened session had a new document UID. The serialized layer tree, IDs, image resource map and native binary image payloads matched. Only the modified timestamps changed in D04 and D07. Every document field compared equal in the other four files. D02 was also visibly reopened in a separate VectorCraft macOS window. The private desktop capture shows the saved CMYK document.

**Print-view alternative for D01 and D05.** We separately opened each original with the registered `document.open` command and `editingData:false`. Both derivatives saved, closed, reopened with a new document UID, retained their inspected layer trees and artboards, and exported both pages. D01 produced 575 objects, including 41 clipping groups and two image placements. D05 produced 1,233 objects, including 56 clipping groups and one image. Neither derivative contained native compound nodes. At the same thumbnail threshold used below, the independently rendered exports differed from their source print views by 0.00% on all four pages, rounded. In the D05 page 2 detail at a 3,200 px long edge, 16,608 source-dark pixels became light in the default export. All 16,608 returned to within 32 levels per channel of the source in the print-view export. The private review index links the enlarged comparison and both alternate PDFs. This route can supply a print reference while the original editing master and its dependencies remain necessary for production edits.

### Repeating the checks locally

Use the private manifest to choose an original and an empty output directory under the ignored evidence root. Launch the baseline CLI with `--safe-mode mcp --headless`, grant read roots for those two directories and grant a write root only for the output directory. Negotiate MCP and call the following sequence. Use absolute paths for the file arguments.

1. Call `open_file` and retain its warnings and missing-link list. Record `doc_inspect`. Call `screenshot` once per zero-based artboard at `scale = 1000 / max(width, height)`.
2. Call `save_file` with a fresh native path, `compress:false`, `preview:false` and `options:{"pdfCompatible":false}`. This isolates native persistence from the PDF writer. Call `command_run` with `file.close`, reopen the new file, inspect it, render again and save a second native copy.
3. Run `file.export` with `format:"pdf"`, `range:"all"` and `preserveEditing:false`. For a failed native save, retain the refusal and run the print export directly from a fresh import. This was the default D01 route. To repeat the print-view comparison, start a fresh session, substitute `command_run` with `id:"document.open"` and `params:{"path":"…","editingData":false}` for the initial open, then repeat the save and export sequence.
4. Render the original AI and exported PDF separately with Poppler 26.04.0 using `pdftoppm -cropbox -scale-to 1000 -png INPUT PREFIX`. Use `pdffonts`, `pdfimages -list`, pypdf 6.7.5 and the source XMP for independent inventories. Use Ghostscript 10.08.0 with `-dSAFER -dBATCH -dNOPAUSE -dUseCropBox -sDEVICE=tiffsep -r24` and a fresh output prefix to compare the actual spot plates.

### Verification scope

The locked release build completed in 35m 08s with `cargo build --release --locked -p vectorcraft -p vectorcraft-cli`. The rebuilt arm64 desktop and CLI had the same SHA-256 digests as the [M0 binaries](M0_FOUNDATION.md), including the macOS application bundle launched for this assessment. The three unused Cargo patches and the desktop’s unused `discard_marked_text` warning recurred.

M0.1 exercised the release CLI on the supplied corpus, verified a saved D02 document in the native macOS application, and passed `cargo fmt --all -- --check`. The desktop evidence includes a CoreGraphics window capture. System Events lacked assistive access for a new accessibility inspection. All seven original file sizes and SHA-256 values were checked again after the experiments. The [M0 results](M0_TEST_RESULTS.md) supply the workspace-wide test counts and failing cases. M0.1 did not rerun the full suite or change an application source file, test or lint setting.

### Editable artwork inventory

Counts below come from the native document, including hidden layer-tree artwork. Group counts include clip groups. Mask depth is the maximum number of nested clipping groups. A Bézier anchor is counted when it has a noncoincident incoming or outgoing handle. Image counts are placements, so several placements may share one asset. D01 uses its original inspection for image counts and the single-image-omitted derivative for detailed path and paint measurements.

| File | Groups / clip groups / mask depth | Path / compound nodes | Bézier anchors | Raster placements | Applied gradient / opacity / blend / opacity-mask nodes or items |
| --- | --- | --- | ---: | ---: | --- |
| D01 | 119 / 40 / 2 | 779 / 168 | 5,039 | 3 embedded + 1 missing link | 0 / 0 / 0 / 0 on measured derivative |
| D02 | 175 / 8 / 1 | 776 / 277 | 8,062 | 3 | 0 / 3 / 3 / 3 |
| D03 | 241 / 20 / 1 | 991 / 344 | 12,575 | 6 | 0 / 6 / 6 / 6 |
| D04 | 284 / 12 / 2 | 5,004 / 351 | 76,847 | 28 | 1 / 17 / 17 / 28 |
| D05 | 190 / 51 / 2 | 2,046 / 314 | 16,849 | 1 | 0 / 0 / 0 / 0 |
| D06 | 0 / 0 / 0 | 675 / 0 | 27,530 | 9 | 0 / 0 / 0 / 9 |
| D07 | 304 / 74 / 3 | 18,906 / 755 | 126,753 | 0 | 0 / 11 / 0 / 0 |

Independent PDF inspection found cubic drawing operators in every source. Optional-content layer names matched all imported top-level layer names. Neither observation proves that every original Illustrator object, control point or hidden group survived. D06 illustrates this directly: its reference page uses clipping operators, while the imported native tree has no editable clipping groups. D01 explicitly expanded some appearances. D04 retains an editable gradient, although the source page’s shading operator was absent from the exported drawing streams inspected. Similar-looking output can have a different internal representation.

All measured native clipping boundaries were paths or compound paths, including D07’s 68 simple and six compound masks. Independent raster inspection found the same soft-mask counts in the source and exported PDFs for D02, D03, D04 and D06 (3, 6, 28 and 9 respectively). D02, D03 and D04 used fewer image entries in the export than in the input. Native image payloads survived save and reopen in all six successful cases. These checks establish persistence and mask presence. Approval of fine transparency and blending still requires visual inspection at delivery scale.

**Text, symbols and links.** All seven input print views had zero listed fonts and no text objects in the inspected page/form streams. None of the seven imported layer trees contained live type. Visible lettering therefore supplies no evidence for editing type, missing-font substitution or font metrics. D01–D05 and D07 contained six native symbol definitions each. D06 contained none. No layer-tree symbol instances were observed, so this corpus cannot establish that authored Illustrator symbol relationships survive. The D01 external raster link is distinct from a native symbol or a production instance.

### CMYK, swatches and plates

All seven opened in CMYK. The native palette counts include global spot swatches. Source palette names came from the Illustrator file’s XMP colourants. Exact-name coverage can undercount equivalent or localized entries. It measures the identity an automated job could actually resolve by name. XMP does not independently establish every process swatch’s global-link semantics.

| File | Native swatches / global / spot | Source XMP names matched | Source spot names matched as native spots | Comparable named CMYK values within 0.1 percentage point | Distinct source process tuples also found in export |
| --- | --- | --- | --- | ---: | --- |
| D01 | 54 / 6 / 1 | 45 / 67 | 1 / 1 | 45 / 45 | 6 / 6 |
| D02 | 47 / 0 / 0 | 40 / 57 | 0 / 0 | 40 / 40 | 6 / 6 |
| D03 | 47 / 0 / 0 | 40 / 57 | 0 / 0 | 40 / 40 | 7 / 7 |
| D04 | 47 / 0 / 0 | 40 / 57 | 0 / 0 | 40 / 40 | 10 / 10 |
| D05 | 61 / 14 / 6 | 54 / 73 | 6 / 7 | 53 / 53 | 12 / 13 |
| D06 | 38 / 1 / 1 | 3 / 59 | 1 / 2 | 3 / 3 | 10 / 10 |
| D07 | 62 / 12 / 4 | 53 / 74 | 4 / 4 | 53 / 53 | 1,985 / 2,117 |

The last column compares explicit process paint operands in page and referenced form streams, including four-channel ICC colour spaces, rounded to three decimals. It excludes raster pixels and evaluates distinct tuples across a document. D05’s unmatched tuple was process black. Another PDF colour space can represent black, so the tuple alone cannot identify the cause of the page 2 defect. Each unmatched D07 tuple had an exported neighbour within 0.001 per channel at this precision. Each native palette contained four gradient swatches, while only D04 had an applied gradient paint in the measured artwork.

Three sources painted a named spot separation. D05 and D06 preserved the respective ink names and D07 preserved its named cut ink on both pages. Ghostscript independently separated the inputs and exports at 24 dpi. With a separation pixel considered inked below grayscale 245, intersection divided by union was 1.0000 for the D05 and D06 page 1 plates and 0.9996 / 0.9997 for D07 pages 1 / 2, rounded to four decimals. A separate D07 vector comparison followed PDF form transforms to page coordinates. The input and output both contained 29 cut strokes on page 1 and 42 on page 2. All 621 and 759 line/cubic segments respectively matched one-to-one, allowing reversed direction. The maximum paired endpoint or control-point displacement was 0.00136 pt (under 0.0005 mm). This comparison measures the encoded centrelines before clipping and stroke expansion. D05’s white plate can agree while its composite loses detail. A separate native spot rectangle also produced a named PDF separation with an actual paint operation. Cutter tolerances, overprint behaviour on a specific RIP and press colour still need physical approval.

### Visual verification and owner review

Open the private `local-evidence/m0-1/review.html` on this machine. It identifies the source for each ID and links each page’s independent source render, native renderer preview and independently rendered exported PDF. The private contact sheet is `comparison.png`. The review index includes the enlarged D05 page 2 detail and full-size D07 cut plates for both original and exported pages. Native previews came from VectorCraft’s artboard renderer. Poppler rendered both PDFs. For each page, transparent pixels were composited on white, the images aligned to the source thumbnail, and the fraction of pixels with any RGB channel differing by more than 32/255 measured at a 1,000 px long edge. These figures describe a screen comparison and are sensitive to colour conversion, resampling and antialiasing.

| File | Native vs source, % per page | Export vs source, % per page |
| --- | --- | --- |
| D01 | 1.27 / 2.43 | 0.01 / 0.00 |
| D02 | 2.85 | 0.03 |
| D03 | 3.86 | 0.03 |
| D04 | 1.95 | 0.03 |
| D05 | 2.51 / 3.22 | 0.00 / 0.26 |
| D06 | 9.20 | 0.68 |
| D07 | 4.90 / 2.44 | 0.05 / 0.00 |

Values printed as 0.00% are rounded. The D05 defect is visible in a small area of a mostly white page. For D02–D07 the eight before/after native artboard renders had identical dimensions and identical decoded RGBA pixels. The source PDF is an independent view of the saved print appearance. It cannot certify editability, correct hidden content, or the intended cut line.

#### Owner decisions from the private artwork review

| Artwork | Confirmed production intent |
| --- | --- |
| D05, page 2 | Retain the black pattern on the left arm of the upper fork-shaped panel. The original print view shows the intended artwork. The default export fails this requirement. |
| D06 | Accepted as **print-reference-only artwork** after review of the PDF fallback. Use the original Illustrator master for revisions that require its editing structure. |
| D07, page 1 | Use this page as the assembly reference. Exclude it from cutter output. |
| D07, page 2 | Use this page as the cut sheet. Keep the oval slots open to the outer edge. Treat each occurrence of “17” and “51” as a separate decal. |

D01 still needs its linked raster. A press or vendor proof is needed for colour, white ink, overprint and actual cut registration. Live-type and linked-symbol jobs need representative source files before either can be approved.

## Production architecture findings

| Question | Experiment and implication |
| --- | --- |
| Can a panel be identified reliably? | All imported clip groups examined were unnamed. D07 has 91 native strokes linked to the cut ink, including 77 closed paths and 14 compound nodes. Six other documents supplied no equivalent verified named cut plate. A clip can mask a decorative fragment inside another clip. Present boundary candidates and persist the operator’s confirmed choice, including the intended holes. A count of groups or strokes is not a panel count. |
| Does original art survive outside a mask? | On a private working copy of D04, releasing nested clip group 3186 exposed content measuring 1419.953 × 1574.491 pt. Its editable mask, path 3185, measured 321.795 × 387.270 pt. Undo restored the same inspected group. The result proves excess art exists in that group. Bleed coverage still has to be checked all around each selected boundary. |
| Do nested transforms retain physical size? | A 40 × 10 pt native rectangle was grouped, scaled by 2 × 3, grouped again, then rotated 90° and translated. The independently expected bounding box was (160, 30), 30 × 80 pt. The engine returned exactly those values before save and after reopen. Imported page dimensions independently matched for all real files. Manufacturer dimensions for individual panels remain unverified. |
| Can IDs anchor production links? | The six default-import round trips retained their imported layer trees and IDs across new session UIDs. Duplicating D04’s sample group produced 131 IDs disjoint from the 131 IDs in the original subtree. The original inspection was identical after duplication and undo. Document-local node IDs are a viable anchor. A future schema must persist the source reference, define deletion and duplicate semantics, and surface missing sources. |
| Can native offsets generate bleed? | The registered offset command applied a 3 mm round-join outset to the released D04 mask. The new path measured 338.793 × 404.277 pt and its source kept its original bounds. Width and height increased by about twice 3 mm. Undo restored the clip. The fallible offset implementation has an explicit complexity budget. It is a candidate for boundary generation. It cannot supply missing pixels or prove complete coverage, and this sample does not qualify holes, tight corners or self-intersections. [Native offsets](../../../crates/pathops/src/offset.rs) |
| Can PDF carry the cut ink? | Actual separation rasters confirm a named cut plate for D07, and the controlled native swatch test verifies the writer independently. The document ink identity, contour geometry, tint and print settings must travel through export. Require plate inspection on representative output before release. |

## Stack overflow assessment

The retained macOS crash report identifies the failure stage more precisely than M0’s interleaved test log. The faulting thread was in the PDF writer’s recursive traversal of groups and measured children during PDF export. Of the 295 recorded frames on the faulting thread, 277 belonged to the PDF writer. The callers were the native-open robustness helper and its symbol-survival helper. A symbol-count summary is retained in the private evidence as `harness-summary.json`. Of the three upstream tests that call the latter, the two other tests had already reported success. This identifies `symbols_in_symbols_are_drawn_only_so_deep` with high confidence. The stored trace does not distinguish the two symbol examples within that test or supply an individual input file. This assessment used existing crash evidence and source inspection. [M0 test report](M0_TEST_RESULTS.md) · [Test harness](../../../crates/engine/tests/import_fuzz.rs) · [PDF node traversal](../../../crates/pdf/src/export/nodes.rs)

The harness gave the thread a 1 MiB stack. Repeated PDF traversal frames support stack exhaustion while processing nested artwork. The observed failure occurred after opening a native document, while producing PDF. It does not establish an Illustrator parser crash. None of the seven supplied files terminated its worker. A sufficiently deep legitimate design remains a plausible exposure, particularly where symbol expansion increases the traversed depth. The boundary in an ordinary macOS release session is unmeasured.

Desktop PDF export and PDF-compatible native save can reach the same writer. An in-process worker improves responsiveness but cannot contain a process abort. The M0 crash ended its test process despite the panic guard. Desktop termination is therefore possible if that condition is reached. No live desktop crash was observed in this investigation. [Background work](../../../crates/ui-egui/src/background.rs) · [Engine guard](../../../crates/engine/src/guard.rs)

**Upstream and proposed mitigation.** On 25 November, fetched upstream main `8e7a6142fccc26f6aba3e1627e30202a1a9f79de` was eight commits beyond the fork. Neither the PDF crate, lockfile nor implicated harness changed. A read-only public PR search found earlier importer and metadata depth fixes. No verified fix for this writer path was identified. For the next import/export reliability milestone, propose a narrowly scoped preflight that checks expanded artwork traversal iteratively against a justified budget and returns a typed refusal before output replacement. Cover the shared writer, including native saves with PDF enabled. Verify preservation of the original and successful output for ordinary jobs. A tested iterative writer is appropriate if valid production depth exceeds that budget. The release limit and smallest correct patch need separate review. [Upstream comparison](https://github.com/storytold/vectorcraft/compare/4fbca02f5bb2101e55c7598124a7d79a9f05ad08...8e7a6142fccc26f6aba3e1627e30202a1a9f79de)

## Inherited failures and release risk

A means potential blocker for the named workflow. B means relevant but non-blocking for this foundation decision. C means outside the initial production requirements. Classifications below use the failing M0 assertion, including cases that failed before the behaviour under test could be reached. Nine tests are A, twelve are B and two are C. Four Clippy findings are B and six are C. The ten Clippy findings still collectively block the upstream CI gate regardless of individual product risk.

| M0 test | Class | Evidence and affected workflow |
| --- | :---: | --- |
| `canvas::tests::cmd_enter_ends_text_editing_and_keeps_the_text` | A | On macOS the expected Ctrl+Enter line break was absent before the test reached its Cmd+Enter assertion. Verify live type input before approving editable production text. |
| `chrome::tests::the_app_bar_gives_up_its_right_hand_controls_in_order` | B | Search width changed at a responsive breakpoint. A layout failure, with no measured frame-time regression. |
| `menus::tests::help_f1_opens_discover_without_a_document` | C | Missing expected help search result on an empty workspace. |
| `menus::tests::the_bar_starts_at_file` | B | The observed macOS bar begins with the application menu. Check native menu expectations before changing the interface. |
| `palette::tests::a_dialog_opened_without_a_press_closes_a_flyout_the_drawer_and_a_menu` | B | The harness could not locate the Object menu node. Modal dismissal and accessibility remain unverified. |
| `palette::tests::rows_show_where_each_result_lives` | B | Palette command-location text disagreed with the expected breadcrumb. Affects command discovery. |
| `panels::variables::tests::the_data_set_box_refuses_an_empty_or_taken_name` | B | Entering the same name added an undo step. Relevant to history integrity. No damaged artwork was shown. |
| `tests::automation::a_person_cannot_approve_an_install_question_automation_asked` | A | The approval control could not be located. Verify who can authorize a request before enabling agent-driven installs. |
| `tests::automation::automation_cannot_approve_a_plugin_install` | A | Missing expected dialog control leaves the agent approval boundary unverified. |
| `tests::automation::automation_cannot_approve_replacing_a_plugin` | A | Same missing-control failure for replacement of an installed plug-in. |
| `tests::automation::injected_keys_and_pointer_input_cannot_approve_a_plugin_install` | A | Expected approval control was absent. Independent human approval through the live UI requires a passing check. |
| `tests::picks::keyboard_shortcuts_export_text_writes_the_working_set_as_text` | C | Shortcut-list text output differs. This exporter is unrelated to artwork PDF export. |
| `tests::picks::the_window_stays_open_while_a_sheet_is_on_it` | A | A simulated close while a macOS file sheet was open failed the expected close-cancellation assertion. Verify unsaved documents and recovery before release. |
| `tests::plugin_runs::installing_a_heavy_filter_asks_first` | B | Expected approval button was missing. Relevant to enabling expensive plug-ins. No UI latency measurement failed here. |
| `tests::plugins::filter_dialog_previews_and_commits_one_undo_step` | B | Preview was absent before the undo assertion. Defer plug-in effect approval until preview, cancel and single-step undo pass. |
| `tests::plugins::installing_a_plugin_over_another_module_asks_first` | A | Expected approval control was missing for module replacement. |
| `tests::plugins::installing_a_plugin_that_lists_permissions_asks_first` | A | Cancellation did not clear the expected pending request. Verify consent state before enabling installs. |
| `tests::plugins::installing_a_plugin_that_reports_progress_says_so` | B | Approval control was missing before progress behaviour could be confirmed. |
| `tests::plugins::plugin_commands_are_menu_items_and_shortcut_entries` | B | Expected command entry was absent. Affects parity between command discovery and menus. |
| `tests::plugins::plugin_effects_open_the_effect_dialog_with_their_schema` | B | The answered effect dialog remained current. Relevant to modal interaction. |
| `tests::plugins::the_install_approval_waits_again_for_a_new_question` | A | A fresh approval prompt could not be verified. Require distinct consent per action. |
| `tests::selectall::the_in_window_edit_menu_acts_on_the_field_it_was_opened_from` | B | The harness found no painted Edit menu. Focus routing remains unverified. |
| `picker_rgb_fields_show_working_values` | B | Working-space RGB fields were absent after a missing-glyph diagnostic. Verify manual colour entry separately from the measured CMYK operands and separations. |

| Clippy site under `crates/` | Class | Interpretation |
| --- | :---: | --- |
| `color/src/oklab.rs:54` | B | Gamut-search input predicate. Colour subsystem, equivalent-expression diagnostic. |
| `color/src/oklab.rs:72` | B | Channel iteration in the same search. No incorrect spot or CMYK output demonstrated. |
| `trace/src/logo/pipeline.rs:550:16` | C | Boolean simplification in optional raster logo tracing. |
| `trace/src/logo/pipeline.rs:550:29` | C | Second simplification in the same condition. |
| `trace/src/subpixel.rs:367` | C | Optional raster-tracing corner predicate. |
| `trace/src/raster.rs:255` | C | Boolean simplification in raster trace input sizing. |
| `pathops/src/addons/pathtools/bridge.rs:301` | B | Bridge geometry input validation. The finding does not implicate the offset algorithm. |
| `pathops/src/addons/stencil.rs:91` | B | Stencil parameter validation. No demonstrated cut-boundary or clipping error. |
| `js/src/heap.rs:684` | C | Collapsible match in optional script heap accounting. |
| `js/src/xml.rs:356` | C | Boolean simplification in the optional script XML implementation. |

None of the 23 M0 assertions directly demonstrated failed curve geometry, clipping, PDF serialization, native file corruption or a UI timing budget violation. All ten [M0 performance budgets](M0_FOUNDATION.md#release-performance-baseline) passed. Interactive frame latency during these seven imports was not measured. The file-sheet and undo cases matter for document safety. The approval cases leave live agent consent unverified without demonstrating a bypass. The separate PDF stack abort, D05 appearance discrepancy and D06 structural fallback provide direct evidence of different risks. No test or lint configuration changed for M0.1.

## Decision and follow-up

| Release gate | Evidence required to close it |
| --- | --- |
| Editable master fidelity | Restore D01’s actual linked asset and round-trip the intact document within authorized roots. Distinguish D06-style PDF-only opens in user and agent results, and verify retention of authored history-independent structures on better-supplied examples. Add real live-text and linked-symbol cases. |
| Production appearance | Detect and resolve or explicitly refuse D05’s localized loss on the default route. Offer the verified print-view derivative as a separately identified proof when the owner accepts its reduced editability. The owner should approve the artboard and named-plate proofs at the required manufacturing scale. |
| Panel identification and bleed | Verify D07 cutter output against the confirmed page roles, open slots and separate number decals. Confirm any remaining ambiguous contours with the owner. Preserve source identity through duplication, deletion, undo and save. Exercise holes, narrow features, nested clips and coverage all around each edge. |
| Desktop and agent safety | Bound the shared PDF traversal, demonstrate a recoverable failure that preserves existing files, and qualify the A-class macOS file and agent approval cases before exposing those workflows. |

Defer optional script, tracing, help and shortcut-list cleanup to upstream maintenance. Keep the 10 inherited Clippy findings and the original failed tests visible. The foundation recommendation remains **CONDITIONAL GO**. **M1 is on hold** pending explicit operator approval.
