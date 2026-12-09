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

## First desktop review

The macOS **Agent** control shares the current window. A person chooses the artwork folder and enables an authenticated loopback listener. Setup runs on a worker thread. The copied registration command specifies the bundled CLI, the credential file and matching read and write scopes. MCP presence starts after client initialization and scope verification. A disconnected client expires from the display within 15 seconds of its last heartbeat while the window is processing events.

The first supported review action moves one named native path. The live inspector returns a target that identifies the running instance, document, revision and artboard. The move checks that target, the path ID and editability before running the registered `object.transform` command. The result records the path name and the two positions. **Select path** uses `select.set`. **Undo move** uses `edit.undo` and checks the active document, latest history step and document snapshot first. Review state belongs to the open window. The saved drawing uses its existing schema.

### Reproduce the drawing

From the repository root on macOS, build the application and create a disposable copy of Vivid’s public studio proof. ID 9 in this fixture is the diagonal pink stripe. The small pink dot has its own ID.

```sh
cargo xtask bundle
mkdir -p target/m3-review/artwork target/m3-review/profile
dist/Vivid.app/Contents/MacOS/vivid-cli run --in docs/vivid/media/studio-proof.svg \
  --cmd object.setProps --params '{"ids":[9],"name":"Signal stripe"}' \
  --export 'target/m3-review/artwork/Studio proof.vivid'
VIVID_CONFIG_DIR="$PWD/target/m3-review/profile" dist/Vivid.app/Contents/MacOS/Vivid \
  --new-instance "$PWD/target/m3-review/artwork/Studio proof.vivid"
```

Choose **Connect Agent → Codex → Add to Codex**. In a fresh Codex session using the live server, ask “Inspect this drawing. Move the path named Signal stripe 16 units right, keep its vertical position, and show the move for review.” The inspector provides the current target. Reusing an earlier target after an edit produces a stale-target error. The native review should show `(441, 82) → (457, 82)`. Select the path, choose **Undo move** and use Edit → Redo to repeat it. [MCP setup and tool contract](../../mcp.md)

### Regression checks

Verification targeted Apple silicon macOS 27.0.1 (26A434) and Codex CLI 0.167.1. The following checks used the locked workspace and the existing milestone build caches.

| Check | Result |
| --- | --- |
| MCP library tests, run from `crates/mcp` with local socket access | 185 passed. |
| UI library tests matching `agent::`, `workspaces::` and `tests::nativemenu::` | 24 passed. Coverage includes stale targets, a different active document, an independently selected rectangle, one-step undo/redo, protection after a later edit and the centred workspace switch. |
| UI library tests matching `chrome::tests::` and `panel_docking::tests::` | 74 passed and one inherited failure. The unchanged `the_app_bar_gives_up_its_right_hand_controls_in_order` assertion also failed in M0, M1 and M2. [M2 test record](M2_INTERFACE_REDESIGN.md) |
| `cargo fmt --all -- --check`, `cargo xtask assets`, `cargo xtask brands`, `cargo xtask layers` | Passed. The layer check covered 30 crates. |
| `cargo clippy --locked -p vectorcraft -p vectorcraft-ui-egui -p vectorcraft-mcp --all-targets` | Completed. All warning messages and their source files also appeared in the M2 or M1 logs. |

### Packaged application results

- The locked release build produced `dist/Vivid.app` and its CLI. The bundle property list passed `plutil -lint`. A fresh macOS instance opened the disposable drawing without a control-port startup flag. The Agent setup chose its folder and started sharing in that same window. A waiting listener and a connected Codex client produced different labels.
- Codex app-server initialized an ephemeral session and called the tools through the bundled MCP process. The live inspector found the named path. The first move changed its top-left point from (441, 82) to (457, 82). Repeating the request with the old inspection failed and left the point at (457, 82). **Select path** selected ID 9. Clicking **Undo move** restored (441, 82). Native Redo restored (457, 82), and Undo restored the original position again.
- Switching through Output and Design retained the same drawing and path position. A fresh inspection and move left the edit available for review. After the temporary client disconnected, the window showed **Waiting for a client**. Stopping sharing left the review visible and the temporary credential file was removed. Both review buttons accepted macOS accessibility focus.
- The packaged headless server initialized as `vivid-mcp`, created a path and undid it in the same document. It returned an error for the desktop-only review tool. The UI command catalogue matched its engine-facing mirror in `cargo xtask ui-commands --check`.

