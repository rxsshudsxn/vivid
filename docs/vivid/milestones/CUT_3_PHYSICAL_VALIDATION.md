# CUT-3 · Physical cutter validation

4 December 2026. The first panel test uses the GS-24 on the Apple Silicon Mac with K07 from the native Kawasaki kit. Branch `codex/vivid-cut-3` starts at approved CUT-2 commit `3405081572`.

## Before the cut

The saved desktop export matched the CUT-1 proof (SHA-256 `961a4e9f82078da97016516d99d69e01f6f1259d123625ded3954d87398ded01`). It contains one closed path, 90 vertices and 1,063 bytes. The planned job uses one copy and one pass, at full scale with zero rotation and mirroring off.

| From the set origin | Minimum cut coordinate | Maximum cut coordinate |
| --- | ---: | ---: |
| X, right | 5.00 mm | 306.65 mm |
| Y, feed | 5.00 mm | 291.15 mm |

The initial material review used 450 mm width and a 5 mm margin on all sides. K07 needs at least 296.15 mm of usable feed, measured from the origin. The 500 mm shown in CUT-2 was a preview value.

Native USB discovery found one GS-24. The packaged CLI claimed the printer interface, opened its bulk OUT endpoint and released it with zero bytes written. The operator subsequently confirmed 523 mm usable width, 877 mm feed, a lower-left origin and ROTATE 0°, and authorised exactly one K07. Regeneration on that stock matched all 1,063 approved bytes. The native review showed K07 at 301.65 × 286.15 mm on 523 × 877 mm stock and verified the GS-24 connection. The operator confirmed transmission at the desktop. Vivid reported “Transferred to USB · 1063 bytes. Check completion on the cutter.” The receipt for K07 on 523 × 877 mm stock is in `local-evidence/cutting/cut3/after-click.ax.txt`.

## Physical acceptance

The operator reported **Pass** for the physical K07 panel after receiving the scale, placement, orientation and closure checks. The target spans were 301.65 × 286.15 mm. The operator gave an overall result without individual ruler readings or a final cutter display message.

CUT-3 remains open for observed inner-before-outer order and supervised failure handling, including cancellation, buffered movement and disconnection. Each additional physical job requires its own authorisation.

## K27 through-hole test

The selected native K27 piece has two approved 20 mm through-holes. The CUT-3 proof uses one copy and one pass on the operator-entered 523 × 877 mm sheet, with X at the 5 mm material margin and Y another 300 mm from the margin. This gives 13.85 mm of feed clearance from the K07 cut if the sheet and origin are the same. The output review used these same settings and displayed 3 paths and 1,464 bytes. Independently replaying the command stream reproduced every preview vertex. All three paths close.

| Cutting order | X limits (mm) | Feed limits (mm) |
| --- | ---: | ---: |
| Lower hole | 57.000–77.000 | 325.425–345.425 |
| Upper hole | 28.800–48.800 | 420.350–440.350 |
| Perimeter | 5.000–121.875 | 305.000–477.675 |

The proof digest is `7af6b0444bac52297336539048f997fa845e5eaf99618708ac46721a41a56b1d`. The full-size proof and staged desktop accessibility tree are in `local-evidence/cutting/cut3/k27/`. Physical cutting order, closure and the weeded hole diameters await operator observation.

## Reading the usable area

The GS-24 advertises a bidirectional USB printer-class interface. Its standard printer ID response identified the GS-24 and CAMMGL but supplied no stock dimensions. A non-motion `OH;` request over the descriptor-selected bulk OUT endpoint completed. The bulk IN endpoint returned no cutting-area reply within three seconds. Neither test supplied the manually confirmed 523 × 877 mm dimensions or the operator-set origin.

Roland documents a size readback in its [GS-24 setup instructions](https://downloadcenter.rolanddg.com/contents/manuals/GS-24_Win_Manual_EN/GS-24_USE_EN_04_7_2.html). Its [CAMM-GL III instruction table for the PNC cutters](https://downloadcenter.rolanddg.com/contents/manuals/PNC-1850%2B1200_USE_E.pdf#page=45) identifies the hard-clip limits request. This is family-level protocol evidence. The GS-24-specific USB exchange used by the manufacturer remains unresolved. A GS-24 USB protocol reference or vendor-supported interface for independent native implementations is needed. The project’s [clean-room standard](https://github.com/storytold/craft-contrib/blob/main/standards/clean-room.md) excludes inspecting proprietary driver traffic. A tool position or zero limits in job coordinates do not establish the physical origin on the stock.

The rebuilt macOS bundle launched in a separate window and discovered the connected cutter while the original K27 review stayed open. The packaged CLI exposed the media query and its mock transfer matched all 800 calibration bytes. All four cutter tests passed, including malformed, oversized and shifted replies. The UI suite passed 3,802 tests, including the readback and manual fallback test. Its ten failures match the prior CUT-2 run by test name. The three affected crates passed all-target Clippy with existing workspace warnings. Formatting and the 31-crate layer check passed.


### Material-size evidence and next verification

Roland’s [GS-24 cuttable-area table](https://files.rolanddga.com/files/gs-24_usersmanual/responsive_html5/GS-24_USE_EN_03_2.html) distinguishes a measured sheet from the working limit for a roll. Width comes from the pinch roller spacing. In PIECE mode the GS-24 measures sheet length. At a detected length of 1,600 mm or more, it treats the material as a roll. ROLL and EDGE use a nominal cutting length of approximately 25,000 mm. That value does not measure remaining roll stock.

The Windows **Get from Machine** button is documented for this model. The public operator manual does not specify its USB request, framing, units, field order or reply format. The standard USB printer ID and the CAMM-GL hard-clip request tested to date did not return width or feed on the connected unit.

For [Roland DG support](https://www.rolanddg.com.au/support/gs24-support-form), request the GS-24 read-only USB transaction or a documented native API for the current cutting area, with the reply layout, units, axis order and unknown-feed indication. Ask whether the operator-set origin is available independently. Once documented, validate the reply directly against the cutter display on two different measured sheets and check the roll case separately. Use only Vivid's own communication for these tests.

### Cutter review layout

Send to Cutter shows the toolpath, device and material controls, and layout and cutting settings together. Rotation uses four quarter-turn buttons. Mirror offers horizontal and vertical reflection. The job starts at 100% scale. Scaling and reflection take place before rotation and placement. The material margins and copy spacing stay in millimetres. Align to margin clears the two placement offsets. These are job settings on the review snapshot, independent of the Design artwork and the cutter’s physical origin.

The macOS accessibility check found all 30 review controls inside the window at both 1440 × 900 and 800 × 500, and all 31 controls during mock confirmation at 800 × 500. Neither screen needed a scrollbar. Rotating K27 by 90° changed its dimensions from 116.88 × 172.68 mm to 172.68 × 116.88 mm. With vertical reflection selected, the mock received all 1,333 previewed bytes for its three paths.

A subsequent screenshot revealed that the rotation labels and the first mirror label rendered as ellipses despite having complete accessibility names. The layout now sizes each button to its text. A fresh 800 × 500 capture showed all four angles and all three mirror choices in full. Each choice was exercised on the K27 preview, and the 12 rotation and reflection combinations still matched their encoded coordinates.
