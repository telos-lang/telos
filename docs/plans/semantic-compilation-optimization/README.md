# Semantic compilation optimization

Status: **PLANNED / implementation-ready decomposition**  
Branch audited: `feat/const-data`  
Audit base: `7633aed0b02751e8645f6ce86c323e309b3857ce` (2026-12-03)  
Parent optimization workspace: [`docs/plans/optimization/`](../optimization/README.md)

## Mission

Make Telos semantic analysis and compilation scale with the **semantic delta** rather than total solver state, total workspace size, or total runtime projection size, while preserving the expressive type system, deterministic artifacts, cancellation, proof correctness, and exact incremental invalidation already present in `telos-semantic`.

This workspace is deliberately narrower and more implementation-granular than the existing optimization umbrella. Existing tickets such as OPT-005, OPT-006, OPT-010, OPT-016 and OPT-024 remain the broader architectural owners. The tickets here decompose concrete source-level inefficiencies found in the current semantic/checking/lowering implementation into bounded changes that can be implemented and measured independently.

## Scope

Primary source areas:

- `telos-semantic/src/checker/inference.rs`
- `telos-semantic/src/types/relation.rs`
- `telos-semantic/src/types/row_solver.rs`
- `telos-semantic/src/types/substitution.rs`
- `telos-semantic/src/types/store.rs`
- `telos-semantic/src/types/overlay.rs`
- `telos-semantic/src/db/*`
- `telos-semantic/src/session.rs`
- `telos-semantic/src/incremental/*`
- `telos-core/src/modules/compile.rs`
- `telos-core/src/modules/semantic_lowering.rs`
- `telos-core/src/incremental/*`
- `telos-core/src/modules/universe_artifact_store.rs`
- `telos-lsp/src/analysis_service.rs`
- `telos-observability/*`

## Non-goals

This program must not:

- weaken language semantics or proof obligations;
- raise semantic budgets to hide repeated work;
- replace the existing `SemanticDb` with a second incremental framework;
- persist open-world products without complete evidence;
- globally memoize relation/proof outcomes without revision authority;
- parallelize mutation of canonical type identity in a nondeterministic way;
- claim speedups from debug-only, censored, failed, or unmatched runs;
- make parser incrementality a priority until semantic/lowering costs are measured and reduced.

## Target execution model

The desired normal edit path is:

```text
source edit
  -> changed syntax/module facts only
  -> exact semantic query frontier
  -> worklist-driven local inference
  -> query-local memoized relations/substitution
  -> persistent snapshot root delta
  -> changed lowering products only
  -> changed executable modules only
  -> deterministic artifact reassembly
```

A body-local edit with no signature/interface change should not trigger unrelated query providers, whole-workspace snapshot map materialization, or whole-runtime-module lowering.

## Ticket ordering

| Phase | Tickets | Goal |
|---|---|---|
| P0-A | SCO-001, SCO-002 | remove inference full-scan work and hash-heavy dense-ID storage |
| P0-B | SCO-003, SCO-004 | memoize relation subproblems and eliminate avoidable relation allocation |
| P0-C | SCO-005, SCO-006 | make row solving delta-transactional and normalization-local |
| P0-D | SCO-014 | make allocation/memory effects measurable before broad refactors |
| P1-A | SCO-007, SCO-008, SCO-009 | reduce structural rewrite/interner costs |
| P1-B | SCO-010 | eliminate known whole-map snapshot publication floor |
| P1-C | SCO-011 | make executable lowering incrementally reusable |
| P1-D | SCO-012 | extend safe cross-process semantic reuse |
| P2-A | SCO-013 | compact the semantic dependency graph representation |
| P2-B | SCO-015 | parallelize only after purity/locality/determinism prerequisites are met |

## Reading order

1. [Current-state audit](analysis/current-state.md)
2. [Target architecture](architecture/target-model.md)
3. [Decisions](DECISIONS.md)
4. [Ticket register](tickets/README.md)
5. [Verification matrix](verification/benchmark-matrix.md)
6. Individual tickets in implementation order
7. [Open questions](QUESTIONS.md)

## Parent-ticket coordination

This workspace refines, rather than replaces:

- `OPT-005 — compiler incremental query locality`
- `OPT-006 — compiler inference and proof work`
- `OPT-010 — observability and performance qualification`
- `OPT-016 — package build scheduling and incrementality`
- `OPT-024 — package-owned semantic incremental reconstruction`

When a focused ticket lands, update the appropriate parent ticket/status and record measured or structural evidence in the existing optimization logs. Do not create a second competing lifecycle authority.

## Definition of success

The program is successful when the following are all true:

1. local inference evaluates only constraints made dirty by changed solver facts;
2. repeated subtype/relation subproblems are reused within a semantic query;
3. canonical type traversal no longer clones heap-backed `TypeData` merely to recurse;
4. row solving does not clone the whole solver for transactional attempts;
5. substitution/materialization returns the original canonical ID for irrelevant/unchanged subtrees;
6. ordinary incremental publication performs zero whole-workspace map materializations;
7. body-local semantic changes relower only semantically affected executable products;
8. warm process restart can safely reuse a larger class of body/proof products;
9. allocation bytes, live memory, relation memo hit rate, constraint re-evaluation, and lowering reuse are regression-gated;
10. parallelism, if introduced, preserves deterministic semantic/artifact identity and does not increase memory beyond explicit limits.
