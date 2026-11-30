# Execution sequence and gates

Use [patch ledger](patch-ledger.md) for the atomic work assignments. One checkpoint = one stable semantic boundary. Work in small commits by checkpoint; before implementation promote/link under docs/implementation as required. Each checkpoint has dependencies, deliverables, tests and exit. C0 mandatory before all; C1 -> C2 -> C3 -> C4 -> C5 -> C6 -> C7 -> C8. Reflection's descriptor split must be landed atomically with C4 acquisition if executable public handles otherwise remain; C5 can develop independent descriptor algebra after C1. Run relevant tests at each step; broad final gates do not replace focused gates.

| ID | Boundary | Main contracts |
|---|---|---|
| C0 | Baseline and canonical API census | all U groups, stale docs, existing tests |
| C1 | Selector / surface / route foundation | U1 U2 |
| C2 | Site, Message, world and checked sends | U2 U3 |
| C3 | Live, unbound, associated, Dynamic and static families | U4 |
| C4 | Exact Methods, frozen inventory, acquisition | U5 and observation split |
| C5 | Complete reflection and metadata | U6 U7 |
| C6 | Mediation and capability confinement | U8 |
| C7 | Artifact, tooling, native and optimization | all |
| C8 | Migration closure and certification | all |
