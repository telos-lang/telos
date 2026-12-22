---
ticket_code: T0087
---

# opt.semantic.scaling-regression-and-qualification — Qualify large functions, scaling, and cold/incremental resource behavior

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/checker/flow/worklist.rs and checker/inference.rs have scoped worklist implementations; qualification records remain under the optimization program.

**Remaining** Run the scanner-shaped fixture under normal policy and compare cold/retained results, resource terminals and scaling counters. Preserve hard-authority bypass checks and record release evidence separately.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P0 qualification**  
Depends on: opt.semantic.work-attribution-and-budget-diagnostics for meaningful baseline; implementation tickets as applicable  
Coordinates: opt.runtime.observability-and-performance-qualification, SCO verification matrix

## Objective

Make “ordinary valid large Telos code compiles under bounded semantic analysis” a regression-tested compiler property.

## Canonical real-program fixture — unsplit CLI scanner

Preserve a fixture structurally equivalent to current branch `packages/cli/src/scanner.telos::scan`.

Required shape:

- outer argument traversal;
- long-option branch;
- grouped short nested loop;
- positional-rest nested loop;
- Option/Result/enum matches;
- mutable index/mode state;
- ordinary method calls.

Even if production CLI source is later helperized, the fixture remains unsplit.

Acceptance:

- normal default policy;
- no per-fixture budget override;
- no special “large function” annotation;
- no blanket default increase as the reason it passes.

## Helper-shape equivalence experiment

Maintain both:

~~~text
A: monolithic scanner
B: helper-extracted equivalent
~~~

Compare:

- semantic result;
- hard work;
- local query work;
- probe/block counts.

Local scheduling may differ. Hard authority must not be multiplied simply because B has more callable boundaries.

## Synthetic matrix

Use `../verification/budget-verification-matrix.md`.

Important dimensions:

- straight-line body size;
- loop body size;
- sibling loops;
- nested loops;
- match arms/shape;
- generic constraints;
- relation DAGs;
- projection depth;
- live flow state;
- row shape;
- exact static iteration.

## Provisional envelope

The current target values are explicitly **engineering probes**, not language limits:

| Probe | Initial target | Rationale |
|---|---:|---|
| executable AST nodes/callable | ~2,000 | catches source-size coupling beyond normal small methods |
| CFG nodes | ~512 | stresses block scheduling without mega-generated code |
| ordinary call sites | ~1,000 | isolates call/inference overhead |
| match arms | ~256 | exceeds common hand-written cases and covers generated enums |
| nested runtime loops | 4 | exposes multiplicative replay |
| live flow bindings | ~250 | stresses join/widen state |

After repository-wide complexity collection, replace these with measured percentiles + explicit headroom.

## Repository complexity cohort

Add a test/probe utility to rank callables by:

- AST nodes;
- CFG nodes/edges;
- loops/nesting;
- match arms;
- call sites;
- live binding estimate.

Select representative successful packages/callables as a stable cohort.

## Structural acceptance

A passing wall clock with more hidden work is insufficient.

Track:

- root hard units;
- local query units;
- work categories;
- loop probes;
- CFG transfer requeues;
- solver relation/inference counters;
- flow structural counters;
- finite grants;
- memo hits;
- query recompute/reuse in retained session.

## Scaling expectations

- ordinary straight-line work approximately tracks source semantic operations;
- one loop does not replay the entire unchanged body for arbitrary convergence rounds after opt.semantic.cfg-worklist-loop-fixed-point-analysis;
- nested loop depth does not multiply invariant semantic work by all enclosing probe counts;
- flow-state work scales with relevant live state and is explicitly bounded;
- pathological proof/search can terminate with attributable BudgetExceeded.

## Cold/incremental parity

For every performance optimization:

1. run retained update;
2. run fresh final-source analysis;
3. compare stable semantic outputs;
4. compare executable/lowering products when relevant.

Use the complete edit matrix in the shared verification document.

## Performance qualification

opt.runtime.observability-and-performance-qualification owns controlled release timing protocol.

SBUD adds:

- budget/resource counters;
- scanner fixture;
- structural scaling.

Do not claim a percentage speedup from debug builds or failed/censored runs.

## Closure

opt.semantic.scaling-regression-and-qualification closes only when:

- scanner passes normal policy;
- hard-authority bypass tests pass;
- large-function scaling is structurally acceptable;
- cold/incremental semantics agree;
- resource terminal diagnostics are actionable;
- numeric defaults have either remained unchanged or any recalibration is justified by post-optimization corpus evidence.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.compile.qualification-baseline](opt.compile.qualification-baseline.md), [opt.compile.final-qualification](opt.compile.final-qualification.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
