---
ticket_code: T0113
---

# opt.semantic.retained-session-delta-floor — Audit and eliminate retained-session global copy/scan floors

Priority: **P1 measured retained-session**  
State: **OPEN**
Dependencies: 001; coordinate 002/003 and 013  
Review baseline: `2c6cce5e0994daae51f56980eff5a280ebaa32bf` (2026-12-05).

## Existing ownership

- [opt.semantic.persistent-snapshot-roots](../closed/opt.semantic.persistent-snapshot-roots.md)
- [opt.semantic.semantic-db-transaction-delta-journal](opt.semantic.semantic-db-transaction-delta-journal.md)
- [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md).

## Defect and context

The retained session already has persistent TypeStore roots and per-module shared structure shards. However, session.rs::update_with_budget_and_cancel_and_delta (around line 2232 at review HEAD) clones previous_store, previous_static_values, semantic_structure_shards, field_lifecycle_fingerprints, module diagnostics, declaration signature fingerprints, aliases and reverse dependency maps, among others. These are not necessarily deep copies; some are persistent roots or Arc handles. Their aggregate map traversal/allocation cost may dominate tiny edits even when providers are fully local. The scheduler clone (013) alone is not a proxy for this floor.

## Source and implementation scope

[session.rs](../../../../telos-semantic/src/session.rs), [db/mod.rs](../../../../telos-semantic/src/db/mod.rs), [session publication tests](../../../../telos-semantic/src/session/publication_tests.rs), [TypeStore](../../../../telos-semantic/src/types/store.rs), [module session](../../../../telos-modules/src/session.rs). Review the transaction entry, staged publication and rollback, field and signature comparison, alias/header dependency maintenance and freeze paths. Also measure package_image.rs graph clone before begin_incremental_revision; use shared Arc when ownership and isolation permit.

## Patch sequence

1. Inventory each clone/full traversal: actual container type, entry count, shared vs copied payload, reason, rollback/publication owner, phase, measured time and bytes. Separate unchanged root handle clone from full BTreeMap entry clone and deep payload clone.
2. Establish edit-local dirty module/declaration sets from existing contribution delta, not a new invalidation engine. Where previous/new maps are compared by full scan, derive changed keys at mutation sites; preserve deletion and diagnostic retirement.
3. For a confirmed dominant root, choose either existing delta journal, per-module copy-on-write shard or persistent map based on read/publication patterns. Apply changes only to touched keys; retain immutable previous snapshot for rollback and readers. Do not convert every container blindly or introduce RefCell-backed mutable published snapshots.
4. Ensure failed update restores all root references, query/dependency state and source observations. Use existing publication failpoints. Avoid scanning all keys at commit to rediscover change; deterministic ordering at serialization remains required.
5. Measure retained edit sequences before adopting more roots. Stop if locality is achieved and memory/time tradeoff unfavorable.

## Acceptance

At fixed one-body edit, vary untouched module count and historical edit count; report copied entries, allocations, phase wall time and provider counts separately. Demonstrate no full-root copy for each optimized map, identical previous snapshot under held reader, rollback at every staged publication failpoint, deletion/re-add, repeated edit/revert, cancellation, cold artifact/diagnostics parity and bounded retained RSS. Conditional scope: if profiling shows root-handle copies only or no material cost, document DEFERRED_WITH_EVIDENCE. Preserve opt.semantic.persistent-snapshot-roots structural closure for existing roots.

Record source revision, changes, regression evidence, timing and remaining gaps in STATUS and existing owner ticket. No claim of measured improvement from source inspection.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. The retained session stages publication and has per-key database undo. Inspect actual map copies and persistent handles separately; scheduler snapshot alone does not establish retained-edit cost.

Source anchors: `telos-semantic/src/session.rs::update_candidate_with_budget_and_cancel_and_delta`; `telos-semantic/src/db/mod.rs::SemanticDbUndoJournal`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/ide/inference/README.md](../../plans/optimization/ide/inference/README.md)
- [optimization/ide/inference/baseline-signatures.md](../../plans/optimization/ide/inference/baseline-signatures.md)
- [optimization/ide/inference/body-invalidation.md](../../plans/optimization/ide/inference/body-invalidation.md)

## Related planning proposal

[19-share-module-roots-on-body-edits.md](../../plans/optimization/compiler/incremental/19-share-module-roots-on-body-edits.md) is the supporting planning record. Current scope and acceptance are recorded below.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 06 · Restrict structural comparisons to changed shards

T0168/T0154 cover capture-local source revision hashing. For retained session updates, take the authoritative unchanged-delta branch before structural hashing, compute once per changed parsed unit, and compare contribution deltas only for replaced, added, removed or identity-changed shards. Include provenance-only changes and fall back to full comparison when mutation authority is incomplete.

**Acceptance**

Compare full-diff and cold oracles for range shifts, alias and visibility changes, deletion/re-addition, malformed edits, cancellation and rollback. Require zero structural hashes and pair comparisons within unchanged shared shards; measure selection, diff, allocations and total update. Persistent map changes require separate memory and latency evidence.

[Planning record](../../plans/optimization/compiler/incremental/06-limit-structural-diffs-to-mutated-modules.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/06-limit-structural-diffs-to-mutated-modules.md)

Source entry points to recheck

- [telos-semantic/src/session.rs](../../../../telos-semantic/src/session.rs)
- [telos-semantic/src/semantic_shard.rs](../../../../telos-semantic/src/semantic_shard.rs)
- [telos-semantic/tests/semantic/incremental/recomputation_metrics.rs](../../../../telos-semantic/tests/semantic/incremental/recomputation_metrics.rs)

### 19 · Share module roots on body edits

Classify interface changes before materializing graph roots. On proven body-only edits retain immutable import and reverse roots, stage rebuilt products explicitly and advance generation once. Avoid negative-resolution scans only with complete authority. Keep parsed-source materialization as the first control; further sharing depends on measured cost.

**Acceptance**

Compare forced slow, retained and fresh paths for shifted import spans, newly present candidates, interface errors, alias removal, moves, delete/re-add and failed edits followed by another edit. Preserve old readers and rollback. Require root identity reuse and no negative scan on the proven path.

[Planning record](../../plans/optimization/compiler/incremental/19-share-module-roots-on-body-edits.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/19-share-module-roots-on-body-edits.md)

Source entry points to recheck

- [telos-modules/src/session.rs](../../../../telos-modules/src/session.rs)
- [telos-modules/src/authority.rs](../../../../telos-modules/src/authority.rs)
- [telos-modules/tests/workspace_session.rs](../../../../telos-modules/tests/workspace_session.rs)
- [telos-modules/tests/import_resolution_reuse.rs](../../../../telos-modules/tests/import_resolution_reuse.rs)
