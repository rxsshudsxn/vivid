# Vivid known issues and verification gaps

The initial inspection used VectorCraft revision `4fbca02f5b`. The [M0 foundation report](milestones/M0_FOUNDATION.md) records the subsequent runtime and quality-gate evidence against those same application sources.

| Area | Evidence | Resolution evidence |
| --- | --- | --- |
| macOS baseline | See the M0 report for the environment, inputs, gate outcomes and remaining coverage. | Repeat the same workflows on candidate upstream revisions and record any differences. |
| Upstream CI on Rust 1.95.0 | The fork-point workspace fails Clippy with ten unique diagnostics across colour, trace, path operations and the script engine. | Compare each diagnostic against the next approved upstream update. The M0 report gives the command and all affected locations. |
| Native tests on the fork-point sources | The [M0 test inventory](milestones/M0_TEST_RESULTS.md) records failing test identifiers and reruns affected by storage pressure. | Repeat with the recorded inputs and toolchain when assessing an upstream update. |
| Real-world AI masters and print output | M0.1 found a missing linked raster, a PDF-only fallback with lost editing structure, and a localized print discrepancy in a separate job. | Recheck the affected workflows and the owner’s approved plates using the [M0.1 compatibility report](milestones/M0_1_COMPATIBILITY.md). |
| PDF export robustness | The M0 stack overflow was localized to nested artwork traversal in the shared PDF writer. | Verify a bounded, recoverable refusal and preservation of the prior file before release. [M0.1 risk assessment](milestones/M0_1_COMPATIBILITY.md#stack-overflow-assessment) |
| Native identity | The [native extension check](../../crates/format/src/lib.rs) recognises the upstream and legacy extensions. The same module describes distinct envelope and inner document versions. | M2 documents version handling and demonstrates migration, preservation of retained fields and safe refusal of unsupported saves. |
| Print validation coverage | Upstream preflight inspects matters such as fonts, missing links and image resolution. Its documented coverage excludes bleed adequacy and validation of the exported PDF. [Upstream coverage limits](../production-preflight.md#coverage-limits) | M7 demonstrates the agreed delivery target with independent checks on the actual export. |

For a failure, record the exact check, environment, input and symptom in the milestone record. Classify it as **inherited** only when the same check reproduces on the stated base revision or a matching base run documents it. Classify it as **new** when it first appears with the milestone change. Use **unverified** while comparison evidence is missing. Keep separate entries for each class and link the evidence when resolving one.
