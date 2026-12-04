# CUT-2 · Output cutter review

4 December 2026. Branch `codex/vivid-cut-2` follows the approved CUT-1 engine at `c9bb566d6b` on Apple Silicon macOS.

**Acceptance.** Open the Kawasaki kit in Vivid, select K07 in the Output library, and open **Export → Send to Cutter…**. Review the final full-scale contour on 450 mm stock and export the same coordinates through the desktop. The operator reserved physical transmission for a separate confirmation.

**Reproduction.** Use the native Kawasaki kit with its prepared pieces. Select only K07, choose **Selected pieces**, and use a 450 mm usable width, 500 mm proof length and 5 mm margin. Leave rotation at 0°, mirror off, one copy, one pass and tolerance at 0.05 mm. Compare the exported .plt file with the CUT-1 proof for group 3633. The CUT-1 command stream has SHA-256 `961a4e9f82078da97016516d99d69e01f6f1259d123625ded3954d87398ded01`.

The approved artwork and its screenshots remain in the operator’s local evidence directory. The [implementation record](../CUTTING_IMPLEMENTATION.md) describes the settings, connection checks and transmission states. Physical orientation, origin and cancellation on this panel remain for a separately authorised test.

**Desktop evidence.** The packaged arm64 application opened the 29-piece kit in an isolated profile. K07’s preview contained one closed path, 301.65 × 286.15 mm. At 40 units/mm, the integer bounds were X 200–12,266 and Y 200–11,646. The accessibility tree exposed the diagram, job dimensions, selected piece, material controls and export action. The native Save dialog wrote 1,063 bytes. A binary comparison with the CUT-1 proof matched exactly, including the closing vertex. In a separate check the desktop mock receiver accepted all 1,063 bytes after confirmation. The review was reopened with no device selected. Physical USB transmission was withheld.

Choosing **Entire Output** on the same stock reported that the 1,230 × 1,726 mm job did not fit. Returning to **Selected pieces** restored the K07 proof at its original size.

Local review files:

- `local-evidence/cutting/cut2/kawasaki-k07.png` and `kawasaki-k07.ax.txt` in the same directory
- `local-evidence/cutting/cut2/verified-export/Cutting job.plt`

**Checks.** `cargo xtask bundle` built the arm64 app. Formatting, the 31-crate layer check and all-target release Clippy for the cutter and UI crates passed. Clippy still reports existing warnings elsewhere. `cargo test --locked --release -p vectorcraft-cutter -p vectorcraft-ui-egui --lib` passed all 3 cutter tests and 3,801 UI tests, including both new submission regressions. The 10 UI failures matched the Studio Grotesk baseline by test name, with no additional failures. Logs are in `local-evidence/cutting/cut2-suite.log` and `cut2-final-clippy.log`; the comparison baseline is `local-evidence/studio-grotesk/verification/tests-final.log`. The tests covered the changed crates. The full workspace suite and physical CUT-3 tests remain outside this run.
