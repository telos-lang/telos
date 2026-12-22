---
ticket_code: T0114
---

# opt.semantic.live-universe-revisions — Implement revisioned live Universe source authority (ARTF003 S10)

Priority: **P0 correctness / P1 retained Universe**  
State: **OPEN**
Dependencies: 001; 003 summary contract; coordinate 005/006  
Review baseline: `2c6cce5e0994daae51f56980eff5a280ebaa32bf` (2026-12-05).

## Existing ownership

- [ARTF003 plan](../../../implementation/ARTF003-incremental-compilation/telos-incremental-compilation-plan.md)
- [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md)
- [opt.semantic.persistent-snapshot-roots](../closed/opt.semantic.persistent-snapshot-roots.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md).

## Defect and context

At review HEAD, telos-modules/src/builtin.rs has GLOBAL_LIVE_TREE: LazyLock<Arc<OnceLock<Arc<LiveTree>>>> and BuiltinSource Live carries root plus tree; builtin_interface.rs has static BUILTIN_PARSED_CACHE, BUILTIN_INTERFACE_CACHE and a declaration catalog OnceLock. A process-global discovery result can outlive edits or a changed live root unless cache keys/ownership explicitly separate source worlds. Embedded builtins and admitted immutable Universe artifacts are distinct authority paths and must not be invalidated as live source.

## Source and implementation scope

[builtin.rs](../../../../telos-modules/src/builtin.rs), [builtin_interface.rs](../../../../telos-modules/src/builtin_interface.rs), [module session](../../../../telos-modules/src/session.rs), [source](../../../../telos-modules/src/source.rs), [semantic session](../../../../telos-semantic/src/session.rs), [canonical Universe](../../../../telos-core/src/modules/canonical_universe.rs). Inspect exact LiveTree discovery/read behavior, cache key construction and all constructors (default root, environment override, explicit isolated root), and enumerate downstream callers before replacing global state.

## Patch sequence

1. Introduce explicit immutable UniverseSourceSnapshot (proposed name per S10) containing canonical root identity, source topology and exact module content fingerprints/read authority for one revision. Capture bytes or verify consistent reads so an edit during compile cannot mix generations; error/retry on inconsistent source world.
2. Each analysis/build generation receives one snapshot; new revision discovers deltas, shares unchanged source shards and invalidates changed module parse products. Do not let changing TELOS_UNIVERSE_LIVE_ROOT reuse another root's discovery/cache. Keep embedded source path immutable.
3. Key parsed cache by source identity/content and relevant parser producer, interface/linked topology cache by stable import/interface input products, declaration catalog by source-world authority; avoid rebuilding topology for pure body edit where topology unchanged. Remove or scope OnceLocks that freeze mutable live state, not every OnceLock indiscriminately.
4. Provide explicit revision/delta API for retained compiler/watch/LSP callers; thread through existing module and semantic session with opt.compile.source-syntax-summaries summary keys. Maintain stable identities and exact negative lookup authority as in opt.semantic.open-world-candidate-buckets. Avoid a second incremental engine.
5. Bound retained cache generations and keep previously held snapshots immutable. Do not mutate canonical checked-in artifact as part of testing. Coordinate canonical S10 sequencing: S9 certification remains final integration prerequisite, but the independent source-root isolation fix may land earlier.

## Acceptance

LIVE-01 same process sees two edits; LIVE-02 edit/revert same source fingerprint and semantic output; LIVE-03 two explicit roots and environment-selected roots isolate; LIVE-04 added/removed/changed import updates topology and negative lookup; LIVE-05 body-only edit leaves linked topology unchanged while changed body rechecks. Concurrent edit during snapshot read cannot publish mixed revision. Held prior snapshot and admitted artifact remain unchanged. Compare retained/cold bytes/diagnostics and measure discovery, parsing and link work. Record producer/source digests. Canonical ARTF003 S10 gate remains authoritative.

Record source revision, changes, regression evidence, timing and remaining gaps in STATUS and existing owner ticket. No claim of measured improvement from source inspection.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Live discovery and parsed/interface caches retain global state. SourceRevisionReceipt covers capture-local fingerprint reuse and does not provide a revisioned Universe source snapshot. Preserve immutable embedded/admitted paths.

Source anchors: `telos-modules/src/builtin.rs::GLOBAL_LIVE_TREE`; `telos-modules/src/builtin_interface.rs::BUILTIN_PARSED_CACHE, BUILTIN_INTERFACE_CACHE`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/ide/inference/universe-publication.md](../../plans/optimization/ide/inference/universe-publication.md)
