# Semantic compilation optimization

Status: **PARTIALLY IMPLEMENTED — current residual execution in next-wave program; historical audit below**  
Branch: `feat/const-data`  
Production-source audit revision: `7633aed0b02751e8645f6ce86c323e309b3857ce`  
Planning/source-equivalence verified through: `13e506349b56f29be342d47864d6dc4cf85e6abe`

Comparing the production-source audit revision through `13e5063…` shows documentation-only changes; no Rust/Telos production file changed. The source anchors in this workspace therefore remain current at this verification boundary.

Parent optimization workspace: [`docs/plans/optimization/`](../optimization/README.md)  
Budget/resource sibling workspace: [`docs/plans/semantic-analysis-budget-optimization/`](../semantic-analysis-budget-optimization/README.md)

## Mission

Make Telos semantic analysis and compilation scale with the **semantic delta** rather than:

- total inference-state size;
- total relation recursion volume;
- total row-solver state;
- total historical canonical type state;
- total workspace snapshot size;
- total runtime-module count.

The target is not a weaker type system. The target is to keep the existing expressive type system—generic inference, unions/intersections, rows, packs, associated projections, open-world conformance, exact incremental invalidation—while changing the implementation cost model so repeated checks are memoized, local state is dense, updates are event-driven, publication is persistent-root based, and executable lowering reuses unaffected modules.

## Relationship to adjacent planning

The optimization umbrella already owns broad architecture:

- [opt.compile.incremental-query-locality — compiler incremental query locality](../../workflow/tasks/open/opt.compile.incremental-query-locality.md)
- [opt.compile.inference-and-proof-work — compiler inference and proof work](../../workflow/tasks/open/opt.compile.inference-and-proof-work.md)
- [opt.runtime.observability-and-performance-qualification — observability and performance qualification](../../workflow/tasks/open/opt.runtime.observability-and-performance-qualification.md)
- [opt.compile.package-build-scheduling-and-incrementality — package build scheduling and incrementality](../../workflow/tasks/open/opt.compile.package-build-scheduling-and-incrementality.md)
- [opt.semantic.package-owned-incremental-reconstruction — package-owned semantic incremental reconstruction](../../workflow/tasks/closed/opt.semantic.package-owned-incremental-reconstruction.md)

The new semantic-budget workspace owns a different axis:

- preserving exact cancellation/budget outcomes;
- budget authority/scope;
- QueryBudget work attribution;
- CFG/loop fixed-point replay;
- finite grant policy;
- budget-scaling qualification.

This SCO workspace owns the **concrete algorithm/data-structure/incrementality changes** inside inference, relations, rows, type rewriting, SemanticDb transactions, snapshot freeze, and lowering.

Where both touch the same code:
- opt.semantic.preserve-resource-outcomes-and-budget-provenance/002/003 define resource semantics and attribution;
- opt.semantic.inference-worklist-solver/003/005 etc. must preserve those semantics while removing repeated work;
- opt.semantic.inference-relation-projection-proof-work is the budget-oriented umbrella; SCO tickets are the granular implementation decomposition for inference/relation/substitution;
- opt.runtime.allocation-and-memory-observability adds structural performance counters, while opt.semantic.work-attribution-and-budget-diagnostics owns QueryBudget work-kind/source attribution. Do not build duplicate telemetry.

## Verified architecture baseline

Telos already has:

- fine-grained `SemanticDb` products and dependency fingerprints;
- reverse invalidation and red/green revalidation;
- transactional semantic publication;
- retained semantic structure shards;
- frozen canonical TypeStore + persistent overlays;
- cross-process structural evidence/value persistence;
- retained-session LSP analysis/cancellation;
- build dispositions for unchanged/reassembled/relowered/incremental/cold paths.

The optimization program therefore works **inside and after** this architecture.

## Confirmed optimization fronts

The symptoms below come from the initial source audit. Completed tickets may have removed them; use [STATUS](STATUS.md) and ticket state for current implementation.

| Front | Source-confirmed symptom | Tickets |
|---|---|---|
| Inference | full rounds, cloned collections, sparse dense-ID state, global provenance rekey | opt.semantic.inference-worklist-solver, opt.semantic.dense-inference-variable-storage, opt.semantic.inference-provenance-local-merge |
| Relations | recursion-only visited set, TypeData clones, lane/obligation vectors | opt.semantic.relation-context-memoization, opt.semantic.borrowed-relation-views-and-scratch-elision |
| Rows | whole solver clone, normalization/lacks scans, shape temporary vectors | opt.semantic.row-solver-transaction-journal, opt.semantic.row-normalization-and-lacks-index, opt.semantic.row-unification-streaming-diff |
| Rewriting/interner | clone-before-dispatch, eager rebuilds, clone-before-interner lookup | opt.semantic.substitution-and-projection-rewrite-memoization, opt.semantic.type-store-borrowed-interning |
| Binder history | historical parameter full scan (resolved by Rank 2; opt.semantic.type-parameter-history-index focused-tested) | opt.semantic.type-parameter-history-index |
| Semantic DB | rich QueryKey graph; scheduler/dirty snapshots per transaction | opt.semantic.compact-query-id-dependency-graph, opt.semantic.semantic-db-transaction-delta-journal |
| Snapshot | hard-coded whole-map materialization estimate | opt.semantic.persistent-snapshot-roots |
| Lowering | repeated executable-analysis scans and all-runtime-module projection | opt.semantic.incremental-lowering-query-graph |
| Persistence | OpenWorld body/proof/dispatch families remain SessionOnly | opt.semantic.cross-process-body-proof-persistence |
| Measurement | missing structural/allocation counters for these changes | opt.runtime.allocation-and-memory-observability |
| Parallelism | deterministic serial semantic scheduler | opt.semantic.parallelism-prerequisites |

