---
ticket_code: T0185
legacy_id: ACQ-031
---

# opt.compile.archon.contextual-rejected-supertrait-contract-authority — Contextual rejected supertrait contract authority

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

P0 correctness, T0093/T0094. Existing trait surface reads now propagate through ordinary contextual implication traversal, including rejection. Baseline stale retained dispatch (0 vs cold 1) reproduced; three-revision candidate and 23/23 incremental integration tests passed. No new query kind or persistence promotion. Missing/retired surface, witness completeness, nested resolver and projection authority remain open. Debug build, 11/11 additional unit/policy/manifest tests, Ecom 4/4 passed; timing excluded due to external compilation. [Analysis](../../plans/optimization/compiler/archon/analysis/contextual-rejected-supertrait-contract-authority.md) · [Evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-031-20261208/).
