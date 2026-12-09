# M8 · Real-job print-and-cut qualification

M7 was approved at `7d92224032`. M8 started on 29 November 2026 on `codex/vivid-m8-d07-qualification` with a qualification run on the packaged M7 application, macOS 27.0.1, Apple silicon. The first two private trials exposed a spot-plate gap. The [30 November correction](#cut-plate-correction--30-november-2026) resolves the digital separation failure. Production-piece links, panel bleed and shop qualification remain open.

## M8 tasks and acceptance

| Task | Acceptance | Status |
| --- | --- | --- |
| 1. Establish the real job | Reimport the original from a private copy, save and reopen natively, use page 1 as assembly reference and export page 2 alone. | Passed for this run. |
| 2. Identify the pieces | Map cut geometry to the intended artwork at its existing position. Keep each oval slot open to the outer edge. Give each occurrence of 17 and 51 its own production identity, with both digits moving together. | The private Output map labels 36 existing groups in place. Each number decal moves and undoes as a unit. A subsequent operator request moved the active map review to a new, artboard-1-only native copy. See the final section. |
| 3. Qualify the cutter plate | Resolve the missing cut and verify one full-strength named cut separation, continuous at every intended boundary, with independent raster and vector comparisons and no process knockout. Add a synthetic regression for the failure once isolated. | Digital geometry and separation checks passed after the exporter correction below. |
| 4. Verify panel bleed and layout | Measure real exterior-art coverage per panel, around slots and adjacent pieces. Flag insufficient art, interfering bleed or unsupported boundaries. Compare placements, minimum spacing and stock margins against Output; preserve the existing arrangement for this job. | Pending. The current repeat-sheet command cannot represent this mixed-panel page. |
| 5. Verify persistence and delivery | Source edits, undo and native reopen preserve piece identities, page roles and settings. Desktop and automation must export the same approved job. Verify the target stock, process profile, cut plate and bleed before any physical trial. | Native import round trip checked. Production round trip and shop proof remain open. |

## Page 2 run

A SHA-256 check before and after testing matched the original to the M0.1 fixture manifest. The app saved a fresh native copy and reopened both artboards. The artboard dimensions and inspected cut-node identities, types and bounds survived the round trip. The bundled app opened the private native copy, selected the second artboard and displayed it in Output. The native window capture and its accessibility tree are in the private evidence directory.

Through headless MCP, the ordinary artboard export wrote a one-page PDF and a PDF/X-4 proof for artboard range 2. Neither included the assembly reference. Both matched the 1,200.00 × 2,566.34 mm cut sheet. The PDF/X-4 output embedded the generic CMYK profile. Page 2 showed 32 simple and 10 compound cut objects in the inspected native hierarchy. Independent PDF parsing matched all 42 source spot strokes individually with all 759 line and cubic segments. The greatest endpoint or handle difference was 0.00136 pt (under 0.0005 mm). The closest cut centreline to a stock edge was 3.47 mm, measured at true curve extrema. This measures the existing trim geometry. Panel bleed and inter-panel spacing still need qualification.

The lower oval retains the channel connecting its circular recess to the outside. The three 17s and three 51s occupy six distinct positions with two digit contours at each. Counting 42 strokes does not establish the number of manufactured pieces or persistent decal groups.

## Initial PDF/X-4 trials · 29 November 2026

| Check | Artboard export as imported | Same export after enabling overprint on the 42 page-2 cut strokes |
| --- | --- | --- |
| Reported export warnings | None | None |
| Vector cuts | 42 strokes, all 759 segments matched | Same |
| Stroke overprint in emitted PDF | Off, as in the source | On, mode 1 for all 42 strokes |
| Effect on process plates | Removing just the cut painting operations from a disposable PDF changed all four process plates at 36 dpi | All four process plates were pixel-identical with and without the cut painting operations |
| Spot separation vs original | 99.9605% inked-pixel overlap at 36 dpi | 99.2994% overlap. A local 216 dpi comparison confirmed a 121-pixel horizontal gap (14.23 mm) where the source and first proof are continuous |

Ghostscript rendered each separation. The overlap metric is the intersection divided by the union of inked pixels at grayscale below 245. The local detail uses the same physical crop at all three stages. The gap exists in the rendered spot plate even though the complete centreline is encoded. The responsible painting operation or transparency interaction still needs isolation. A cutter that reads only vector commands and a RIP that consumes separations may interpret these files differently. No physical cutter was driven.

The M7 linked-sheet command refused the unprepared native job before writing a PDF. A page-2 compound cut object was rejected by the single-path link command. Linking a simple cut stroke succeeded; the bleed and nesting commands then required a clipping boundary. An ordinary artboard export therefore provides a useful as-placed proof, but gives no assurance of per-panel bleed or clearance. Do not infer the approved 3 mm bleed of the synthetic M7 panel for D07.

## Repeat the 29 November trials privately

1. In the ignored `local-evidence/m8` directory, `trial.py` imports the M0.1 D07 source copy with the bundled CLI's headless MCP, saves and reopens the native file, and runs the two page-range exports and the linked-workflow checks. It verifies the original digest. The valid PDF command is `document.exportPdf` with `range: "2"`, `preserveEditing: false` and `preset: "PDF/X-4:2010"`.
2. `overprint.py` reopens the review drawing, verifies the 42 candidate IDs on page 2, runs `object.setOverprint` with those IDs and `stroke: true`, exports with overprint preserved, and undoes the temporary edit. The source drawing on disk is untouched.
3. `audit-final.py` matches transformed cut vectors and measures extrema. `final-process.py` tests knockout against an otherwise identical file with the 42 cut paints removed. `detail.py` reproduces the high-resolution comparison. These inspections use pypdf, Pillow, NumPy and Ghostscript. The private `review.html` links the native screenshot, PDFs, spot plate and enlarged details.
4. The release bundle built with `cargo xtask bundle`. File integrity, native reopen, desktop Output, command refusal, page selection, colour separation, and vector and raster checks ran on this build. This first run tested the unmodified M7 release. It reused the M7 Rust and lint baselines. The exporter change and its test results are recorded below. Git ignore checks cover all source copies, private proofs and screenshots.

The initial qualification checkpoint and its two trial results are preserved at `dd15544f50`.

## Cut-plate correction · 30 November 2026

**Cause.** The PDF writer places overprinting strokes inside form XObjects. The backend estimated an extremely thin cubic stroke’s painted bounds from an approximate stroke outline. Its upper bound fell 0.801 pt inside the D07 curve’s actual crest. A PDF form clips its content to its bounding box. At a shallow crest, that small vertical error removed a 14.23 mm horizontal span. Enlarging only the overprint form boxes in a disposable copy restored the missing section.

**Synthetic regression.** A closed outline with a single asymmetrical cubic, a 0.001 pt spot stroke and a solid four-colour background reproduced the failure independently of D07. The before-fix export missed 133 columns in the 360 dpi detail. The corrected detail contains ink in all 850 columns. The [Rust regression](../../../crates/pdf/src/tests/layers.rs) constructs the curve and checks the emitted form against its analytical extents. It failed on the previous implementation and passed after the fix.

**Correction.** When the exporter creates an overprint form for a stroked path, it includes the Bézier bounds expanded by half the stroke width in the form builder’s measurement. The bounds transform with the art, round outwards in form space and contribute to enclosing forms. The temporary drawing used to measure that extent is removed with the exporter’s internal marker before delivery. The native path, stroke width, ink, stacking order, overprint and artwork clipping remain intact.

**Digital acceptance.** The private full-size PDF/X-4 proof contains page 2 alone. Each of its 42 cut strokes matched a distinct source stroke, including all 759 line and cubic segments. Maximum endpoint or control-point displacement was 0.00136 pt. The page measures 1,200.00 × 2,566.34 mm, with the generic CMYK output intent. Every cut stroke uses overprint mode 1.

| Independent Ghostscript check | Result |
| --- | --- |
| Original location at 216 dpi | All 420 columns contain cut ink in the original and corrected plates. The previous export had 121 consecutive blank columns. |
| Full sheet at 72 and 216 dpi | Widening every cut form box in a disposable control changed zero spot-plate pixels at either resolution. Against the independently rendered Illustrator reference at 72 dpi, every inked pixel had a counterpart within one pixel in both directions. |
| Cyan, magenta, yellow and black at 72 and 216 dpi | Each decoded 8-bit plate was byte-identical to the corresponding previous overprint plate and to a disposable copy of the corrected PDF with only the 42 cut-stroke paint operations removed. The unadjusted source uses knockout and is a separate comparison. |

**Private review files.** Open `local-evidence/m8/fix/D07-page2-fixed.pdf` for the combined print and cut proof. The same directory contains `D07-cut-continuity.png`, the isolated `D07-CutContour.png`, `D07-process-plates.png` and the per-channel pixel hashes in `CMYK-comparison.json` (72 dpi) and `216dpi/decoded-hashes.json` (10,205 × 21,824 pixels per channel). The D07 artwork, application screenshots and exports are excluded from Git.

**Repeat.** Build the release bundle with `cargo xtask bundle`. The private `fix/reexport.py` reimports the digest-checked AI copy, verifies the 42 page-2 candidates, applies stroke overprint, saves a separate native review copy and exports range 2 through the bundled headless MCP. The original stays untouched. Run `fix/geometry.py` and `fix/ink.py` from the repository root to audit curves and graphics state. Pass the new PDF and an empty output directory to `fix/verify.py` for the whole-sheet separations, and the PDF to `fix/detail-fixed.py` for the 216 dpi close-up. Run `fix/highres.py` after the release checks to repeat the full-sheet comparison at 216 dpi. These checks use Ghostscript, pypdf, NumPy and Pillow. The macOS review window opens the new native copy in Output on artboard 2.

Run the synthetic regression without the private fixture.

```sh
cargo test --locked -p vectorcraft-pdf --lib overprinting_hairline_form_contains_the_entire_cubic
```

**Quality gates.** The full PDF library suite passed 703 tests with four existing ignored tests. Twenty engine tests covering production cut, nest and overprint also passed. The M7 six-copy fixture passed its independent stock, clearance, curve and five-plate verification after this change. Formatting, crate layering and whitespace checks passed. All-target Clippy for the PDF crate completed with no new diagnostic/source-file pair relative to the M7 lint log. The inherited full-workspace baseline was not rerun for this exporter change.

## Page 2 piece map · 30 November 2026

The private `piece-map/D07-piece-map.vivid` opens the two-artboard review drawing. Select artboard 2 in Output for the cut sheet. Artboard 1 remains the assembly reference. The map names the 36 existing artwork groups containing the 42 cut objects. The numbers 01–30 identify the ordinary groups. The three 17s and three 51s have individual A, B and C suffixes. Each decal retains both digit contours and its printed artwork under its original group ID.

A locked, nonprinting layer holds the 36 labels and the boundary review marks. The labels record the original sheet positions. The original groups remain editable. Piece 29 retains the open channel from the circular recess to the right edge. Its original perimeter is intact.

| Map locations | Operator decision before bleed |
| --- | --- |
| 01, 03, 30 | The amber loops trace three enclosed inner contours. Confirm whether each is an intended through-cut. |
| 22 and 24 | Two cut-line crossings are circled. Confirm which boundary to follow through this area, or whether both are intentional. |
| 26 with 20, 23 and 25 | The amber outline traces 26. Its boundary crosses 20 twice, 23 four times and 25 twice. Confirm which outlines should drive the cutter in this cluster. |

**Verification.** The packaged macOS app displayed the map on artboard 2 in Output. The reopened native document retained both original artboards and every original artwork node, ID, child order, coordinate, curve and style. The only changes to the original artwork tree were the 36 group names. A separate session moved each number decal 12 pt horizontally and 7 pt vertically. Both digit contours and all bounded group members moved together, the other mapped groups stayed in place, and Undo restored the original positions.

The ordinary page-2 PDF/X-4 export of the reopened document matched all 42 source cut strokes and all 759 segments on 1,200.00 × 2,566.34 mm stock. Maximum endpoint or control-point difference from the Illustrator reference was 0.00136 pt. The cyan, magenta, yellow, black and CutContour plates were each pixel-identical at 72 dpi to the corrected M8 proof. No label or review mark printed. The larger labelled image is a separate review rendering made with the overlay enabled for that rendering alone.

**Private reproduction.** The inputs and results are under `local-evidence/m8/piece-map/`. From the repository root, the local scripts `map.py`, `cross.py` and `make.py` identify the native groups, locate crossings and produce the editable copy. `validate.py` checks the native tree, labels and move/undo behaviour. `geometry.py` audits the PDF vector paths. Render `print-check.pdf` with Ghostscript tiffsep at 72 dpi to `plates/page.tif`, then run `plates.py` for the five decoded-channel comparisons. The desktop screenshot and accessibility captures are `page2-window.png`, `page2-window-ax.txt` and `page2-window-os.txt`. Open `D07-labelled-map.png` for the larger sheet view.

This checkpoint rebuilt the macOS bundle and verified the private document. It changed no application code and did not rerun the workspace test suite. Manufacturing-boundary approval, real-job bleed and physical shop proof are still pending.

## Artboard 1 map · 30 November 2026

The operator selected artboard 1 as the source for a fresh piece map. The private review drawing starts from the original two-artboard native import. It removes artboard 2 and its 36 wholly contained top-level artwork groups. It retains the complete artwork touching artboard 1, including the detail extending below the bottom edge. All 8,364 remaining native source nodes match the original hierarchy and geometry, allowing for the map names. The original Illustrator document and the earlier page-2 evidence are preserved.

The locked, nonprinting overlay labels 29 existing CutContour objects A01–A29 in assembly position. A20 is a standalone cut path. The lower oval A29 retains its open slot. R1 and R2 identify two lower artwork details with pink process-colour outlines. Their manufacturing role awaits review. Amber inner traces mark A14, A26 and A27. Small rings locate 18 crossings detected between nine pairs of cut paths by sampling their Bézier curves. These locations are review aids for the assembly layout. No new cut, clearance, production placement or bleed has been approved.

The packaged macOS application reopened the new drawing in Output with one artboard. Page-1 exports from the original native import and the reopened map had identical decoded cyan, magenta, yellow, black and CutContour plates at 72 dpi. The source tree, artboard identity, labels and nonprinting layer were checked separately. This document-only checkpoint reused the packaged M8 build. Private files under `local-evidence/m8/artboard1/` include `D07-artboard-1-map.vivid`, the Output screenshot and accessibility tree, a labelled review rendering, the scripts and plate hashes. Bleed remains on hold.

## One-piece pilot on D01 artboard 1

The operator selected D01 artboard 1 for the pilot. The current Illustrator file has a different digest from the M0.1 fixture. This run imported a byte-verified copy of the current file. The selected lower-left panel is a vector clipping group with no image dependency. The complete import still reports a missing external image elsewhere in the drawing.

An isolated review document retains group 3590 and its children in the source coordinate system, with a cropped review artboard. Output links the group's existing mask (path 3589) as the proposed cut. After native save and reopen, the group's inspected contents and linked contour matched the pre-save values. The panel measures 333.72 × 271.78 mm. An independent parse of the exported cut-only PDF found one closed stroke on the named CutContour separation. Its line and cubic coordinates matched the native mask within 0.00021 pt. The macOS Output screenshot and accessibility tree show the linked contour and zero bleed.

Private evidence is in `local-evidence/m8/d01-artboard1/`. The document, cut PDF, and verification scripts are excluded from Git. Boundary acceptance and bleed qualification remain pending. This document-only trial used the packaged M8 build.

### Approved perimeter and 3 mm bleed trial

The operator approved the D01 pilot mask as trim and authorised the bleed test. The test distance was 3 mm. The original imported group contains nested vector lettering, which the current bleed checker refuses. A separate measurement copy expressed the unpainted lettering group as direct paths and its three compound letters as multi-subpath even-odd fills. The four process plates at trim were pixel-identical before and after that change at 144 dpi. The approved cut plate retained identical PDF drawing operations.

Vivid reported incomplete coverage after native reopen and refused the production bleed PDF. An independent check sampled the native perimeter about every 0.19 mm and tested filled artwork at 0.05 mm outward steps, including white fills. About 424 mm of the 925 mm perimeter fell short somewhere in the requested band. The affected lengths are approximately 296 mm around the striped left edge and long upper-left diagonal, 37 mm at the upper-right end of the black stripe and 91 mm on the lower-left diagonal. These are affected lengths along trim. At some locations the artwork stops at trim. This tests geometric coverage and does not certify colour continuity or physical output.

Private evidence in `local-evidence/m8/d01-artboard1/bleed/` includes the annotated native Output review, its screenshot and accessibility tree, and `Panel-3mm-coverage-review.pdf`. The diagnostic PDF displays the native round-offset clipping geometry, original trim and sampled shortfall traces, with its review-only status printed on the page. Production delivery remains blocked pending exterior artwork correction. This document-only trial used the packaged M8 build.

### 3 mm bleed method and simulated registration shift

The private D01 panel was tested with two full-size bleed variants. Its black field has exactly the source mask geometry. The test extended that field behind the artwork; the original green stripe vectors already continue past trim. For the edge-colour variant, the stripe intersections with the original cubic perimeter determine the colour intervals projected outward along the local boundary normals. The vector-continuation variant exposes the existing straight stripes over the extended field. Both passed native 3 mm coverage inspection. The original native panel was retained as the face artwork above the exterior treatment in the final PDF/X-4 print proofs. The cut plate is supplied separately.

The native Output and PDF comparison windows show the same 21.2 × 14.5 mm detail with the physical contour at its approved position and translated 0.6 mm left and 0.8 mm up. This illustrative 1 mm shift is independent of machine specifications. The black/green transition develops a visible step with the projected edge colour. The existing stripe vectors stay straight with continuation. The simulation uses a disposable clipping mask and leaves the actual cut path at its approved position.

The original native panel subtree and its final PDF face drawing operations match the baseline exactly. With the same approved trim clip applied to the exported print proofs and the reference, the four decoded CMYK plates match at 144 dpi. At 300 dpi both methods differ from the reference at the same two pixels straddling trim; all fully interior pixels match. The separately exported CutContour page boxes, spot name and drawing operations match the approved plate for both variants, and the decoded spot plates match at 300 dpi.

Private evidence under `local-evidence/m8/d01-artboard1/bleed/compare/` includes the native review drawing, Output screenshot with accessibility tree, comparison PDF and both full-size print proofs. This is a document-level M8 experiment using the packaged application. Physical cutter tolerance and shop output are unverified.

### Native vector continuation on the D01 pilot

The operator selected vector continuation for the striped edge. In Output, open the linked panel in **Preflight**, select **Vector continuation** and set **Bleed distance** to **3 mm**. Save the native drawing. Use **Export bleed PDF…** for print and **Export cut plate…** for the cutter. The teal trim overlay belongs to Output. The print PDF carries the artwork and the cut PDF carries the named separation.

The option extends the solid path at the back of the clipping group when its geometry matches the linked mask. The existing stripe vectors determine the direction and length of the green bands. A stripe that ends at trim ends there in the output. The original panel face is painted through its original mask. Unsupported backgrounds, painted strokes, transparent objects and raster artwork require another treatment. Coverage here means the entire band has printable backing. It does not establish the artistic intent of every foreground edge.

The production regression exercises explicit selection of the method, a native save/load round trip, a distance change, an edit that breaks the matching backing, Undo and return to ordinary reveal mode. All 12 engine production tests passed. Formatting, crate layering, asset attribution, the brand check and the UI command catalogue passed. All-target Clippy for the engine and desktop UI reported 42 distinct warning and file pairs, all present in the M7 baseline. This targeted run did not repeat the full workspace suite.

The release macOS app saved a new native copy with method `vectorContinuation`, distance 3 mm, group 3590 and mask 3589. The entire saved artwork tree matched the input. The Output accessibility tree exposed both export buttons and reported “Artwork covers the bleed”. Both PDFs came from their respective desktop Save dialogs.

| Desktop export | Independent comparison with the approved proof |
| --- | --- |
| Print artwork | The PDF/X-4 declaration, embedded CMYK profile, page boxes and both vector clipping paths match. The rounded outer boundary extends 2.9995–3.0004 mm past the trim bounds at the four extrema. At 300 dpi, all 17,163,325 pixels on each of the four full-page process separations matched, including the striped edge. |
| Cut plate | The 383.10658 × 321.17275 mm page, drawing commands and named `CutContour` separation match the approved cut plate. There is one closed stroke. Its 25,557 inked pixels at 300 dpi match the reference exactly. All four process plates are blank. |

Private evidence lives in `local-evidence/m8/native-continuation/`. Open `Kawasaki-native-3mm.vivid` in Output to review the saved setting. The `desktop-exports` folder holds both PDFs. Run the private `verify.py` script with pypdf, NumPy, Pillow and Ghostscript available to repeat the comparison to the earlier full-size proofs. The Output screenshot, accessibility tree, Save dialog captures and machine-readable measurements are alongside the script. Physical print and cutter registration remain open for shop qualification.

### Four-copy A1 shop proof

The packaged macOS build from the native vector continuation checkpoint was used for this document-only run. The proof uses A1 landscape (841 × 594 mm), four upright copies, 5 mm bleed-envelope spacing and a minimum 10 mm stock margin. These are provisional shop-proof settings. The saved sheet retains the single approved group and mask, the 3 mm continuation method and the original artwork tree. Reopening the native sheet resolved all four placements. The desktop Output accessibility tree identified each linked copy individually. **Export sheet PDF…** produced the combined sheet through the native Save dialog.

| Measured on the exported PDF | Result |
| --- | --- |
| Origins of the bleed envelopes, from stock top left | X = 10.000 and 354.718 mm, Y = 10.000 and 292.783 mm |
| Bleed-envelope clearance | 5.000 mm between columns and between rows. Left and top margins are 10.000 mm, right 146.564 mm and bottom 23.433 mm. |
| Clearance between the actual curved outlines | Approximately 45.14 mm between the nearest bleed edges and 51.14 mm between the nearest cut paths. Measured on the transformed PDF curves, subdivided to 0.005 pt. |
| Artwork | Both clipping paths and all 39 vector fills per copy match the single-panel proof under translation within 0.002 pt. Process paint values and fill rules match. The extremal bleed measures 2.9995–3.0004 mm. |
| Cut and overprint | Four closed, 0.25 pt, 100% overprinting strokes on the named CutContour separation. Their coordinates match the approved single plate at all four placements. At 180 dpi the separated spot contains four connected outlines. Omitting the cut strokes changes zero pixels on all four process plates. |
| Delivery | One full-size PDF/X-4 page with the approved panel's embedded generic CMYK output intent. Stock, trim and bleed boxes match A1. Cutter-specific registration marks and physical press settings remain with the shop. |

The private sheet, actual Output capture and accessibility tree, desktop Save dialog evidence, combined PDF, plate thumbnail and independent verifier are under `local-evidence/m8/kawasaki-a1/`. Run the private `verify.py` with the same dependencies as the single-panel audit. The trial reused the existing release. The verification covered this document and its exports. Physical registration and colour on the chosen stock await the shop proof.

### A1 source edit, refusal and recovery

The packaged M8 desktop opened a private copy of the approved four-copy A1 drawing. Two native actions in an isolated review profile exercised ordinary anchor edits in Design. Each edit formed one Undo step. All successful sheet exports used **Export sheet PDF…** and the macOS Save dialog.

| Check | Result |
| --- | --- |
| Edit one stripe | Moving two anchors of green path 3565 by −8 pt on each axis widened the stripe. All four Output previews gained green pixels. The artwork tree comparison found only that stripe changed. |
| Verify the edit in print | The A1 page, four placements, rounded bleed clips, CMYK profile and all four cut curves matched the approved sheet. Each copy had exactly two changed fill paths, the stripe in its face and in its bleed treatment. At 180 dpi each copy had 40,918–40,922 changed process pixels inside trim and 2,836–2,847 in the exterior band. The counts exclude the two-pixel boundary zone. The separated CutContour was pixel-identical. |
| Break the backing match | Moving one anchor of mask 3589 by 4 pt broke the match to its solid background. Output identified the required matching backmost path and cleared the four-copy preview. Selecting a new PDF destination produced the same error and left that destination empty. |
| Undo and reopen | Undoing the mask edit restored the valid widened-stripe layout. Undoing the stripe edit restored the original artwork tree, cut link and nest settings. The saved native copy reopened in a fresh Vivid process with four linked copies. A new desktop export matched the approved PDF in page drawing operations. Full-sheet comparisons at 180 dpi found zero differing pixels on cyan, magenta, yellow, black or CutContour. |

Private evidence under `local-evidence/m8/kawasaki-linked-edit/` includes the native edit states, Output screenshots and accessibility trees, the edited and restored PDFs, and independent `audit.py` and `check_screen.py` checks. The original approved shop proof remains available. This document-only checkpoint exercised the existing release. Physical colour and registration are deferred to the shop.

### Two-panel A1 trial

The operator deferred physical verification and approved a second source on the same sheet. The trial uses two upright copies of the approved Kawasaki clipping group with 3 mm vector continuation and one original test panel with a slotted top edge, diagonal stripe and 2 mm of available exterior artwork. The second panel is synthetic. Both groups use their own native masks, and both share the A1 landscape stock, 5 mm spacing and 10 mm margin. The four-copy Kawasaki shop proof remains available separately.

To make a mixed sheet, open a nested drawing, select a different clipping group in Design, switch to Output and choose **Add selected clipping group**. Set **Second panel copies** and **Second panel bleed** in Output. The second panel uses existing exterior artwork by default. Its vector continuation checkbox selects the alternate method. **Remove second panel** returns the drawing to the original single-panel sheet format. **Export sheet PDF…** writes the combined process artwork and named CutContour plate.

The acceptance checks cover each source independently, Undo, native reopen, legacy four-copy output, refused exports and desktop versus automation PDF geometry and separations. Physical cut registration and ink on stock remain for shop review.

| Digital check | Measured result |
| --- | --- |
| Placement from the top-left stock corner | Kawasaki bleed-envelope origins are (10.000, 10.000) and (354.718, 10.000) mm. The slotted panel starts at (10.000, 292.783) mm. The smallest envelope gap is 5.000 mm and the minimum stock margin is 10.000 mm. |
| Shape and colour | All three closed cut strokes and each copy's vector fills, paint operations and bleed clips match their own single-panel reference under translation. Kawasaki bleed measures 2.9995–3.0004 mm at the extrema. The second panel measures 2.0000 mm to four decimal places. |
| Print and cut separation | One A1 PDF/X-4 page with the reference CMYK output intent and three full-strength 0.25 pt overprinting CutContour strokes. Removing the three spot strokes produced identical cyan, magenta, yellow and black separations at 144 dpi. |
| Independent edits | Widening the green stripe changed 28,938 and 28,933 process pixels in the two Kawasaki copies and zero in the third. Moving the orange stripe changed 88,873 pixels in the third and zero in the other two. Both edits left the separated cut plate pixel-identical. |
| Export refusal | Moving the second panel's backing out of coverage identified its clipping group. Requesting ten of that panel reported four missing copies for the same group. Both failed exports preserved the existing PDF byte for byte. Undo restored the placements. |
| Existing four-copy sheet | The original single-panel file reopened with four placements. Its fresh export matched the earlier shop proof in vector paths, paint operations, page boxes and colour profile. |

The packaged macOS app added the selected clipping group through Output and saved the 2 mm setting in the native document. Three desktop exports captured the starting layout and each independent edit. After Undo and native save, a fresh app process reopened the drawing and exported the restored sheet. The restored desktop and headless MCP exports had zero differing pixels on all five separations. The Output screenshots and accessibility trees recorded three linked copies. Within the three preview regions, the Kawasaki edit changed 7,821 and 7,823 screen pixels in the first two and zero in the third. The orange edit changed 20,628 pixels in the third alone. The reopened previews matched the originals.

Private evidence is in `local-evidence/m8/mixed-sheet/`. Open `Mixed-panels.vivid` in Output. The initial desktop PDF is `desktop-proof/Nested sheet.pdf`. The two edit folders hold matching desktop exports for comparison. `audit.py` uses the two independent single-panel proofs, the saved engine placements, pypdf, Pillow, NumPy and Ghostscript. `check_screen.py` compares the three artwork regions in the macOS captures. The source files, native drawings, images, PDFs and separation rasters are excluded from Git.

All 13 engine production regressions passed, including editing the second mask, keeping the first two copy bounds and restoring the single-panel schema. The desktop stale-preview cancellation test passed. Formatting, dependency layers, the UI command catalogue, brands and assets passed. All-target Clippy for the engine and egui reported 42 distinct warning and file pairs, all recorded in the M7 baseline. The full workspace suite was outside this targeted run. Physical registration, substrate colour and device-specific finishing still require shop review.

### D01 whole-artboard qualification

At the operator's request the next trial covers every artwork object on Artboard 1. The current packaged M8 app imported a byte-identical private copy of the Illustrator source. Of 50 top-level source objects, 29 lie wholly inside the first artboard and 21 lie wholly outside it. The review copy retains the original size (4822.183 × 1806.222 mm), positions and native hierarchy of the 29. The missing linked raster is outside this artboard. The artwork-only copy reopened with the same inspected object tree. The labelled copy adds one locked nonprinting review layer. Its original artwork layer equals the artwork-only layer in the native serialization.

| Test on the whole artwork | Result |
| --- | --- |
| Visual and print reference | The embedded Illustrator page and Vivid artwork PDF rendered at 3000 px wide differ by more than 20 levels in at least one RGB channel at 360 of 3,372,000 pixels. This overview measures appearance at one resolution. The imported page-1 export, isolated native export and reopened labelled drawing's print export have identical four CMYK separations at 18 dpi. The artwork-only PDF uses the original page dimensions. |
| Cut inventory | 24 clipping groups, four ordinary groups and one standalone green path. The engine exported 21 single-mask cut candidates and the standalone path as individual trials. Each yielded one closed stroke on the named CutContour separation. The PDF coordinates matched the source anchors and handles within 0.00089 pt, with the physical origin checked independently. K20 matches its previously approved cut geometry. |
| Bleed trials | Ordinary reveal reported insufficient exterior coverage for six masks and unsupported contents for the other 15 simple masks. Vector continuation produced 14 individual 3 mm proofs. Independent measurements of their exported clip extrema range from 2.9992 to 3.0022 mm beyond the source clip. At 72 dpi all four process separations match the isolated face inside each trim, excluding a three-pixel boundary zone. Only K20 carries prior manufacturing approval. |
| Seven blocked single masks | K13 includes an embedded raster that Output preflight measures at 165 ppi against the 300 ppi setting. K15, K16, K18 and K19 contain unsupported nested art. K24 and K26 lack the matching backing path required for continuation. |
| Remaining eight objects | K21, K27 and K29 have compound masks. Each of K27 and K29 has two 20 mm circular interior contours. K01, K02, K03 and K11 have backing artwork and no clipping mask. K23 is a separate green fill. Its role as a physical piece requires confirmation. The booklet traces the native backing paths for the four unmasked groups. |
| Assembly clearances and stock | Thirteen pairs of existing candidate boundaries have sampled Bézier points less than 6 mm apart in assembly position. The four unmasked groups were excluded from this measurement. K21 and K24 would span approximately 927.7 and 845.5 mm with 3 mm bleed, exceeding the prior upright A1 setup's 821 mm usable width. Piece intent, stock choice and supported bleed remain open before full-kit shop export. |

The private folder `local-evidence/m8/whole-artboard/` contains the editable `Kawasaki-pieces.vivid`, the clean original-scale `Artboard-1-artwork.pdf`, the seven-page `Kawasaki-piece-review.pdf`, and the native Output window capture with its accessibility tree. The `pieces/` directory has all 29 isolated faces, 22 cut trials and 14 continuation exports. To audit the local results, run the private `verify.py` then `geometry.py` with pypdf, NumPy, Pillow, Ghostscript and Poppler. This document-only qualification used the M8 release at `52ca39a9ac`. The application and workspace test suite were unchanged. The complete kit remains at manufacturing review.

### Boundary decisions in Output

The private review under `local-evidence/m8/whole-artboard/boundary-review/` opens with K06. Its solid line follows the imported panel mask and its dashed alternatives follow the separate native 7 and 3. The K27/K29 view places both tabs side by side at their original coordinates and distinguishes the two outer edges from the four 20 mm circles. Two K23 views show the loose green path in isolation and beside K16, K25 and K24. Additional close-ups cover K01, K02, K03, K04, K07, K11 and K21. The private `Boundary-review.md` links the native drawings and desktop captures in review order.

Each review drawing reopened with the retained native artwork trees equal to the corresponding trees in the whole-artboard copy. Each overlay follows the source anchors and Bézier handles and is on a locked nonprinting layer. The packaged macOS app displayed all eleven views in Output with a screenshot and accessibility tree for each. This document review added no production links or placements. Manufacturing decisions await the operator.

### Kawasaki boundary approvals and remaining review

The operator selected K06 option A. Cut the outer mask 2532 once and keep the 7 and 3 as printed artwork. K27 and K29 are tabs with two 20 mm through-holes apiece. K27 uses perimeter 3036 and hole paths 3037 and 3038. K29 uses perimeter 3059 and hole paths 3060 and 3061. K23 is its own decal, cut around closed path 2537. Together with the earlier K20 approval, five of the 29 piece boundaries have operator decisions. The private decision record associates these choices with native source IDs and the source file digest. Compound-mask cut export and bleed qualification remain separate technical work.

Two private macOS Output views under `local-evidence/m8/whole-artboard/remaining/` show all 24 pending pieces. `Remaining boundaries.vivid` shows the four backing-path decisions (K01, K02, K03 and K11), both wing tips (K04 and K07) and the compound K21 fairing. K03 has enlarged upper and lower interior details. K21 shows its oblong enclosed contour and a separate narrow notch in the upper perimeter above the 7. `Other 17 perimeters.vivid` shows the remaining single-mask candidates for joint or individual review. Pink traces the outer path and amber traces enclosed details. Each illustration uses its own review scale. All overlay anchors and Bézier handles were compared with the transformed native source coordinates after saving and reopening. Screenshots and accessibility trees accompany both views. No stock layout was generated. Whole-kit nesting awaits the remaining cut decisions.

### Kawasaki approved cuts, bleed and stock preflight

The operator approved all 29 pieces on Artboard 1. K01, K02, K03 and K11 use only their outer backing paths. K04 and K07 retain their white tips. K21 keeps its native perimeter notch and gains one enclosed oblong cut. The 17 single perimeters in the second review are approved as shown. These decisions complete the earlier K06, K20, K23, K27 and K29 approvals.

The packaged Vivid CLI wrote a private native review copy in assembly position with each approved contour on a separate cut layer. After reopening, the source artwork layer compared equal to the original native artwork layer. Exporting the cut layer alone through the document PDF exporter produced 29 closed perimeters and five closed interior strokes. All anchors and Bézier handles matched the approved source paths within 0.00089 pt at the original artboard coordinates. Each stroke used 100% CutContour, 0.25 pt and overprint. The four tab holes measured 20.000 mm to three decimals in both axes. Ghostscript separated the exported page at 24 dpi and found marks only on CutContour. The review layer contains static traces. The PDF is an assembly-position cut proof.

| 3 mm bleed preflight | Pieces | Digital result |
| --- | --- | --- |
| Vector continuation | K04–K10, K12, K14, K17, K20, K22, K23, K25, K28 | Fifteen actual PDFs passed. The four bleed extrema per piece measured 2.9992–3.0022 mm relative to the approved source curves (bounds rounded outwards). At 72 dpi each original face and bleed export matched on all four CMYK plates inside trim, excluding a three-pixel boundary zone. K23 uses a duplicate of its green path as a clipping mask in a private working copy. |
| Outer-only backing | K01, K02, K03, K11 | Trials with an exact outer mask around the original group were refused by both bleed methods. Continuation requires a matching solid backing and reveal rejects this group structure. |
| Compound masks | K21, K27, K29 | The normal linked cut command rejects a compound mask. A separate cut proof verifies the holes. These three still need bleed qualification at their inner and outer edges. |
| Unsupported contents | K13, K15, K16, K18, K19 | K13 contains a raster measured at 165 ppi against the 300 ppi setting. The other four have nested artwork unsupported by continuation. |
| Missing matching backing | K24, K26 | Native continuation requires a solid backmost path matching the mask. Both pieces remain pending. |

Stock was checked upright at original scale using the exact cubic extrema of each approved outer path, 3 mm bleed on each side and 10 mm stock margins. The earlier A1 landscape setting gives 821 × 574 mm of usable area. Twenty-seven pieces fit individually. K21 requires a 927.68 × 422.15 mm bleed envelope and K24 requires 845.53 × 417.08 mm. Their minimum stock widths, including margins, are 947.68 and 865.53 mm respectively. These are per-piece planning envelopes. The earlier 5 mm inter-piece spacing still applies when a layout is made.

Whole-kit nesting is on hold for stock selection, the 14 outstanding bleed treatments and native layout support for more than two distinct sources. The private folder `local-evidence/m8/whole-artboard/approved-preflight/` contains the approved source-ID manifest, editable assembly proof, cut-only PDF, piece-by-piece CSV, measured checks and K23 proof. Run `build.py` followed by `python3 -B audit.py` in the verification environment to reproduce the geometry, stock and bleed checks. A separate Ghostscript `tiffsep` pass verified the cut-only separation. This checkpoint used the packaged engine and changed milestone documentation only. Physical output remains deferred.

### Remaining fourteen Kawasaki bleed proofs

Each pending piece now has an original-scale native working copy, a process-print PDF with a 3 mm bleed and a cut-only PDF. The supplied artwork and approved assembly cut master retained their original digests. The packaged Vivid CLI created editable, static bleed groups using native rounded path offsets, original vector and raster contents, and even-odd clips. The new group sits behind the original face and is restricted to the band on the waste side of each approved cut. A duplicate of the source contents supplies available exterior artwork over the piece's backing colour. K01 and K02 use the visible black outline ink as the backing for the band. The original face and its objects remain intact. Edits to these static proof groups would require requalification before nesting.

After a native save and reopen, all 14 source face trees and approved cut traces compared equal to their respective master objects. Each process PDF and each cut-only PDF was exported separately. The 19 cut strokes in these proofs (14 perimeters and five inner cuts) match the approved assembly plate after the per-piece page translation to within 0.00089 pt, including handles, closure, named spot, tint, stroke weight and overprint. Native offsets were also compared to the actual PDF bleed clips. Samples along the offset edges lay 2.9969–3.0038 mm from their respective original curves. At 144 dpi each process PDF matched the original isolated face on all four process separations both inside trim and beyond the bleed, excluding four raster pixels around the tested boundaries.

| Pieces | Edge review |
| --- | --- |
| K21 | The 3 mm inward bands meet at the tapered end of the oblong. The unprinted opening's left extremity retreats 26.04 mm along the taper. The full original cut follows the taper. Confirm the print at the tip and the black-to-white transition at the left end of the panel. |
| K13 | Review the 165 ppi taillight image at final size, particularly the lighter lower transition and dark upper edge. The proof reuses the embedded raster at source scale. |
| K01, K02, K11 | K01/K02 continue the black outline around the number decals. The longest detected near-trim colour changes after this treatment were 2.0 and 1.6 mm of perimeter respectively. K11 retains a white edge with existing black artwork in the outer band. |
| K15, K16, K18, K19, K24, K26 | Marked stripe crossings show changes in colour across the band. The close-ups retain the original direction of the available exterior vectors. Check stripe widths and the dark/light transitions under registration shift. |
| K27, K29 | All four 20 mm cuts retain their geometry. Their 3 mm inward bands leave 14 mm print openings. All four process plates were blank in the central 13.4 mm diameter of each opening at 144 dpi. The short outer-edge changes are included in the edge index. |
| K03 | The scan found no sustained colour transition meeting the screening threshold. Green extends around the perimeter, and the original interior details are retained. |

The private folder `local-evidence/m8/whole-artboard/remaining-bleed/` contains the 14 native proofs, 28 full-scale PDFs, the 14-page `Bleed edge review.pdf`, and `Edge index.csv`. Each review page shows the location of its enlarged details and an overlay of the approved cut. The index gives coordinates from the upper-left corner of the individual piece PDF. It records sampled colour changes over at least 0.8 mm of perimeter, using a 0.4 mm sampling interval and a difference greater than 55/255 on a process plate. It compares colour 0.45 mm inside trim to 0.45 and 2.55 mm outside. An angled stripe can legitimately cross those samples. This screen prioritises visual review and does not predict press registration.

Use the private scripts `make.py`, `check.py`, then `review.py` with the bundled verification Python, Ghostscript and Poppler. This is a document-qualification pass using the packaged engine. No application changes or workspace test run were needed. All 29 pieces now have individual digital bleed proofs across the two passes. Stock selection, visual review, full-kit linked layout support and physical verification remain outstanding.

### Number decal bleed correction and visual acceptance

The operator passed the other 27 individual proofs and requested K11's white edge treatment for K01 and K02. The revised native proofs use the original paper-white CMYK backing in the 3 mm band. The black and blue print detail in each source decal is preserved. This supersedes the black bleed treatment in the preceding review.

The packaged Vivid CLI reopened both revised native files and exported separate print and cut PDFs. Comparing the native layers against the preceding proofs isolated the edit to the bleed backing colour. At 144 dpi, none of the four process plates gained ink anywhere relative to the isolated original face. The exported CutContour paths match the previous individual cut proofs exactly. The sampled offsets are 2.997–3.003 mm. The other 27 proofs have operator visual acceptance. Whole-kit nesting awaits stock width confirmation and native layout support for the required number of distinct sources.

The private `remaining-bleed/` folder contains the current per-piece proofs, the revised review booklet (pages 3 and 4), `White edge comparison.png` showing K01, K02 and K11, and `Bleed review decisions.json`. The former black bleed proofs are archived separately.

On 1 December 2026 the operator passed the revised K01 and K02 proofs with the K11-style white bleed. All 29 individual Kawasaki bleed proofs now have visual approval. Stock width is pending and whole-kit nesting remains on hold.

### Whole kit on 1230 mm stock

The operator selected 1230 mm stock width. The qualification assumed continuous stock length, one upright copy of each of the 29 approved pieces, 3 mm bleed, 5 mm between bleed envelopes and 10 mm stock margins. A deterministic rectangle packing pass tried 390 orderings and yielded a 2224 mm cut length, rounded up to the next millimetre. Its rectangles enclose the actual PDF bleed clip and original face bounds. This is a feasible layout at original scale. Global packing optimality was not evaluated.

The sheet uses Vivid's existing linked native document placement. Each of its 29 individual panel files contains the approved print artwork, bleed treatment and cut geometry. The sheet holds one translation-only placement per panel and relative paths to its sibling panel directory. A native save and reopen preceded the ordinary document PDF export, which reported zero warnings. This workflow supports editing the local panel documents and refreshing their links. The dedicated Nest control still supports two distinct source groups. The package uses prepared panel sources, including the individually qualified static bleed geometry.

| Export check | Result |
| --- | --- |
| Stock and clearances | One 1230 × 2224 mm page. Across 406 distinct piece pairs the smallest distance between protected rectangles was 5.008 mm. The smallest edge margin was 10.000 mm to three decimals. |
| Cut geometry | All 29 perimeters and five inner cuts matched the approved assembly paths after translation within 0.00090 pt. Each used 100% CutContour at 0.25 pt with stroke overprint. |
| Print appearance | The CMYK output profile matched the approved single-piece print PDFs. Independent imposition of those proofs and of the approved cut forms used the saved placements. At 72 dpi the native export differed by more than 8/255 at 101 cyan, 93 magenta, 57 yellow, 93 black and 28 spot pixels. Every such sample was within the local value range of the reference's one-pixel neighbourhood to the same tolerance. |
| Desktop | The packaged macOS app opened the linked sheet in Output. Its artboard inspector showed 1230 × 2224 mm, and its linked-files preflight passed. The individual source raster resolution finding for K13 remains recorded. |

Private evidence under `local-evidence/m8/whole-artboard/roll-1230/` includes the editable sheet with its `panels/` directory, native PDF export, Output capture and accessibility tree. The private scripts `layout.py`, `native.py`, `verify.py` and `separations.py` reproduce placement, native export, curve checks and separation comparisons. No shop registration or physical cut was tested.

### Whole-kit correction to shape-based nesting

The operator specified nesting by piece shape. The current shop proof supersedes the 2224 mm rectangular layout. One upright, full-scale copy of each of the 29 approved pieces fits on **1230 × 1742 mm** stock with its approved 3 mm bleed. This saves **482 mm (21.7%)** of roll. The closest pair is K09 and K26.

| Check | Result |
| --- | --- |
| Packing | The packer uses the outer printable contours, with horizontal and vertical clearance padding. The kit trial evaluated 600 deterministic piece orders. At 45 pairs of placements the bounding rectangles overlap. All holes remain reserved. |
| Clearance | An independent pass tested all 406 pairs using bounding-distance rejection, containment, segment crossings and nearest-segment distances. The minimum gap is at least 5.153 mm and the minimum stock margin is at least 10.003 mm, including flattening tolerance. |
| Cut plate | All 29 outer cuts and five inner cuts retain the approved curves after translation, with maximum coordinate error below 0.001 pt in the native PDF. The strokes use 100% named CutContour at 0.25 pt with overprint. |
| Shop proof | The proof places the approved print and cut PDF forms at the native sheet coordinates. Its C, M, Y, K and CutContour separations each matched the independently imposed reference pixel for pixel in a full-page Ghostscript render at 72 dpi. The native PDF re-export used the same CMYK output profile. Its samples differing by more than 8/255 numbered 67, 66, 29, 66 and 42 respectively, all within the reference's one-pixel neighbourhood range to the same tolerance. Physical printer and cutter registration is pending. |

New native Nest settings use version 3. Output, the command interface and nested PDF export share the contour packer. Previously saved version 1 and 2 sheets retain their approved placements until the operator chooses **Nest by shape**. The algorithm keeps pieces upright and uses a conservative column profile. It can place complementary slopes together and does not promise the shortest possible roll. The interactive Nest control accepts up to two distinct linked clipping groups. The 29-piece qualification runs the same Rust placement code across the approved outlines and saves the translations as ordinary linked document placements.

The private evidence is in `local-evidence/m8/whole-artboard/contour-1230/`. To reproduce the kit, extract the printable contours with `profiles.py`, compile `trial.rs` with Rust edition 2024 and feed it `profiles.txt`. Save its stdout to `result.txt`, then run `finish_layout.py`, `clearances.py` and `native.py`. Run `verify.py`, `separations.py` and `shop.py` in that order to check the exported sheet and compose the shop proof. Keep the existing sibling `roll-1230/panels/` directory with the editable sheet.

Verification used the rebuilt release CLI to save, close, reopen and export the 29 linked documents with zero export warnings. A separate version 1 sample reopened, migrated to version 3 and returned to identical settings and placements through Undo. All 15 targeted production tests passed, including the complementary triangle regression and the existing source edit, cancellation, PDF export and reopen tests. Formatting, layer boundaries and the UI command catalogue passed. All-target Clippy for the engine and egui frontend completed with warnings on 40 file paths previously reported by the M7 run. No diagnostic pointed to this change. The full workspace suite was not rerun.

The desktop Output capture and accessibility tree show the linked sheet at 1230 × 1742 mm, with linked-file preflight passed. This capture used the preceding desktop build to display the new document. The rebuilt Vivid.app subsequently launched and macOS reported its window. The login session had locked by then, so a second interactive Output capture from that binary was unavailable. The rebuilt release CLI also placed two complementary synthetic panels, reopened their version 3 native sheet, and exported both through `nest.export` with 0.5 mm bleed.

### Direct editing of the nested kit in Design

The operator requires path and colour editing for each piece inside Design. The linked sheet selected a placed document for each piece. A separate native Design file now holds the 29 named piece groups at the saved nested positions. The bundled CLI embedded the placements with the registered `links.embed` command, saved the result, reopened it and exported the sheet. Across the groups the saved document contains 955 path nodes, 142 compound paths and two original image objects. The external panel links have been replaced with local artwork. Bleed and cut geometry are editable paths on this sheet. Reflow and bleed regeneration after a perimeter edit remain separate work.

On a disposable copy, a K26 green path accepted a new fill and a moved anchor. Both edits survived save and reopen. Undoing the two commands restored the original path and appearance. All perimeter nodes remained identical during the test. Before edits, the complete exported PDF matched the previous verified native export byte for byte after normalising creation timestamps. Vivid.app opened the new document in a separate Design window. The private document, scripts, screenshot and accessibility tree are in `local-evidence/m8/whole-artboard/design-1230/`. The conversion starts from the saved qualified sheet on disk.

### Keep the source in Design and the stock sheet in Output

The previous editable copy put stock positions on the Design artboard. The corrected document restores all 29 editable groups to their Artboard 1 positions and saves the qualified stock placements by source ID. Design holds the paths, colours, masks and images. The Output workspace has separate **Cut**, **Bleed** and **Nest** tabs. For this kit, Cut isolates 34 named spot paths, Bleed displays the prepared print artwork at source positions, and Nest displays the complete 1230 × 1742 mm sheet. The projections are read-only. When preparing new artwork through the interactive boundary workflow, the same tabs expose the existing linking, bleed and nesting controls.

The private conversion in `local-evidence/m8/whole-artboard/output-tabs/` starts from the saved editable kit. `design.py` restores each group to its individual proof's original artboard origin. `qualify.py` records the saved frame, cut IDs and stock position through the engine, then reopens the new native file and exports each tab. `plates.py` measures the three exports. The revised nesting arrangement lives solely in the Output recipe. Design edits update the rendered instances. The kit's prepared bleed paths and fixed stock positions still require production review after a change to a perimeter.

- The Cut PDF retained all 29 approved outer paths and five inner paths with 100% CutContour, overprint and the 0.25 pt production stroke. The fitted screen view thickens these hairlines for visibility. The Cut separation check at 24 dpi found no process ink; the Bleed PDF carried artwork on all four process plates with no spot ink.
- Cut and Bleed exported at the original Artboard 1 size. Nest exported at stock size with the original CMYK output intent. Each of the five full-page Ghostscript separations at 72 dpi matched the previously verified native sheet pixel for pixel.
- A disposable K26 fill edit changed 6964 pixels on each of C, M and Y in the nested print. The black and cut plates did not change. Undo restored all five plates exactly.

The release CLI exercised the registered commands on the private kit. All 16 targeted production tests passed, including a new regression proving that a source anchor edit reaches Nest, Cut and Bleed isolate their intended paths, native reopen reproduces the sheet and Undo preserves Design geometry. Formatting, crate layering and the UI command catalogue passed. All-target Clippy for the engine and egui frontend completed with diagnostics on the same 40 file paths as the preceding M8 run. The full workspace suite was not rerun.

The macOS release bundle built and launched with the corrected document in a separate instance. The login session was locked, and the accessibility client could not reach the document window to press the three tabs or capture it. Interactive desktop verification is pending. The three verified PDFs are exports from the release CLI.

### Native piece tools in Output

Acceptance requires selecting individual pieces or the entire kit in the desktop, configuring the three tools, re-nesting on 1230 mm stock, and reopening the native file with the Design artwork still at its source positions. This work continues M8.

1. Open the private native kit. In Output, click a piece or select its checkbox. Shift-click adds or removes a piece. **Select all** targets the entire kit. A new kit of clipped groups with existing named cut paths can be registered using **Prepare selected pieces**.
2. In **Cut**, set the perimeter, approved hole inclusion, spot ink and signed offset. A positive offset grows the outside and shrinks holes. **Apply cut** affects the selected pieces.
3. In **Bleed**, set the millimetres and method, then choose **Apply bleed**. Auto uses prepared artwork within its verified backing. Solid colour, mirror and vector continuation derive exterior artwork. Review narrow tips and mirror joins at print scale. A source without the required coverage or suitable vector backing reports a piece-specific error.
4. In **Nest**, set the stock width, edge margin, gap, copies per selected piece and optional 90° increments. **Re-nest selected pieces** searches by outline and derives the roll length. An invalid request leaves the prior saved settings in place. **Export sheet PDF** writes the print and spot geometry together. Design always displays the editable source arrangement.

The private review directory is `local-evidence/m8/whole-artboard/native-tools/`. The source is the restored Artboard 1 kit from the preceding M8 assessment. No confidential artwork is included in Git.

The 29-piece trial uses one copy of each approved group, 10 mm margins, a 5 mm gap and permitted quarter turns. The resulting sheet measures 1230 × 1726 mm. The independent polygon check examined all 406 pairs and found a minimum gap of 5.278 mm after subtracting the curve approximation allowance. The minimum measured stock margin was 10.000 mm. Forty-six pairs have overlapping rectangular bounds. Twenty-three pieces were rotated.

The sheet PDF contains the 29 approved perimeters and five holes on the named, overprinting 0.25 pt CutContour plate. Its transformed Bézier coordinates matched the approved paths within 0.0024 pt. An independent imposition of the qualified individual print PDFs differed from the native export on 12–22 of 2,962,667 sampled pixels per process plate at 30 dpi. The four bleed methods were also applied to K26 at 2 mm on a disposable copy. All four changed the exterior band. No sampled pixel more than four pixels inside the boundary differed by more than three levels per RGB channel at 72 dpi. The review file retains the approved bleed artwork for each piece. Physical shop verification remains with the operator.

The release macOS app opened the native kit in Safe Mode with the agent disconnected. Desktop accessibility actions selected K01 alone and re-nested it, then selected all 29 pieces and reproduced the 1230 × 1726 mm sheet. Using the desktop controls, the reviewer disabled K01’s perimeter and changed K26’s bleed from 3 mm to 2 mm. Re-selecting each piece showed its applied setting, and Undo restored both original values. The private evidence directory contains screenshots and matching accessibility trees for Design, Cut, Bleed and Nest, and the one-piece and whole-kit placement counts. Desktop preflight reported two image-resolution findings at 165 ppi against the 300 ppi setting.

The bundled CLI reopened the file, re-nested with a 10 mm gap, undid that change and reproduced the 5 mm layout. The saved source layers and artboard matched the original native kit. On a disposable copy a fill change and an anchor move on K26 survived save and reopen. All 18 targeted production tests passed. Formatting, crate layering, brand checks and the UI command catalogue passed. All-target Clippy completed for the engine and egui frontend with diagnostics on the same 40 source paths as the preceding M8 run. The full workspace suite was not rerun.

### One Output canvas

This correction to M8 starts at `d88bb13b9f`. Acceptance requires one canvas when expanding any combination of the Cut, Bleed and Nest controls, with the same selected pieces throughout. A prepared kit without a sheet must show its artwork, bleed and cuts at the source positions. Creating or removing a sheet must update that canvas. Separate plate exports remain accessible in the inspector.

The 19 production tests passed, including a regression covering the combined preview before nesting, equivalence with the full-sheet drawing after nesting, source-space hit testing and restoration after removing the sheet. Formatting, crate layering, the UI command catalogue and brand checks passed. All-target Clippy completed for the engine and egui crates with diagnostics on the same 40 source paths as the preceding run. The full workspace suite was not rerun for this correction.

In the rebuilt macOS app, the reviewer selected K01 on the 29-piece sheet and expanded all three tool sections together. The accessibility tree showed one sheet preview and the same selected piece while all three sets of controls were present. Re-nesting K01 placed one piece. Removing that sheet restored the combined preview on the source artboard. Selecting all pieces and re-nesting on 1230 mm stock produced a 1840 mm sheet with rotation off and reproduced the approved 1726 mm sheet with quarter turns enabled. The private screenshots and matching accessibility trees are in `local-evidence/m8/whole-artboard/unified-output/`.

### Output navigation and selection colours

This change starts at `d365621ee8`. Acceptance requires direct piece picking, drag selection, pan and zoom on the unified sheet, plus a sidebar that identifies the selection and its colours. The operator specified that choosing any copy targets its Design source and every linked copy. Independent sources that use the same colour must retain their paint. Undo must restore the colour in one operation.

The left toolbar provides Selection, Hand, Zoom, Fit to view and Artboards. The Output inspector places the selected piece names and colours above Cut, Bleed and Nest. Embedded image colours expand separately so a photograph does not bury the vector swatches. Picking uses the transformed piece outlines. Selecting a replacement hex uses the source paint model where supported. A replacement for a named artwork swatch becomes local process paint on the selected artwork. The knife paths and piece transforms are outside the colour operation.

Linked external resources require their source editor. The image-colour tool supports embedded 8-bit CMYK and unprofiled 8-bit RGB. Profiled RGB, high-depth and multichannel separation images report their editing limits. Embedded CMYK replacements retain the original profile and physical resolution.

On a disposable copy of the 1230 mm Kawasaki sheet, the release CLI replaced K26’s named green, saved the native document and reopened it. The other 28 source groups, all shape transforms in K26, its frame and registered cut paths, the source artboards and the placement recipe matched the original. Undo restored the original source layers. K13’s embedded CMYK image contained 51,560 distinct colour samples. A second trial replaced one of these in 971,033 pixels. A byte comparison of the decoded TIFF channels verified that every other pixel retained its original four ink values.

The egui regression exercised a contour click, a drag across two pieces and a pinch zoom event. The workspace regression verified the inspector switch preserved the document. The 21 production tests covered linked copies, save/reopen, Undo and isolation of shared image data. Formatting, crate layering, the UI command catalogue and brand checks passed. All-target Clippy completed for the document, engine and frontend crates with diagnostics on the same 40 source paths as the preceding M8 check. The full workspace suite was not rerun.

In the release macOS app, the Kawasaki kit opened on a 1230 × 1726 mm sheet with 29 pieces. A contour click selected K26, Shift-click added K13, and a marquee selected seven pieces listed by name. The Zoom tool changed the view from 15.23% to 30.45%. Option-click zoomed back out. Hand dragging moved the view and subsequent picking still identified K26. The inspector changed K26’s green to purple while adjacent pieces stayed green. Switching to Design showed the source edit. Undo restored the original green in Output and Fit to view restored the sheet scale. Pinch was verified with a framework zoom event. Physical trackpad input was not exercised.

The rebuilt toolbar and canvas were checked together after the first launch exposed an oversized toolbar. The private captures and their macOS accessibility trees are under `local-evidence/m8/whole-artboard/output-interaction/`. Use the images named `Verified Output`, `Two selected pieces`, `Marquee selection`, `K26 selection colours`, `K26 colour change`, `Edited Design source` and `K26 restored` for the final build.

### Output toolbar and physical sheet size

This follow-up starts at `1fa0d02c8f`. The acceptance case uses a private copy of the 29-piece Kawasaki kit. Its saved setup includes a height of 1742 mm, while the current roll layout uses 1726 mm. The Sheet inspector, canvas and status bar must agree on the physical output. Opening Sheet or changing the stock width must preserve the Design artboards and the set of placed pieces.

Design and Output use the same dock and tool buttons for navigation. In Output, the Sheet button opens the stock inspector. On roll stock it displays the calculated length and edits the width through the native re-nest command with the current placement settings. Fixed-stock nests expose width and height. Older prepared files with fixed placements show their saved sheet dimensions. An un-nested drawing shows the empty sheet state. The Design artboard navigator remains available in Design.

All 42 focused UI checks passed. They cover shared toolbar button bounds, pointer access to Sheet, the empty state, stock resize and Undo, legacy workspace migration, marquee selection and pinch zoom. The broader frontend library run passed 3795 tests and failed 11. Ten failures matched M0 and reproduced on the starting commit. The remaining canvas worker test also failed on the starting commit on the second isolated run. Formatting, crate layering, the UI command catalogue and brand checks passed. All-target frontend Clippy reported diagnostics only on paths already present in the preceding M8 run.

The release macOS app showed 29 pieces on a 1230 × 1726 mm sheet. Incrementing Stock width to 1231 mm in Sheet kept all 29 pieces and recalculated the length to 1720 mm. Undo restored 1230 × 1726 mm. Screenshots and matching macOS accessibility trees for Design, Output, Sheet, the width edit and Undo are in the private `local-evidence/m8/whole-artboard/output-toolbar/` directory.