## Original implementation order

| Phase | Tickets | Purpose |
|---|---|---|
| P0-0 | **opt.runtime.allocation-and-memory-observability**, coordinate opt.semantic.work-attribution-and-budget-diagnostics | structural counters + budget attribution without duplicate telemetry |
| P0-1 | **opt.semantic.inference-worklist-solver**, opt.semantic.inference-provenance-local-merge, opt.semantic.dense-inference-variable-storage | event-driven inference and local representative state |
| P0-2 | **opt.semantic.relation-context-memoization**, opt.semantic.borrowed-relation-views-and-scratch-elision | memoized/allocation-light relations |
| P0-3 | **opt.semantic.row-solver-transaction-journal**, opt.semantic.row-unification-streaming-diff, opt.semantic.row-normalization-and-lacks-index | transactional/allocation-light rows |
| P1-1 | opt.semantic.substitution-and-projection-rewrite-memoization, opt.semantic.type-store-borrowed-interning, opt.semantic.type-parameter-history-index | rewrite/interner/history efficiency |
| P1-2 | opt.semantic.semantic-db-transaction-delta-journal, opt.semantic.persistent-snapshot-roots | remove update/publication O(workspace) floors |
| P1-3 | opt.semantic.incremental-lowering-query-graph | incremental module lowering |
| P1/P2 | opt.semantic.cross-process-body-proof-persistence | safe OpenWorld persistence expansion |
| P2 | opt.semantic.compact-query-id-dependency-graph | compact graph only if measured useful |
| P2 | opt.semantic.parallelism-prerequisites | bounded deterministic parallelism after locality work |

Budget correctness fixes from opt.semantic.preserve-resource-outcomes-and-budget-provenance/002 are not optional prerequisites to preserve: if they land first, SCO implementations build on them; if SCO work lands first, it must not make those corrections harder or collapse operational outcomes.

## Target edit path

```text
source edit
  -> exact SemanticDb invalidation frontier
  -> dirty-constraint inference
  -> local relation/substitution reuse
  -> allocation-light row/type traversal
  -> changed semantic products
  -> persistent snapshot root delta
  -> changed lowering modules
  -> deterministic artifact reassembly
```

## Reading order

1. [Current-state analysis](analysis/current-state.md)
2. [Verified source map](analysis/source-map.md)
3. [Target architecture](architecture/target-model.md)
4. [Decisions](DECISIONS.md)
5. [Ticket register](tickets/README.md)
6. [Verification matrix](verification/benchmark-matrix.md)
7. [Consistency/source verification](verification/consistency-audit.md)
8. Individual tickets
9. [Open questions](QUESTIONS.md)

## Non-goals

- no weaker type/proof semantics;
- no global budget increase as optimization;
- no second incremental engine;
- no duplicated budget telemetry owned by opt.semantic.work-attribution-and-budget-diagnostics;
- no persistence without world authority;
- no caching of operational terminal states as semantic facts;
- no order-dependent canonical IDs;
- no naive parallel TypeStore mutex design;
- no performance claims from failed/censored/debug-only runs.

## Success

The program closes when inference/relation/row/type-store/update/lowering work is demonstrably proportional to the affected semantic slice, memory/allocation is bounded and measured, cold/incremental results agree, and resource/cancellation semantics defined by the budget plan remain exact.

## 2026-12-06 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../semantic-compilation-next-wave/README.md) records current residual slices. opt.semantic.type-parameter-history-index's historical binder scan is resolved and focused-tested in Rank 2. opt.semantic.semantic-db-transaction-delta-journal remains partial because the scheduler clone remains; opt.semantic.inference-provenance-local-merge needs focused evidence; opt.semantic.cross-process-body-proof-persistence still requires candidate authority and checked-value availability. opt.semantic.row-unification-streaming-diff row allocation remains open, while opt.semantic.definitive-relation-scope/010 relation and helper reuse have focused-tested implementations. Other deferred work remains listed in [STATUS](STATUS.md) and the next-wave verification matrix. No release benchmark is claimed here.
