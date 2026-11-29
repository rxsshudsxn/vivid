# Vivid roadmap

Project initialisation establishes the specification, engineering rules and milestone process. The sequence below is proposed. The operator must explicitly approve each milestone before it starts. The [milestone procedure](milestones/README.md) applies to every row.

| Milestone | Smallest coherent outcome | Acceptance evidence |
| --- | --- | --- |
| M0 · Foundation | Establish the inherited macOS baseline and identify native production integration points. | See the [M0 assessment, verification results and reproduction instructions](milestones/M0_FOUNDATION.md). |
| M0.1 · Compatibility investigation | Assess real Illustrator artwork and inherited production risks. | See the [compatibility evidence, conditional recommendation and owner review items](milestones/M0_1_COMPATIBILITY.md). |
| M1 · Application identity and brand | Establish Vivid’s independent macOS identity, application storage, agent identity and visual foundations. | Accepted on 26 November 2026 at `4287eca6f2`. See the [identity milestone](milestones/M1_APPLICATION_IDENTITY.md). |
| M2 · Interface redesign | Design and Output workspaces on one document. Output brings together the existing artboard, separation and preflight tools. | Accepted on 26 November 2026 at `314271a90d`. The [M2 review](milestones/M2_INTERFACE_REDESIGN.md) includes the actual macOS views, document continuity checks and inherited test result. New production instances are deferred. |
| M3 · Agent interaction | One-click setup with optional artwork-folder access, five clients, live status, activity and edit review. | The packaged app registered Codex from the toolbar and passed live path review, interrupted batch history, reconnection and crash recovery. Stop and Mark reviewed passed foreground keyboard and accessibility checks in Output and Design. Accepted on 27 November 2026 at `59c4a68e43`. [M3 evidence and task list](milestones/M3_AGENT_INTERACTION.md) |
| M4 · Cut | Generate a linked cut contour for the first supported class of paths. | Standalone and clipping-group mask links passed source editing, native reopen and full-scale spot plate checks. Releasing the mask revealed the original exterior artwork. Accepted on 29 November 2026 at `d442ebe7d7`. [M4 screenshots, plate and verification](milestones/M4_CUT.md) |
| M5 · Bleed | Generate adjustable bleed for an explicitly scoped class of artwork. | Linked clipping-group bleed verified at 1 and 3 mm in Output and PDF. Original artwork retained and missing coverage reported. Awaiting review. [Measurements and macOS proof](milestones/M5_BLEED.md) |
| M6 · Nest | Place linked copies on a sheet under documented stock, spacing and rotation constraints. | Check bounds, clearance, quantities and repeatability. Cancel a run and edit a source during another run. Verify that neither leaves stale placements. |
| M7 · Commercial print export | Deliver one agreed print target end to end. | Record the target requirements and independently inspect exported pages, boxes, separations, colour profiles and contours where applicable. Check reported limits on unsupported jobs. |

Command parity, local operation, safe persistence and responsive work are acceptance conditions from their first affected milestone. Native document links remain a production prerequisite. Their implementation milestone requires separate approval.
