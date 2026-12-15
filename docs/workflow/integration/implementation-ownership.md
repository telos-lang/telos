# Implementation ownership and coordination

Assign a single responsible implementer for each overlapping surface before starting edits. The assignments below are role-based; actual agents must coordinate explicitly.

| Surface | Owner role |
|---|---|
| core_surface/tuple_calls.rs, tuple calculus, checker/call.rs | Tuple semantic owner; coordinate with proof and Range owners before shared hunks |
| Range value kernel, static constant and key admission | Range owner; coordinate schema changes with integration owner |
| generic_evidence.rs, impls.rs, traits.rs, types/relation.rs, db/query.rs | Proof authority owner |
| Runtime Tuple/argument lowering and rest forwarding | Tuple runtime owner |
| Artifact compatibility/version gates, portable evidence, Universe regeneration | Single integration owner; no concurrent schema allocation |
| TelosDoc expectation and fixture/qualification infrastructure | Qualification owner |
| Compiler/IDE session reuse | Optimization owner after qualified checkpoint |
| Interception-specific proxy, Invocation, Proceed, lowering | Interception owner; do not copy upstream snapshot into production branch |
| Branch publication, integration receipts, release acceptance | Consolidation owner |

Before edits record the base HEAD, scope, expected shared files and qualification command. Do not commit another owner's hunks. Shared file changes require coordinated review; avoid staging by directory when different owners are active. Do not change the shared Universe artifact solely to make a feature test pass. Use compatible isolated builds and canonical production.

At slice completion record exact commit, changed paths, debug receipts, failed/blocked cases and follow-up. Push non-force. If concurrent changes prevent a coherent commit, preserve separately and coordinate; never treat a WIP snapshot as a qualified slice.
