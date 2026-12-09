# Vivid brand

**vivid.** is the wordmark. **Vivid** is the application name used in Finder, menus, window titles and accessibility labels. Use **Agent-native vector design.** as the descriptor, **Vector design, without the complexity.** for positioning, and **Anything but subtle.** for editorial or launch material.

The [light master](../../assets/vivid/wordmark.svg) and [dark master](../../assets/vivid/wordmark-dark.svg) contain original outlined lowercase letters. A single Signal Pink terminal dot carries the accent on both grounds. Keep the full word and its dot together, leave at least an i-stem of clear space, and retain the width-to-height ratio. The masters have no font dependency.

## Icon review

![Three original concepts at presentation and Dock sizes](media/icon-concepts.png)

| Concept | Construction | Vector master |
| --- | --- | --- |
| A · Monogram | A broad V with parallel inner and outer diagonals on a charcoal tile. | [A](../../assets/vivid/concept-a.svg) |
| B · Counterform | A straight edge and two converging curves leave an open geometric counter. | [B](../../assets/vivid/concept-b.svg) |
| C · Signal | A paper diagonal meets a rising pink stroke with a small break near its tip. | [C](../../assets/vivid/concept-c.svg) |

All three share a rounded charcoal tile and clear inset. The sheet shows 64, 32 and 16 pixel raster previews. The operator selected **A · Monogram** and directed that its finish match Subtle’s ribbon in a V shape. The revision keeps the V silhouette, gives the lower turn a broad radius and exposes the reverse of the band at the right terminal. The original three concepts remain available for comparison.

## Design references and provenance

The local Subtle repository supplied reference material for a charcoal tile, a single pink accent, a proportional semibold wordmark, token-sized controls and a compact Connect Agent entry. Its current pink ribbon icon has owner permission specific to Subtle. Vivid’s icon paths and lettering were drawn independently. Subtle’s macOS package uses its own executable, bundle ID and ICNS. Its agent review keeps the active document and external edits visible in the desktop. See Subtle’s `attribution/pending/subtle-product-identity.md`, `crates/ui-egui/src/toolbar.rs`, `assets/icons/app/subtle/`, `assets/platforms/macos/Subtle-Info.plist.in` and `docs/SUBTLE_M3_AGENT_REPORT.md` in the local checkout.

Paper’s published editor and connection documentation informed the canvas-first hierarchy, on-demand connection controls and restrained panel emphasis. All Vivid assets are local originals. [Paper](https://paper.design/) · [Paper’s connection documentation](https://paper.design/docs/mcp)

The local Output folders inspected contained production job files. A standalone OUTPUT brand kit, interface preview or installed application was unavailable there. The project adds no dependency on either reference application.

To reproduce a review bundle’s icon sizes on macOS, build the CLI and run `python3 packaging/macos/vivid-icon.py app-icon --out target/icon-review` with Pillow available. Substitute `b` or `c` for the other masters. The installer and egui use derivatives from the same master.


### Ribbon refinement

![Two ribbon finishes at Dock sizes](media/ribbon-review.png)

[Paper / Stone master](../../assets/vivid/ribbon-paper.svg) · [Paper / Signal Pink master](../../assets/vivid/ribbon-signal.svg). Both use the same original construction and flat fills.


### Flat ribbon prototype

![Vivid ribbon V with a pink reverse at the fold](media/ribbon-v.png)

The [flat prototype](../../assets/vivid/ribbon-v.svg) uses warm paper on both arms and a Signal Pink reverse visible inside the fold. A narrow darker pink edge describes the turn. The charcoal tile, rounded band ends and open V counter distinguish the mark at Dock sizes.

### Approved application icon

The operator supplied the full-size Subtle icon to guide the surface finish. The [dimensional V study](media/ribbon-material-study.png) gives the paper faces a broad radius, with edge highlights and reflected pink at the inner bend. The operator approved this exact image for Vivid.app. The [application master](../../assets/vivid/app-icon.png) supplies the pixels in the ICNS and both egui icon sizes.

The [editable dimensional master](../../assets/vivid/ribbon-dimensional.svg) reconstructs the silhouette with Bézier paths and separate lighting fills for the two ribbon faces. The raster study preserves the generated surface finish for comparison.

For the running macOS Dock icon, centre the approved image on a transparent square. At 128 px the charcoal tile measures 103 px across at its centreline. Finder applies the system inset to the full-bleed ICNS itself.