These 2880 × 1800 window captures use the same drawing at the same zoom. Their native accessibility trees identified the active drawing and the connected client. Both review captures exposed the path name, numeric positions, **Select path** and **Undo move**. The local setup capture contains the chosen folder path and stays outside Git. [Before the move](../media/m3-before-move.png) · [Review in light appearance](../media/m3-path-review.png) · [Review in dark appearance](../media/m3-path-review-dark.png)

### First review boundary

Commit `dc3ba4a9cb` delivered the named path review. The remaining M3 work at that point covered request activity, cancellation, interrupted-work recovery and plug-in approval. The checks below build on that first review.

## Activity and interrupted-work qualification

The second M3 change adds a bounded, in-memory request list to the Agent panel. It records the operation and the drawing active at admission. Each window assigns its own receipt IDs. Completion follows the tool result. A native job or a pending dialog has a separate submitted state. A stopped batch reports the number of steps processed, and keeps the results already applied. An interrupted request with no confirmed result stays visible until reviewed. Normal setup and recovery do not add fields to the native document.

An atomic batch records the generation of the undo group it opened. A missing client, stopping sharing or a separate edit closes that group while preserving completed work. A stale close cannot end a newer group. A reviewed single-path move retains its original document and history checks. The Agent panel uses the same controls in Design and Output.

### Reproduce the interruption checks

1. Launch the disposable studio proof above. Confirm the Agent panel names the drawing and the connected client. With a second clean document active, submit the earlier path target, then return to the original drawing and inspect its geometry.
2. In Output, request an atomic `command_batch` of 256 translations of the stripe by one unit right. Use the registered `object.transform` with `ids: [9]` and `matrix: [1, 0, 0, 1, 1, 0]` for each step. Choose **Stop after current step** during the run. If the panel reports *n* processed steps and the result reports no failed step, the new left edge should be 441 + *n*. Native Undo should restore 441 and Redo should restore the new coordinate.
3. Repeat from the original position with a separate disposable live MCP process. End that process during the batch. Allow its heartbeat to expire. Reconnect, inspect the stripe and test Undo and Redo. Check the recorded geometry before choosing **Mark reviewed**.
4. With only a disposable drawing in the test window, choose a recovery folder inside that run’s artwork directory. Run `file.recovery.save` and verify the copy exists. End that test instance, relaunch Vivid with its isolated preferences and recover the copy. Compare the geometry with the last live inspection and check that the source file’s checksum still matches.

### Regression results for the remaining M3 work

| Check on Apple silicon macOS | Observed result |
| --- | --- |
| Full `cargo test --locked --lib -p vectorcraft-mcp` with localhost access | 186 passed. A new test runs two of four rectangle commands, stops, inspects both new objects and undoes both with one native history step. |
| Targeted engine and UI library tests | 73 engine and 53 UI tests passed. Coverage includes recovery, undo groups, workspace continuity, stale path targets, plug-in consent and a separate edit beginning while a batch owns an undo group. Two MCP cases in the filtered run are included in the 186 above. The format filter matched no tests. |
| Repository checks | Formatting, asset attribution (398 files), brand strings, dependency layers (30 crates), the UI command catalogue and Git whitespace checks passed. |
| Chrome and panel docking UI tests | 74 passed. The inherited toolbar search-width assertion failed again at the same line as M2. |
| Four previously failing human-consent tests | All four reproduced on the first M3 snapshot. A missing macOS Command-key glyph interrupted the first dialog frame. Supplying the already bundled full Inter face let the original permission, replacement, repeated-question and heavy-filter assertions pass. The automation refusal regression also passed. |
| Clippy for `vectorcraft`, `vectorcraft-engine`, `vectorcraft-mcp` and `vectorcraft-ui-egui` with `--all-targets` | Completed. Of 43 distinct warning-message/source-file pairs, 42 also appeared in earlier milestone logs. The additional pair concerns the Boolean expression in `crates/engine/tests/command_sweep.rs`, a file identical to the upstream fork point. The strict upstream Clippy failures recorded at M0 remain a separate baseline. |

To repeat the targeted checks, add `--lib` and the following filters to the Cargo test invocation for the engine, UI and MCP crates. The run used two test threads.

