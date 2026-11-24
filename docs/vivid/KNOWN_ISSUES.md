# Vivid known issues and verification gaps

The initial inspection used VectorCraft revision `4fbca02f5b`. This documentation pass did not run the application or its quality gates. Inherited runtime failures and new runtime failures are both unassessed.

| Area | Evidence at initialisation | Resolution evidence |
| --- | --- | --- |
| macOS baseline | Source inspection establishes the starting architecture. Build, launch, recovery and live MCP behaviour still require a run on macOS. | M1 records the environment, inputs, commands and observed outcomes. |
| Native identity | The [native extension check](../../crates/format/src/lib.rs) recognises the upstream and legacy extensions. The same module describes distinct envelope and inner document versions. | M2 documents version handling and demonstrates migration, preservation of retained fields and safe refusal of unsupported saves. |
| Print validation coverage | Upstream preflight inspects matters such as fonts, missing links and image resolution. Its documented coverage excludes bleed adequacy and validation of the exported PDF. [Upstream coverage limits](../production-preflight.md#coverage-limits) | M7 demonstrates the agreed delivery target with independent checks on the actual export. |

For a failure, record the exact check, environment, input and symptom in the milestone record. Classify it as **inherited** only when the same check reproduces on the stated base revision or a matching base run documents it. Classify it as **new** when it first appears with the milestone change. Use **unverified** while comparison evidence is missing. Keep separate entries for each class and link the evidence when resolving one.
