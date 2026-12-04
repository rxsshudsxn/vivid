# Cutter-stock nesting

Approved 4 December 2026 on Apple silicon macOS. Branch `codex/vivid-cutter-stock-nesting` starts at `5ec6c935ce`.

The acceptance job is one copy of each approved Kawasaki piece on 523 × 877 mm sheets at 100%, using the prepared cutting paths. Use 5 mm margins and part spacing and allow rotation. Account for every piece, measure clearances on the rounded cutter paths, compare those paths to the encoded preview, and verify the source and its saved print placements. All verification is offline.

## Operation

In Output, open **Export → Send to Cutter**. Choose **Entire Output** or **Selected pieces**, enter the usable stock dimensions, then enable **Nest on cutter stock at 100%**. Set the margin, piece gap, copy count and rotation option. **Cutter sheet** selects one independent preview and export. Positions are measured from the lower-left device origin. Each physical sheet would require its own material setup and confirmation.

The engine reads the prepared cut projection, including the enabled holes and contour offsets, and quantises the flattened paths to the 0.025 mm device grid. It sorts the pieces by descending bounding area and places their contour profiles on fixed stock using the existing strip packer. The planner prefers quarter-turns. For a piece that exceeds the usable area in both upright orientations, it checks its actual cut paths at whole-degree angles and picks the fit with the shortest feed. The first sheet that can accept a copy is used. The smallest occupied height among the permitted turns wins. The packer reserves holes for their parent piece. It is deterministic and does not guarantee a globally optimal arrangement. The print recipe and Design transforms are read-only. Cutter settings live in the review window.

The registered `cutter.prepare` and `cutter.proof` queries accept the same settings as the desktop review. The one-based `stockSheet` selects the sheet. The response includes placement names, groups, copy ordinals, angles, bounds, sheet counts, unplaced pieces and measured clearances. The ordered device vertices feed both the SVG preview and the CAMM-GL III encoder.

## Kawasaki result

| Sheet | Pieces | Closed paths | Minimum cut-to-cut gap | Smallest stock-edge clearance |
| --- | --- | ---: | --- | ---: |
| 1 | K21, K27, K01, K02 | 7 | 5.452 mm, K21–K01 | 5.000 mm |
| 2 | K24, K06, K12, K18, K13 | 5 | 7.457 mm, K24–K12 | 5.000 mm |
| 3 | K16, K26, K09, K10, K23 | 5 | 6.208 mm, K26–K10 | 5.000 mm |
| 4 | K15, K20, K25, K28, K29 | 7 | 6.299 mm, K28–K29 | 5.000 mm |
| 5 | K04, K07, K05, K08, K03, K22, K14, K19, K17, K11 | 10 | 6.009 mm, K17–K11 | 5.000 mm |

All 29 pieces fit at 100%. K21 measures 921.68 × 416.15 mm upright. With 5 mm margins, the usable area is 513 × 867 mm. Quarter-turns alone cannot fit K21. Rotating it 71° keeps the complete cut geometry on stock. The sheets contain 34 closed paths, including the two 20 mm holes on each of K27 and K29.

The private evidence in `local-evidence/cutting/stock-nest/` includes the labelled nest map, five full-size SVG previews and their command streams, the desktop screenshots with accessibility trees, and `verified.json`. To reproduce, open the native Kawasaki kit in the packaged CLI, then run `cutter.prepare` and `cutter.proof` with the settings below, incrementing `stockSheet` from 1 through 5.

```json
{"settings":{"source":"output","nestToStock":true,"widthMm":523,"lengthMm":877,"marginMm":5,"spacingMm":5,"copies":1,"scalePercent":100,"allowRotation":true,"stockSheet":1}}
```

The independent audit checked every SVG polyline against decoded pen-up and pen-down coordinates, compared the paths with the individually prepared source cuts after rigid placement, measured distances and intersections on the final polygons, and accounted for all 29 sources. The print layout query matched the original 29 placements on the 1,230 × 1,726 mm sheet. The original native file matched its pre-run SHA-256.

## Desktop verification

Built the Apple silicon Vivid.app bundle and opened the native kit in an isolated window. The operator flow was Output → Export → Send to Cutter → Entire Output → Nest on cutter stock at 100%. The desktop review displayed each of the five sheets. Its piece names, sheet count, nearest gap and edge clearance matched the independent audit on every sheet. The screenshots have matching accessibility trees. All 21 checked controls fit in the 800 × 500 window. The cutter selector was empty throughout.

The packaged CLI produced five full-size SVG proofs. Decoding every CAMM-GL III coordinate reproduced all 34 preview paths vertex for vertex. Each matched the corresponding original cut after rigid placement to within 0.036 mm, including device-grid rounding. The audit also exercised a selected subset and rejection of an undersized sheet. It verified the SHA-256 of the native file after export.

Scoped checks passed on macOS: 29 engine production-cut tests, the diagonal-fit regression and six Output and export UI tests. Formatting, crate layering, the offline release bundle and all-target Clippy for the engine and UI passed. Clippy and the bundle reported warnings outside the changed lines. The first synthetic print-layout test fixture lacked a prepared bleed boundary. Preparing that boundary through the existing command fixed its setup before the successful run. Hardware sending and full workspace CI were outside this offline verification.
