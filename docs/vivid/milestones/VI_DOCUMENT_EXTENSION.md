# Native document extension

Approved 4 December 2026. Branch `codex/vivid-vi-extension`, based on `a29bc43ad3`.

New Vivid documents use `.vi`. Existing `.vivid` projects open and save at their original location. Save As and Save a Copy suggest `.vi`. Both extensions use the existing native reader and writer, macOS document type and MIME type. VectorCraft and DrawCraft continue through the existing import workflow.

Acceptance covers the suggested filename, legacy save destination, editable round trips, rejection of unrelated binary data, and desktop document registration. Existing user projects and historical proof fixtures keep their names.

## Verification on macOS

The release bundle advertises `.vi` first and `.vivid` second for `app.vivid.desktop.document`. The isolated macOS window opened a copied native sheet named `Project.vi`. Its accessibility title and screenshot are recorded in `local-evidence/vi-extension/`.

Using the packaged CLI, Save As wrote a new `.vi` file from a copy of the M6 nested-sheet fixture. Both suffixes reopened as editable documents. Subsequent metadata edits saved back to the respective files, and `nest.inspect` matched the original production settings. A synthetic, unrelated binary named `Instrument.vi` failed to open and kept its original bytes. A headless MCP session, confined to the verification folder, also opened the legacy file, saved a `.vi` copy and read its production settings after reopening it.

All 308 targeted format, engine, desktop, UI and MCP tests passed. Two MCP tests exercised a local loopback server. The macOS release bundle, formatting, all-target Clippy for the affected crates and crate-layer checks passed. Clippy reported existing warnings outside the change. Full workspace CI was not run.
