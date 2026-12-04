# Native vinyl cutting

## CUT-0 · connectivity and calibration

Base commit `15f91a9f6b`. The diagnostic is part of the bundled `vivid-cli`. The reusable Rust crate `vectorcraft-cutter` owns the integer job, validation, calibration encoder, bounded transmission and mock receiver. Its macOS adapter owns USB handles. Discovery and probe are separate from sending. No document or profile is modified.

### Hardware observations on Apple Silicon

Before connection the native discovery returned no match. After connecting the GS-24, the OS registry identified the device. A sandboxed device open failed with IOKit error 0xe00002be. The same bundled executable outside the development sandbox opened it. Reported USB vendor/product **0b75:0405**, configuration **1**, interface **0**, alternate **0**, class/subclass/protocol **07/01/02**. Bulk OUT **0x01** and bulk IN **0x82** each advertised a 64-byte maximum packet. The diagnostic claimed the interface, opened the OUT endpoint and released both. This test sent zero cutting bytes. The implementation resolves the actual descriptors on every connection. The registry ID is transient.

### Protocol and transport evidence

- Roland specifies USB 2.0 full speed, CAMM-GL III, 0.025 mm per software unit, and a 584 × 25,000 mm maximum cutting area. Speed 10–500 mm/s and force 30–350 gf are limits. Job generation leaves speed, force, blade offset and origin to the machine. The 1,230 mm shop print sheet exceeds this cutter's maximum width. [GS-24 specifications](https://downloadcenter.rolanddg.com/contents/manuals/GS-24_Mac_Manual_EN/GS-24_USE_EN_13.html)
- The manufacturer’s ROTATE diagram places the origin at lower left for 0°, X right and Y up on the material. At 90° the coordinate frame changes. The operator verifies the setting. [GS-24 axes](https://downloadcenter.rolanddg.com/contents/manuals/GS-24_Mac_Manual_EN/GS-24_USE_EN_09_3_11_3.html)
- Roland documents absolute positioning and pen moves in its CAMM command family. An earlier CAMM-GL III cutter lists PA, PU and PD. The GS-24 specifications name CAMM-GL III but provide no per-instruction compatibility table. The calibration uses only this candidate subset of HP-GL, with one integer coordinate pair per move. It emits no initialize, home, select-pen, velocity, force, feed-out or reset instruction. Actual motion confirms model-specific interpretation. [Roland instruction support chart](https://downloadcenter.rolanddg.com/contents/manuals/PNC-960%2B910_USE_E_R5.pdf) · [Roland command reference](https://downloadcenter.rolanddg.com/contents/manuals/CAMM-GL2_PRO_EN_R1.pdf)
- Inkcut's public device table identifies this exact model as a printer transport. Its public setup separates driver, connection and protocol, and describes raw printer queues on macOS. This is evidence for investigating USB printer class. Its GPL implementation and profiles were excluded under the repository clean-room rule. [Supported devices](https://github.com/inkcut/inkcut/blob/master/docs/supported-devices.md) · [Device setup](https://github.com/inkcut/inkcut/blob/master/docs/device-setup.md)
- USB printer class specifies protocol 1 (unidirectional) and 2 (bidirectional) print data on bulk OUT. The diagnostic opens exactly one eligible endpoint in alternate zero on an identified GS-24. Unknown or ambiguous interfaces fail closed. No guessed VID, PID or endpoint is used. The implementation neither installs a system extension nor seizes the device from another driver. [USB-IF printer class 1.1](https://www.usb.org/sites/default/files/usbprint11a021811.pdf)
- Selected `nusb` with the operating system's IOKit back end. It provides a safe Rust interface to discovery, descriptors, claims and bulk transfers. Direct IOUSBHost/IOKit bindings would require additional platform code. Linking libusb brings LGPL and distribution requirements outside repository rules. A CUPS raw queue requires local configuration and can spool or retry independently of Vivid. The development build uses neither. [nusb](https://docs.rs/nusb/0.2.9/nusb/) · [Apple IOUSBHost](https://developer.apple.com/documentation/iousbhost) · [libusb](https://libusb.info/) · [CUPS submission](https://openprinting.github.io/cups/doc/man-lp.html)
- All three new locked dependencies have an allowed MIT licence option. Exact versions, attribution and notices are in ATTRIBUTION.md and NOTICE. No external application, driver installation or scripting runtime is required.

### Reproduce the calibration

From the repository root on macOS:

```sh
cargo xtask bundle
cli="$PWD/dist/Vivid.app/Contents/MacOS/vivid-cli"
"$cli" cutter discover
"$cli" cutter dry-run
"$cli" cutter preview-test calibration.svg
"$cli" cutter export-test calibration.plt
```

Exports require new filenames. The 60 × 60 mm preview places a 50 × 50 mm square 5 mm from each axis, with a concentric 25 mm diameter circle. The circle runs first. The paths close explicitly, the final command lifts the tool, and the preview reads the same integer vertices as the encoder. The dry run received all 800 bytes. Each chunk is submitted at most once, at most 256 bytes at a time. A short transfer, disconnect or three-second timeout ends submission and reports the confirmed prefix. Buffered movement can continue. Stop the machine at its panel. A successful write establishes host transfer only.

Set `id` to the decimal registry ID from the current discovery. `"$cli" cutter probe "$id"` performs a read-only connection check. For a physical test, load a pen or scrap, set ROTATE to 0°, set the origin, and verify clearance on the machine. Use the actual usable width and available length in mm. Run `"$cli" cutter send-test "$id" "$width" "$length"`. Review and type the displayed confirmation in the terminal. Automatic replay is disabled.

Record measured X and Y spans, circle diameter, closure, observed path order, any error, and control-panel state. The concentric geometry cannot reveal an axis exchange. Validate orientation separately with asymmetric geometry before production use. Cancellation under load, buffer disposition and physical completion need operator observation. Signed distribution and sandbox behaviour need separate verification.

### CUT-0 verification record

The native arm64 bundle built and launched. The CLI unit and integration suites passed 63 tests. The cutter suite passed three tests covering encoded coordinate replay, dimensions, closure, bounds, short writes, mid-job disconnection and cancellation. The layer check passed for 31 crates and cutter all-target Clippy passed. The preceding full UI baseline had ten inherited failures (see the Studio Grotesk report); this milestone changes no frontend code.

The operator authorised exactly one calibration and confirmed 450 mm of stock width and at least 55 mm clear in the feed direction. The original registry attachment disappeared before opening; no bytes were submitted on that attempt. Discovery identified one fresh GS-24 attachment with matching descriptors. On that connection the operator-authorised job transferred **800 of 800 bytes**, once. This is a host transfer result. The operator confirmed a physical 50 × 50 mm square and a 25 mm diameter circle in the middle. This verifies basic two-path cutting and scale on this attachment. Measured closure error, observed order, independent axis orientation, cancellation and larger jobs remain unverified.

## Integration audit and milestones

| Stage | Native integration and acceptance |
| --- | --- |
| CUT-1 | Geometry lives in document points. The CAD HP-GL writer already handles centerlines, nested transforms, glyph outlines, clipping, adaptive flattening and ordering. Reuse its geometry independently of its generic initialization, pen selection and colour handling. Budget exhaustion or any fallback to unclipped geometry must block a cutter job. Consume prepared Output placements through `production_nest::prepared::output_preview` with only cuts enabled. Also handle the linked-mask and legacy sheet contracts in `production_cut` and `production_nest`. Normalize and validate device coordinates before encoding. Never scale a wide sheet to fit implicitly. |
| CUT-2 | Use the existing Output Export inspector, native widgets, background workers and document snapshot model. Review the final rounded machine vertices. Tie confirmation to that snapshot, settings and attachment. |
| CUT-3 | Physical calibration, orientation, multi-path transfer, disconnect, cancellation and stock checks. An open USB pipe provides no physical acceptance evidence. |
| CUT-4 | Test the packaged and signed app under intended permissions, repeat on complex decals and document known device responses. |
| CUT-5 | Consider optical registration, perforation, material presets, weeding lines and more device profiles after physical acceptance. |

## CUT-1 · Document toolpaths

The engine prepares a job from a document snapshot. The registered `cutter.prepare` query returns paths in integer device units, the actual cut dimensions in millimetres, duplicate count and geometry warnings. `cutter.proof` returns a full-size SVG and the matching machine command stream. Both operations run offline. Each polyline starts at a tool-up move and subsequent vertices are tool-down moves. The SVG flips the vertical display axis so the material origin appears at lower left.

The default scope uses the Output cut contours, including enabled holes and saved nesting placements. Selected pieces use their prepared cut geometry at source scale. For documents without production settings, Output can use vector paths stroked with a named CutContour spot swatch. A layer or an explicit artwork selection can instead supply visible centre lines. The geometry walk preserves ordinary clipping masks, evaluates repeated artwork and symbol transforms, and outlines live text in memory. Raster images are skipped with a warning. Live appearance effects requiring expansion must first have an explicit cut boundary. A tolerance or work-limit failure blocks preparation.

Millimetre placement follows curve flattening. Rotation uses counterclockwise quarter turns about the job frame and horizontal mirroring precedes rotation. The job frame is the physical stock rectangle for an entire nested Output sheet and the cut bounds for a selected piece. Copies fill rows from the lower-left margin. The planner removes consecutive coincident vertices and identical paths after device rounding, including reversed paths and closed paths with different start vertices. Intentional repeat passes follow deduplication. Interior paths precede surrounding contours. Optional travel optimisation can change the order or starting end. RGB colour filters use preview values and cannot distinguish spot inks sharing an alternate colour.

Example for a Vivid document with prepared Output geometry:

```sh
cli="$PWD/dist/Vivid.app/Contents/MacOS/vivid-cli"
"$cli" run --in panel.vivid --cmd cutter.prepare \
    --params '{"settings":{"widthMm":450,"lengthMm":300,"marginMm":5,"toleranceMm":0.05}}'
```

Supply usable length from the operator's measurement for the actual job. The planner bounds the complete requested layout before encoding. It never automatically divides or scales an oversized job. The offline Kawasaki check used the saved 29-piece, 1,230 × 1,726 mm layout. A 450 × 2,000 mm material setting rejected that sheet. Selecting group 3633 and using the selected-pieces scope with 450 × 500 mm material and a 5 mm margin yielded one 301.65 × 286.15 mm path. This check did not operate the cutter.

The packaged arm64 CLI prepared the selected Kawasaki panel on 450 × 500 mm proof stock. Independent replay of its 1,063-byte command stream reproduced all 90 SVG vertices in order, including closure. Every point fell within the 5 mm margins. This was a digital proof. The sole physical result remains the square-and-circle calibration above.

The calibration demonstrates two closed shapes on one attachment. It cannot distinguish a reflection or axis exchange. Physical acceptance still needs an asymmetric mark with a measured offset from the set origin, an observation of inner-before-outer order, and an operator-supervised check of cancellation and buffered movement. Release signing, sandboxed USB permissions and the desktop cutting panel remain separate acceptance items.

CUT-1 branches from `956da2a478` on `codex/vivid-cut-1`. The macOS arm64 bundle built with `cargo xtask bundle` and launched with an isolated profile. The packaged CLI produced the Kawasaki proof above. The six new engine regressions cover compound holes across nested copies, centreline clipping, hidden ancestor visibility, named spot strokes, glyph outlines, preservation of live artwork, mirrored/rotated coordinates and removal of reversed closed-path duplicates. The existing CAD HP-GL subset passed 90 tests. Formatting, the 31-crate layering check and all-target Clippy for the CLI, engine, CAD and cutter crates passed. The existing workspace emits lint warnings outside the cutter changes.

The final release-profile library run passed 194 CAD, 3 cutter and 8,386 engine tests. One CAD test and 15 engine tests retained their existing ignored status. One engine registry test failed on seven earlier Output commands: `nest.setPlacements`, `cut.preparePieces`, `cut.setPieces`, `bleed.setPieces`, `output.colors`, `output.replaceColor` and `nest.repack`. Inspection of base `956da2a478` confirmed all seven were already registered and missing from the plug-in review lists. Both new cutter queries passed that check individually. The complete workspace suite was not rerun for this engine-only milestone.

## CUT-2 · Send to Cutter in Output

Branch `codex/vivid-cut-2` starts at approved CUT-1 revision `c9bb566d6b`. In the Output job inspector, **Export → Send to Cutter…** opens a material preview. Selecting a prepared piece opens its cut contours at source scale. Entire Output uses the sheet placements. Selected artwork and document layer scopes are available from **Cut from**.

Set usable width, available feed length and margin in millimetres. The review starts with 450 × 500 mm proof material and a 5 mm margin. These values are editable estimates. They are not measurements from the cutter. The review shows scale, quarter-turn rotation, horizontal or vertical mirroring, position from the margin, copies, spacing, passes, flattening tolerance, colour and travel optimisation in the same window. Align to margin clears X and Y offsets. The view marks the lower-left origin. Optional tool-up lines are a display overlay. Test cut opens a separate calibration preview with its fixed 5 mm inset.

Preparation runs against an immutable document snapshot. The preview draws each integer vertex from the same job that produced the reviewed command bytes. A document or selection change invalidates the review. Editing settings prepares a new job and clears confirmation. Export saves the reviewed bytes to a .plt file. USB discovery, a connection probe and a mock device are available independently of export.

For a physical send, select the actual attachment, connect, review transmission, check the loaded material and origin, and confirm once at the machine. The sender reopens that attachment without seizing the interface, sends the reviewed bytes with the CUT-0 transport, and consumes the confirmation. Preparing the same geometry again requires another explicit review. Cancellation stops subsequent submissions and reports the confirmed prefix. Stop buffered motion using the physical controls. The transferred state reports host writes only.

The macOS K07 review and native file export reproduced all 90 CUT-1 vertices. The desktop file matched the reference command stream byte for byte. The [CUT-2 verification record](milestones/CUT_2_OUTPUT_REVIEW.md) gives the settings, digest and evidence locations.

## CUT-3 · Physical panel validation

CUT-2 was approved at `3405081572`. The [K07 hardware record](milestones/CUT_3_PHYSICAL_VALIDATION.md) records an operator pass on 523 × 877 mm material after Vivid transferred the approved 1,063-byte K07 job. Supervised failure handling and observed internal cut order remain open.

**Material readback.** On macOS, connect the GS-24 in **Send to Cutter** and select **Read cutting limits**, or run `vivid-cli cutter media REGISTRY_ID`. This requests the current CAMM-GL hard-clip limits without starting material sensing or moving the tool. A zero-based reply within the device limits is presented in millimetres. Compare it with the usable stock on the cutter, especially the remaining feed on a roll, before selecting **Use checked dimensions**. Changing dimensions rebuilds the final toolpath preview. A timeout, malformed reply, translated limits or missing reply endpoint leaves the entered dimensions available for manual review. Confirm the origin on the cutter. The connected GS-24 timed out on this query. Automatic stock measurement on this device is still unverified. See the [CUT-3 hardware record](milestones/CUT_3_PHYSICAL_VALIDATION.md).

## Offline cutter-stock nesting

Prepared Output pieces can be packed at 100% onto independent fixed-size cutter sheets in Send to Cutter. Each sheet has its own preview, export and confirmation. Stock nesting is available without a connected device. See the [Kawasaki acceptance record](milestones/CUTTER_STOCK_NESTING.md) for settings, measured gaps, excluded pieces and the reproducible proof queries.
