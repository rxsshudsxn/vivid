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