```sh
RUST_TEST_THREADS=2 cargo test --locked --lib -p vectorcraft-engine -p vectorcraft-ui-egui -p vectorcraft-mcp -- \
  agent:: recovery:: undo_group installing_a_plugin installing_a_heavy_filter \
  the_install_approval injected_keys_and_pointer_input_cannot_approve_a_plugin_install \
  workspaces:: tests::nativemenu:: stopping_an_atomic_batch
```

### Packaged desktop and recovery results, 26–27 November 2026

The locked Cargo release build produced `dist/Vivid.app` and its bundled CLI. The bundle plist passed `plutil -lint`. All live cases below used disposable copies of the public studio proof in isolated profiles, matching filesystem scopes and temporary credentials. The Codex app-server attached to the packaged MCP process. A second MCP process allowed interruption without losing the independent observer.

| Case | Observed in the packaged app |
| --- | --- |
| Connection and drawing identity | A client with different roots was refused. Codex inspected the named stripe. After opening a second drawing, the earlier edit target was refused and the activity showed **Request failed**. Closing the second drawing returned to the original at x = 441. |
| Named path review | Codex moved **Signal stripe** from (441, 82) to (457, 82). Native Undo returned x to 441 and Redo restored 457. |
| Separate edit during a live Output batch | A 256-step batch moved the stripe 16 units before a separate rectangle command took over. Vivid reported **Stopped between steps**. The batch returned 16 successful translations and one refused step. One Undo removed only the rectangle and kept x = 457. The next Undo returned x to 441. Redo moved the stripe back to 457. |
| Human consent | An ordinary plug-in asking for read permission returned a pending human-consent dialog. The activity showed **Submitted to Vivid**. Cancelling dismissed the request. The four original UI tests separately exercised human approval. |
| Interrupted client in Design | During a second batch the editing client exited without a final reply. Its receipt changed to **Outcome unknown**. A newly connected client inspected the same document UID and the committed geometry. Two distinct runs retained 11 and 15 moves respectively. A single Undo and Redo reproduced the starting and interrupted positions in each run. |
| Recovery after terminating the disposable app | The native recovery store contained one copy. A fresh app process restored it as a modified drawing at x = 452 in the first run and x = 456 in the second. The new window had a new review identity and empty session activity. The SHA-256 of each original saved drawing stayed unchanged. |
| Bundled headless MCP | Initialized as `vivid-mcp`, created a path and undid it. The original object count and document UID matched. The desktop-only review request returned its documented error. |

### Foreground keyboard and visual verification, 27 November 2026

On the unlocked Mac, the packaged app from `84a37d157a` opened a disposable copy of the studio proof at 160.88% zoom. The test set macOS accessibility focus on each named button, confirmed the desktop accessibility tree reported it focused, and sent Space to that foreground Vivid process. The resulting change was checked through the live document and request history. The editing client was briefly paused during the Output run to allow focus and key delivery before the 256-step batch finished. The desktop remained active.

| Workspace and capture | Native accessibility evidence | Result after pressing Space |
| --- | --- | --- |
| [Output in dark appearance](../media/m3-output-stopped.png) | `AXStaticText Stopped between steps · Run several commands` and `AXStaticText 11 / 256 steps processed` | **Stop after current step** produced **Stop requested**. After the client resumed it returned 11 completed steps, zero failures and an interruption. The stripe reached x = 452. One native Undo restored 441 and Redo restored 452. |
| [Design in light appearance](../media/m3-design-interrupted.png) | `AXStaticText Outcome unknown · Run several commands`, `AXStaticText 9 / 256 steps processed` and `AXButton Mark reviewed` | The last progress update reported nine steps when the editing client exited. A fresh client inspected ten committed moves in the same drawing at x = 451. One Undo and Redo reproduced both positions. **Mark reviewed** dismissed that request and preserved x = 451. |

Both images are 2880 × 1800 native window captures with matching accessibility-tree observations from the same run. The saved source retained its original checksum. Sharing was stopped and the temporary credential was removed.

The full workspace suite and private Illustrator corpus were outside this agent-workflow run. Operator milestone acceptance remains open.

### Connection dialog revision, 27 November 2026

The operator requested an outlined connection control at the far right of the toolbar and an on-demand, centred setup dialog. The supplied screenshots informed the placement and the sequence of choices. The plug drawing, interface text and implementation are Vivid’s own.

