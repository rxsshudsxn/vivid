# Vivid decisions

Initial direction recorded on 24 November 2026. Accepted entries express product and engineering constraints. Proposed entries require a decision when their milestone is scoped.

| Status | Decision | Reason and consequence |
| --- | --- | --- |
| Accepted | Start the Vivid desktop product on macOS using the VectorCraft Rust workspace and egui. | The existing engine, renderer, geometry and commands preserve editing capabilities and supply a baseline for future upstream integrations. |
| Accepted | Use a single native document for Design and Output, with persistent links from production instances to source art. | A source edit must propagate to placed copies, including after reopening a file. Production state participates in the same undo and recovery model. |
| Accepted | Share document commands across UI, CLI and MCP. Run expensive work outside the UI thread. | Users and agents need equivalent results, visible failures and safe cancellation while editing continues. |
| Accepted | Implement Cut, Bleed and Nest natively. Exclude the existing OUTPUT implementation from dependencies, code and runtime. | The fork owns its production behaviour and can test geometry against its own requirements. |
| Accepted | Keep editing and production local-first, with no mandatory account or subscription. | A local file and an explicitly connected local agent are sufficient for the core workflow. |
| Proposed | Use `.vivid` for new native documents. | M2 must settle the header, schema, migration and legacy-save behaviour before adopting the extension. |
| Open | Choose physical tolerances, supported artwork classes, stock constraints and initial print delivery target. | Each production milestone must define measurable limits and fixtures before implementation. |
| Accepted · 26 November 2026 | M1 adopted `.vivid` for new native documents, superseding the proposed extension decision above. | The existing v4 envelope and compatible legacy readers were verified in the [M1 report](milestones/M1_APPLICATION_IDENTITY.md). |
| Accepted · 4 December 2026 | Use `.vi` for new Vivid documents. | Existing `.vivid` projects save in place. Both suffixes use the same versioned envelope and document type. |
| Accepted · 26 November 2026 | M2 presents existing drawing and output tools on one open document. Defer creation of persistent production instances. | The [M2 acceptance criteria](milestones/M2_INTERFACE_REDESIGN.md) cover preservation of artwork, selection, history and identity through workspace switches. New source-to-instance links require their own implementation scope. |
| Accepted · 27 November 2026 | M4 links one cut contour to a selected closed path in place on its artboard. Separate Production Panels are deferred. | The link stores the source and artboard IDs in versioned native document metadata. Editing the source updates the centreline used for preview and plate export. [M4 scope](milestones/M4_CUT.md) |
| Accepted · M4 extension | Allow an explicit link to the selected clipping group’s native mask. | Compare the stored group and mask identities on every resolution. Content outside the mask remains editable, and releasing the mask invalidates the contour until restored or unlinked. |
| Accepted · 29 November 2026 | Begin M5 with adjustable bleed from the linked clipping boundary and original exterior artwork. | Store the distance with the cut link. Output and the bleed PDF derive a temporary clipping mask. The original cut remains the trim reference. [M5 scope](milestones/M5_BLEED.md) |
| Accepted · 29 November 2026 | Approve M5 and begin M6 with linked repeats of the panel on a sheet. | Keep one editable clipping group. Use its printable envelope for upright copies, spacing and sheet margins. [M6 scope](milestones/M6_NEST.md) |
| Accepted · 29 November 2026 | Approve M6 and export its complete sheet with printed bleed and a named CutContour separation. | The M7 target is a single PDF/X-4 stock page with one overprinting vector stroke per placed panel. [Print target and verification](milestones/M7_SHEET_PDF.md) |
| Implementation · 2 December 2026 | Derive app-owned egui styles from the resolved Craft appearance and keep compact field and rail hit sizes. | The same style reaches child viewports. Compact toolbar regression tests cover access to the third drawing mode and to the expanded Transform fields. [macOS UI milestone](milestones/MACOS_UI_REFINEMENT.md) |

When a decision changes, append its replacement with the date, rationale, affected milestones and any migration consequence. Keep the earlier entry traceable.
