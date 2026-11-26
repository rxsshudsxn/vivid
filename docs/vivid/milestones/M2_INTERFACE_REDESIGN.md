# M2 · Interface redesign

The operator accepted M1 at `4287eca6f264d05bbe2b1e7cb6d1719a03a495ef` and opened M2 on 26 November 2026. The branch is `codex/vivid-m2-interface-redesign`. The inspection environment is Apple silicon, macOS 27.0.1 and Rust 1.95.0.

Design and Output will operate on the same open document. The operator chose the existing artboard, separation and preflight tools for Output. Persistent production instances and their schema, migration, undo and recovery semantics are deferred to a separately scoped milestone. The existing M1 native format and source-protection rules apply throughout M2.

## Task list

| Status | Task | Acceptance evidence |
| --- | --- | --- |
| Complete | Inspect the M1 shell, workspace persistence, panel commands and baseline evidence. | The inspection below identifies the current implementation and the comparison drawing. |
| Next | Simplify Design around the canvas, drawing tools, selection properties and layers. | On a fresh profile, open the comparison drawing and edit a path. Reach type, appearance and advanced tools through the visible controls, menu or command search. Record which controls moved and how to reach them. |
| Planned | Organise Output around Artboards, Separations Preview and Production Preflight. | Select an artboard, inspect an ink plate and open a preflight finding using the existing implementations. Preserve the reported limits of preflight and export. |
| Planned | Add a visible, keyboard-accessible Design/Output switch. | A user can switch both ways with pointer and keyboard, identify the active workspace through its accessible state and return to the canvas. Preserve existing workspace presets, user layouts and saved profiles, including custom layouts already named Design or Output. |
| Planned | Prove document continuity and editing access. | Edit artwork in Design, switch to Output and back, then exercise undo, redo, native save and reopen. Compare document identity within the session, object IDs across reopen, selection and undo history across a switch. Check that switching alone leaves a clean document clean. Inspect the same active document through live MCP. |
| Planned | Build the macOS app and present the redesign for visual review. | Capture both workspaces on the same drawing in light and dark appearance, with their accessibility trees. Check narrow windows, larger UI scaling and keyboard focus. Run applicable regression tests, formatting, Clippy and architecture gates, compare inherited failures with M1, and commit the verified implementation. |

## Implementation inspected

- The [application bar](../../../crates/ui-egui/src/chrome.rs) already hosts workspace selection. The [workspace implementation](../../../crates/ui-egui/src/workspaces.rs) dispatches `window.workspace`, remembers per-layout changes and restores saved layouts. This gives M2 an existing path through menus, commands and the desktop interface.
- The current built-in presets share the [dock layout builder](../../../crates/ui-egui/src/panel_docking.rs). The Printing and Proofing preset brings Info forward. The proposed Output workspace needs direct access to the [separations panel](../../../crates/ui-egui/src/panels/separations.rs) and the [preflight panel](../../../crates/ui-egui/src/panels/preflight.rs), which runs the registered `document.preflight` command.
- Use the [public studio drawing](../media/studio-proof.svg) and the M1 [light](../media/m1-light.png) and [dark](../media/m1-dark.png) windows for comparison. M1 recorded 22 inherited egui library failures. Its [verification report](M1_APPLICATION_IDENTITY.md) and the [artwork compatibility assessment](M0_1_COMPATIBILITY.md) remain the baseline.

This kickoff records source inspection and approved scope. M2 desktop, accessibility and regression results will be recorded against the implemented revision.
