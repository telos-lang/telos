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

- [OPT-005 — compiler incremental query locality](../../workflow/tasks/open/optimization/OPT-005-compiler-incremental-query-locality.md)
- [OPT-006 — compiler inference and proof work](../../workflow/tasks/open/optimization/OPT-006-compiler-inference-and-proof-work.md)
- [OPT-010 — observability and performance qualification](../../workflow/tasks/open/optimization/OPT-010-observability-and-performance-qualification.md)
- [OPT-016 — package build scheduling and incrementality](../../workflow/tasks/open/optimization/OPT-016-package-build-scheduling-and-incrementality.md)
- [OPT-024 — package-owned semantic incremental reconstruction](../../workflow/tasks/closed/optimization/OPT-024-package-owned-semantic-incremental-reconstruction.md)

The new semantic-budget workspace owns a different axis:

- preserving exact cancellation/budget outcomes;
- budget authority/scope;
- QueryBudget work attribution;
- CFG/loop fixed-point replay;
- finite grant policy;
- budget-scaling qualification.

This SCO workspace owns the **concrete algorithm/data-structure/incrementality changes** inside inference, relations, rows, type rewriting, SemanticDb transactions, snapshot freeze, and lowering.

Where both touch the same code:
- SBUD-001/002/003 define resource semantics and attribution;
- SCO-001/003/005 etc. must preserve those semantics while removing repeated work;
- SBUD-006 is the budget-oriented umbrella; SCO tickets are the granular implementation decomposition for inference/relation/substitution;
- SCO-014 adds structural performance counters, while SBUD-003 owns QueryBudget work-kind/source attribution. Do not build duplicate telemetry.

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
| Inference | full rounds, cloned collections, sparse dense-ID state, global provenance rekey | SCO-001, SCO-002, SCO-017 |
| Relations | recursion-only visited set, TypeData clones, lane/obligation vectors | SCO-003, SCO-004 |
| Rows | whole solver clone, normalization/lacks scans, shape temporary vectors | SCO-005, SCO-006, SCO-018 |
| Rewriting/interner | clone-before-dispatch, eager rebuilds, clone-before-interner lookup | SCO-007, SCO-008 |
| Binder history | historical parameter full scan (resolved by Rank 2; SCO-009 focused-tested) | SCO-009 |
| Semantic DB | rich QueryKey graph; scheduler/dirty snapshots per transaction | SCO-013, SCO-016 |
| Snapshot | hard-coded whole-map materialization estimate | SCO-010 |
| Lowering | repeated executable-analysis scans and all-runtime-module projection | SCO-011 |
| Persistence | OpenWorld body/proof/dispatch families remain SessionOnly | SCO-012 |
| Measurement | missing structural/allocation counters for these changes | SCO-014 |
| Parallelism | deterministic serial semantic scheduler | SCO-015 |

## Original implementation order

| Phase | Tickets | Purpose |
|---|---|---|
| P0-0 | **SCO-014**, coordinate SBUD-003 | structural counters + budget attribution without duplicate telemetry |
| P0-1 | **SCO-001**, SCO-017, SCO-002 | event-driven inference and local representative state |
| P0-2 | **SCO-003**, SCO-004 | memoized/allocation-light relations |
| P0-3 | **SCO-005**, SCO-018, SCO-006 | transactional/allocation-light rows |
| P1-1 | SCO-007, SCO-008, SCO-009 | rewrite/interner/history efficiency |
| P1-2 | SCO-016, SCO-010 | remove update/publication O(workspace) floors |
| P1-3 | SCO-011 | incremental module lowering |
| P1/P2 | SCO-012 | safe OpenWorld persistence expansion |
| P2 | SCO-013 | compact graph only if measured useful |
| P2 | SCO-015 | bounded deterministic parallelism after locality work |

Budget correctness fixes from SBUD-001/002 are not optional prerequisites to preserve: if they land first, SCO implementations build on them; if SCO work lands first, it must not make those corrections harder or collapse operational outcomes.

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
- no duplicated budget telemetry owned by SBUD-003;
- no persistence without world authority;
- no caching of operational terminal states as semantic facts;
- no order-dependent canonical IDs;
- no naive parallel TypeStore mutex design;
- no performance claims from failed/censored/debug-only runs.

## Success

The program closes when inference/relation/row/type-store/update/lowering work is demonstrably proportional to the affected semantic slice, memory/allocation is bounded and measured, cold/incremental results agree, and resource/cancellation semantics defined by the budget plan remain exact.

## 2026-12-06 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../semantic-compilation-next-wave/README.md) records current residual slices. SCO-009's historical binder scan is resolved and focused-tested in Rank 2. SCO-016 remains partial because the scheduler clone remains; SCO-017 needs focused evidence; SCO-012 still requires candidate authority and checked-value availability. SCO-018 row allocation remains open, while SCN-009/010 relation and helper reuse have focused-tested implementations. Other deferred work remains listed in [STATUS](STATUS.md) and the next-wave verification matrix. No release benchmark is claimed here.
