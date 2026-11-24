# Working a Vivid milestone

Documentation initialisation precedes M1. The first proposed implementation activity is the [macOS baseline](../ROADMAP.md). Each milestone requires explicit operator approval, a dedicated branch and its own dated Markdown record in this directory.

## Before implementation

1. Record the approved scope, base revision, branch and macOS environment. Inspect the current paths, commands and tests relevant to the change.
2. Define observable acceptance criteria, representative inputs and the applicable quality gates. Specify which outcomes a person should see in the desktop app and which an agent should see through MCP.
3. Identify the smallest coherent implementation. Record existing failures against the base where possible.

## Build and verify

1. Implement within the approved scope and add regression tests for behaviour at risk. Follow the upstream test and clean-room rules in [AGENTS.md](../../../AGENTS.md).
2. Build and launch the actual macOS application from the milestone revision. The inherited entry point is `cargo run --release --locked -p vectorcraft`. Exercise each user-visible path in that application. Capture screenshots where relevant and read the accessibility tree with each UI screenshot.
3. Exercise shared document operations through the applicable UI, CLI and MCP entry points. Record preconditions, commands or gestures, expected and observed results. For data or geometry changes, retain enough input and settings to reproduce the result.
4. Run applicable formatting, crate lint, regression and workspace gates from the repository instructions. Record exact invocations, outcomes and skipped or blocked checks with reasons. Follow the [failure classification](../KNOWN_ISSUES.md) when a check fails.

## Close the milestone

Update the milestone record, roadmap, decisions and known issues where affected. Commit the implementation and its evidence record on the dedicated branch. Report the commit, acceptance results and any open items. Completion requires reproducible evidence. Wait for explicit operator approval before beginning the next milestone.

## Record outline

| Section | What to record |
| --- | --- |
| Scope and baseline | Approval, branch, base revision, environment, implementation inspected, acceptance criteria |
| Change | Affected paths, smallest coherent change, tests added and why |
| Verification | Build and native launch, steps and inputs, observed results, screenshot and accessibility evidence, commands and gate outcomes |
| Failures | Inherited failures with base evidence, new failures, unverified or blocked checks |
| Handoff | Criteria met or outstanding, decision or issue links, branch and commit identification in the handoff, next approval needed |
