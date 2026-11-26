# M3 · Agent connection, activity and change review

Started 26 November 2026 on `codex/vivid-m3-agent-interaction` from approved M2 commit `314271a90d1181b2bb88db3c3da993b5cecd8a5b`. The first desktop deliverable is a local Codex connection that identifies the open Vivid document in both workspaces. The planned review flow uses one representative vector edit before expanding coverage.

## Starting evidence

- M2 verified live MCP inspection, path editing, undo, redo and native save/reopen on one open drawing. At M3 kickoff, the packaged CLI independently passed headless initialization as `vivid-mcp`, tool discovery, creation of a 200 × 120 document, a rectangle edit and undo. The object count increased by one and returned to baseline with the same document UID. This run used temporary read/write roots, Safe Mode and the M2 build. [M2 verification](M2_INTERFACE_REDESIGN.md)
- The CLI already selects a live or headless backend. The live client authenticates and checks that the desktop and CLI agree on file roots, including on reconnect. The desktop drains requests during its host loop. A cancellation can end the client's wait while a live command continues. That distinction must be visible in activity and review. [CLI entry point](../../../apps/vectorcraft-cli/src/main.rs) · [Live backend](../../../crates/mcp/src/backend.rs) · [Desktop request handling](../../../crates/ui-egui/src/app/control.rs)
- Subtle’s local M3 and activity reports describe authenticated activity, selection-aware edits and a review action that protects subsequent manual work. These behaviours inform Vivid’s vector workflow. M0.1 also identified unresolved human-approval tests around plug-in installation and replacement. Successful ordinary edits do not qualify those privileged actions. [M0.1 failure inventory](M0_1_COMPATIBILITY.md)

## Task list and acceptance criteria

| Order | Task | Observable acceptance |
| --- | --- | --- |
| 1 | Map the existing connection and review paths. | Initial source inspection and headless smoke check complete. Trace the live session lifecycle and identify which events prove a client is listening, authenticated, active or disconnected. |
| 2 | Add a compact Agent control and on-demand Codex setup in Design and Output. | A person can find setup, choose the local file scopes, connect and see the live document. Show actionable errors for failed connections or mismatched roots. Keep credentials out of copied instructions, logs and artwork. Preserve the centred workspace switch and canvas space. |
| 3 | Ground edits in the inspected artwork. | For the first reviewable edit, inspect document identity, revision, artboard and selected object IDs. Change tabs or edit the target before applying the request. A stale request must ask for a fresh inspection and leave both documents intact. |
| 4 | Show real activity and cancellation. | Distinguish waiting for a client, connected, inspecting, editing, completed and failed. Show progress where the operation reports it. Keep the canvas responsive. A timeout or disconnect with an unknown outcome stays identifiable until checked. Report cancellation as complete only when execution actually stops. |
| 5 | Review and reverse a supported agent edit. | Move one named path through the existing command system. Show which object changed and its before/after position. Locate it on canvas. Revert an eligible edit through native history, then redo it. Make a later manual edit and verify that the older review cannot undo it. Identify actions that lack detailed review. |
| 6 | Qualify permissions and recovery. | Exercise the existing human-only approval contract separately from ordinary artwork review. Check disconnect/reconnect, document close/switch and interrupted work against native history and recovery. Keep inherited approval gaps explicit before exposing related actions. |
| 7 | Verify the packaged macOS app. | Use real Codex and scoped local artwork to exercise connection, inspection, edit, review, reversal and disconnect. Repeat the headless regression. Verify keyboard focus and accessible names in both workspaces, capture light/dark windows with their accessibility trees, run applicable gates and record inherited failures separately. |

The first review target is a completed document edit. Privileged actions that require consent retain their separate approval flow. Connection details and review open on demand. The permanent canvas layout stays available for drawing. Production tools and new document schema work remain in their respective milestones.
