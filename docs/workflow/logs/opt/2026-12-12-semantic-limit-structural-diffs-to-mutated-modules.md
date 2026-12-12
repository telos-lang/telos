# Semantic incrementality — limit structural selection and diff to mutated modules

Date: 2026-12-12
Subplan: [Ticket 06](../../plans/compiler-optimization-next/06-limit-structural-diffs-to-mutated-modules.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [ticket-06.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/ticket-06.md), [opt06-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt06-scale.log), [opt06-diff.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt06-diff.log), [opt06-production.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt06-production.log), [opt06-rollback.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt06-rollback.log), [opt06-readd.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt06-readd.log), [opt06-cold.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt06-cold.log), [opt06-budget.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt06-budget.log), [opt06-build.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt06-build.log).

## Problem and implemented change

Retained sources were structurally hashed before reuse and contribution maps diffed across all modules. `telos-semantic/src/{session,semantic_shard}.rs`: `select_structure_shards`, `select_changed_source`, `contribution_delta_for_modules`. Retained immutable shards selected first; changed text hashed once; exact replacements/additions/removals only enter diff. Full-input source fingerprint fallback, pending delta recovery, source refresh and original fingerprint algorithm preserved. Full diff test oracle retained. Whole-map selection and retirement scans remain; no persistent map redesign.

## Verification and measurements

Five alternating debug pairs (original control flow vs candidate in same process; excludes parsing and downstream update).

| Untouched modules | Baseline ms | Candidate ms |
|---:|---:|---:|
| 1 | 0.082667 | 0.038084 |
| 32 | 1.698417 | 0.090041 |
| 256 | 13.207916 | 0.694125 |
| 256, larger bodies | 21.311625 | 0.675417 |

Largest workload: hash calls 258→1; source bytes copied 567336→20; range deletions 2050→1; compared pairs 257→1; fingerprint entry visits 12294→6. Map visits still 257 each. 31.6x isolated retained structural work.

Seven targeted executions passed: full-diff parity, scaling, pending failure, removal/re-add, cold-equivalent retry, budget retry, production module-delta regression (one hash and one pair; exact retained pointer and revisions). Reproduce: `cargo test -p telos-semantic --lib --features perf-observability structural_selection_delta_matches`; `cargo test -p telos-semantic --lib --features perf-observability structural_selection_delta_debug_scale -- --ignored --nocapture`; `cargo test -p telos-semantic --test semantic --features perf-observability production_module_delta_body_edit_reuses_structural_world`.

## Remaining gates

Whole retained update latency, allocations, wider recovery/source provenance matrix and release. Semantic build used scoped shim; no general export certification.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