**Connect Agent** opens setup in Design and Output. The person chooses the artwork folder and starts sharing. **Add to Codex** runs the installed Codex CLI on a worker thread to register this window as the local `vivid` MCP server. Manual setup and a copyable stdio configuration use the same executable, file scope and credential-file reference. **Copy prompt** provides a read-only way to check the live drawing. The connected toolbar control opens activity and path review.

To reproduce the live check, open a disposable copy of the studio proof in the packaged app. Open **Connect Agent**, dismiss it with Escape and reopen it. Choose the proof folder, press **Start sharing**, then **Add to Codex**. Open a fresh Codex chat and ask it to inspect the drawing and move **Signal stripe** 16 units to the right. Choose **View activity** and **Undo move**. The stripe moved from x = 441 to 457 and returned to 441. **Connection setup** reopened the dialog, where **Stop sharing** closed access.

The test used separate Vivid and Codex profiles. Opening setup alone created neither a credential nor a Codex entry. After registration, the entry referenced the bundled CLI, the actual loopback port, the chosen read and write folder and the credential file. A fresh Codex session authenticated and read the open drawing. Generic stdio clients have a copyable configuration. Codex was the client exercised end to end.

All 41 selected UI tests passed (`cargo test --locked --lib -p vectorcraft-ui-egui -- agent:: panel_docking:: tests::nativemenu:: workspaces::`). The dialog regression opens setup with Space, checks that sharing still requires a separate action, checks the footer spacing on a tall window and verifies that Escape returns keyboard focus to **Connect Agent**. The affected-crate all-target Clippy run reported 42 distinct warning and source-file pairs, all present in the preceding M3 run. This revision used targeted tests and the packaged desktop flow. The full workspace suite was last assessed separately.

The final release bundle placed the toolbar button 12 pt from the window’s right edge, after Search. Both native window captures are 2880 × 1800. The Design accessibility tree exposed **Add to Codex**, **Manual setup** and **Done**. The Output tree exposed **Other MCP clients**, **Copy MCP configuration** and **Done**. The completed run stopped sharing and removed its temporary credential. [Design · Codex setup](../media/m3-connect-agent.png) · [Output · Other MCP clients](../media/m3-connect-agent-dark.png)

### Five-client setup and Agent Ready

The change starts from `bd9c41465d` on the M3 branch. The operator requested five selectable clients, a guided installation flow and a visible connected state. The original Vivid dialog first confirms that Vivid is running. It then guides the user through client setup and offers a read-only prompt to copy into the client. Opening the dialog or changing the selection does not grant file access. The primary installation action shares the folder shown and uses that window’s port. Manual setup allows sharing the folder independently.

| Choice | Primary action | Manual option |
| --- | --- | --- |
| Codex | Register the window with the Codex CLI. | Preview and copy the shell command. |
| Claude | Register in Claude Code at user scope. | Preview and copy a Claude Desktop server entry. |
| OpenCode | Register a global local server with the OpenCode 2 CLI. | Preview and copy the OpenCode 2 configuration. |
| Cursor | Hand the local installation request to Cursor for confirmation. | Preview and copy the Cursor MCP settings entry. |
| Other | Start sharing the chosen folder. | Inspect and copy the stdio configuration directly in the dialog. |

The toolbar shows **Connect Agent** until an authenticated peer is present. **Agent Ready** opens the activity and path review. Stopping sharing, an offline notice or expiry of the last peer’s heartbeat restores the disconnected state. The example prompts ask about the current artboard or named paths. Client configuration formats and setup commands are documented in the [MCP guide](../../mcp.md).

All 49 selected UI library tests passed with the filters `agent:: workspaces:: panel_docking:: tests::nativemenu::`. New regression coverage decodes the Cursor link, parses the manual configurations and checks that their executable, arguments and file scope match. It also exercises both recognised and generic peers, including disconnection. The desktop and UI all-target Clippy run introduced no new warning and source-file pairs against the previous connection revision. Formatting, crate layers, asset attribution, brand and UI-command checks passed. The full workspace suite was outside this UI revision.

The packaged release was launched with disposable Vivid and Codex profiles and a copy of the studio proof. Native window captures and accessibility trees confirmed all five choices, the two example prompts, the configuration control and the ready toolbar. **Add to Codex** started sharing and registered the exact window in one action. Registration alone left the toolbar at **Connect Agent**. An independent stdio client launched the settings read directly from **Other**, inspected the drawing and exercised both connection and disconnection. A fresh Codex session then moved **Signal stripe** from x = 441 to 457. **Undo move** restored 441. **Stop sharing** restored the disconnected toolbar. The packaged headless smoke check also passed. Claude Code, Claude Desktop, Cursor and OpenCode installations were not exercised end to end. Their configuration shapes were checked against the client documentation and the shared launch settings.

