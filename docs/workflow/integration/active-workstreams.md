# Active workstreams and branch inventory

| Workstream | Branch | Owner scope | State at audit |
|---|---|---|---|
| Tuple closure, variadic/rest and forwarding | feat/stable-tuples-closure | Tuple calculus, checked calls, lowering/runtime | Active; recent forwarding receipt has positive focused witnesses and blocked Universe cases |
| Range and scalar evidence | feat/stable-tuples-closure | Range representation, static graph, dependent key evidence | Active; P1/P2 source-denied execution blocked by Universe admission |
| Static proof authority | feat/stable-tuples-closure | Relation outcomes, conformance discovery, generic evidence, DB observation | Five committed slices through 0897170f9; resource/session closure remains open |
| TelosDoc and Spec 41 | feat/stable-tuples-closure | Expectation infrastructure, corpus, hostile matrix | Partial; Phase 5 gate not closed |
| CI and G8 | feat/stable-tuples-closure | Release gate and four CI lanes | Partial; not a release candidate |
| Compiler/IDE optimization | perf/compiler-optimization (reference only) | Prior code and historical evidence | Adapted code already on foundation; exact parity and current-baseline performance still require qualification |
| Typed interception/Aegis | feat/interception-isolated | Proxy, Invocation, Proceed, Transformation, comparative evaluation | Dirty snapshot from 50f88bba8; export only feature-specific hunks; native execution gate outstanding |
| SlotMap | main worktree | Independent package changes | Outside this consolidation |

Committed ancestry: feat/const-data at d839d843e and interception baseline 50f88bba8 are ancestors of the foundation. Original perf commits db20a0a21 and 074db0100 have adapted counterparts d24ef887b and 76e213ba3 plus f1737450d. They are not patch-equivalent; do not claim complete parity or re-merge the old branch wholesale. Main has two exclusive documentation commits; keep unrelated dirty worktree changes untouched.

Recovery branches under checkpoint/boundary-a-* are archival, not active implementation branches.
