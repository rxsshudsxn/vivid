# Vivid roadmap

Project initialisation establishes the specification, engineering rules and milestone process. The sequence below is proposed. The operator must explicitly approve each milestone before it starts. The [milestone procedure](milestones/README.md) applies to every row.

| Milestone | Smallest coherent outcome | Acceptance evidence |
| --- | --- | --- |
| M0 · Foundation | Establish the inherited macOS baseline and identify native production integration points. | See the [M0 assessment, verification results and reproduction instructions](milestones/M0_FOUNDATION.md). |
| M0.1 · Compatibility investigation | Assess real Illustrator artwork and inherited production risks. | See the [compatibility evidence, conditional recommendation and owner review items](milestones/M0_1_COMPATIBILITY.md). |
| M2 · Native document and links | Decide the file identity and migration policy, then save one source with multiple linked production instances. | Reopen a new document and legacy fixtures. Change the source, undo and recover. Verify instance identity, placement and retained artwork. Demonstrate safe handling of newer or unsupported data. |
| M3 · Design and Output | Introduce the macOS canvas-first shell and workspace toggle over the same document. | Switch by mouse and keyboard. Check that source edits appear in Output and inherited editing tools remain reachable. Capture each workspace and its accessibility tree. |
| M4 · Cut | Generate a linked cut contour for the first supported class of paths. | Verify physical dimensions, source updates and matching preview and export geometry. Exercise unsupported input, cancellation and undo. |
| M5 · Bleed | Generate adjustable bleed for an explicitly scoped class of artwork. | Measure coverage at straight edges and corners against the requested distance. Check source preservation and report portions with inadequate coverage. |
| M6 · Nest | Place linked copies on a sheet under documented stock, spacing and rotation constraints. | Check bounds, clearance, quantities and repeatability. Cancel a run and edit a source during another run. Verify that neither leaves stale placements. |
| M7 · Commercial print export | Deliver one agreed print target end to end. | Record the target requirements and independently inspect exported pages, boxes, separations, colour profiles and contours where applicable. Check reported limits on unsupported jobs. |
| M8 · Agent connection experience | Make live connection, target document and operation status clear to users and agents. | Connect an external MCP client locally, identify the document, edit it and cancel a long job. Verify the same results and errors through UI, CLI and MCP. |

Command parity, local operation, safe persistence and responsive work are acceptance conditions from their first affected milestone. M8 covers the connection experience after the underlying operations have been exercised.