[Codex setup in Design](../media/m3-agent-codex.png) · [Other configuration in Output](../media/m3-agent-other.png) · [Connected toolbar](../media/m3-agent-ready.png)

### One-click connection and workspace review

This revision starts from `805408a0eb`. Its acceptance drawing is the public studio proof above. The file picker moves under **File access…**. Clicking **Add to Codex** shares the open window and registers it with Codex, including from an untitled drawing. The desktop supplies private storage for file operations. **Manual setup** uses the same bound port, credential file and filesystem scope. Each desktop-created listener has its own credential, stored outside the agent’s filesystem scope. Stopping the listener removes that credential.

To review the workspace, start in Design with nothing selected, then select **Signal stripe**. Properties changes from physical artboard dimensions and units to transform, fill and stroke. Open **Artwork outline** beside Home to find the stripe in the Layers tree. Select a text object to expose Character and Paragraph. **More tools** opens the full tool drawer and **More properties** opens secondary object controls. Switch to Output on the same document to see sheet size, Artboards and Preflight. Separations remains available beside Preflight. The layout migration recognises the original factory panel arrangements and preserves custom arrangements.

To verify file access, use the default connection to inspect the open proof and attempt to list its containing folder with `file.list`. The default connection should decline the folder request. Use **Stop sharing**, then **File access… → Browse…** to select a disposable artwork folder, and start sharing again. A client using the new settings should be able to list that folder. Command-line users continue to supply explicit read and write roots.

The UI library run covering agent controls, workspaces, docking, Properties, toolbar, chrome and diagnostics had 175 passes and one failure. The failing search-width assertion, `chrome::tests::the_app_bar_gives_up_its_right_hand_controls_in_order`, is recorded in the [M0 test report](M0_TEST_RESULTS.md). All 66 automation-scope tests passed, including a reconnect that grants a different folder and verifies the old folder is refused. The untitled-drawing regression checks that the primary action requests private storage and registration in the same click.

The packaged macOS run used isolated Vivid and Codex profiles. Opening setup left both profiles without a new registration or credential. **Add to Codex** registered the bundled CLI on the window’s port. Direct folder access to the proof was refused. An independent stdio client launched the configuration displayed under **Other** and inspected the drawing. The toolbar showed **Agent Ready** once the client authenticated and reverted on disconnect. A fresh Codex session moved **Signal stripe** from (441, 82) to (457, 82). The native **Undo move** button restored (441, 82). After stopping sharing, the user-selected folder from the native macOS picker became accessible to the next connection and its credential changed. A third registration from an untitled drawing returned to private storage. All three listener credentials were removed on stop. Resizing the window from 1440 pt to 800 pt reduced the accessible Search button to its icon width. Restoring the window brought the full search field back.

| Native view | Accessibility and interaction check |
| --- | --- |
| [One-click setup](../media/m3-one-click.png) | The dialog exposed all five client choices, **Add to Codex**, **Manual setup**, **File access…** and the two example prompts. Browse was hidden on entry. |
| [Blank drawing](../media/m3-design-blank.png) | The inspector exposed the current artboard, units and **Edit Artboards**. On the studio proof, that button selected the Artboard tool and **More tools** opened the full drawer. |
| [Design with a selected path](../media/m3-design-outline.png) | The Layers tree docked on the left and exposed **Signal stripe**. Properties exposed Appearance and **More properties**. Opening the latter revealed Quick Actions. Selecting a text object exposed Character. |
| [Output in dark appearance](../media/m3-output-preflight.png) | Sheet size and Artboards appear above Preflight. The adjacent Separations tab addresses the same drawing. |

Formatting, asset attribution, brands, crate layers and UI-command catalogue checks passed. The desktop and UI all-target Clippy run produced 42 distinct warning and source-file pairs, all present in the previous M3 run. The packaged headless MCP server created and undid a path. The full workspace suite and individual installations of Claude, OpenCode and Cursor were outside this revision’s verification. The operator accepted M3 on 27 November 2026 at `59c4a68e4301c0665ddbf75a6647c11c528c2fff` and authorised M4 Cut.
