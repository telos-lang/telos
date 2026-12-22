---
ticket_code: T0080
---

# opt.semantic.work-attribution-and-budget-diagnostics — Add semantic work attribution and actionable budget diagnostics

Priority: **P0 measurement**  
State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)  
Depends on: opt.semantic.preserve-resource-outcomes-and-budget-provenance  
Coordinates: opt.runtime.allocation-and-memory-observability, opt.runtime.observability-and-performance-qualification

## Objective

Make every budget exhaustion answer:

- which root/query/callable stopped;
- which budget dimension stopped it;
- which semantic work category consumed capacity;
- which loop/probe/source region was active;
- how much work was actual versus repeated speculative replay.

## Ownership

Do not introduce a parallel telemetry framework.

- opt.runtime.allocation-and-memory-observability owns broad compiler work/allocation counters.
- opt.runtime.observability-and-performance-qualification owns release/performance qualification.
- opt.semantic.work-attribution-and-budget-diagnostics adds **resource-ledger attribution** and loop/source context needed to explain semantic budget exhaustion.

## SemanticWorkKind

Initial categories:

~~~text
CallableTransfer
LoopProbeTransfer
RelationStep
InferenceConstraint
InferenceVariableOrBound
ProjectionNormalization
GenericProof
CoverageUsefulness
CoverageInhabitation
GadtProof
RowSolver
FlowJoinEntry
FlowWidenEntry
FlowFixpointKeyEntry
StaticSemanticSpecialization
QueryResidualConstruction
Other
~~~

During the first phase, preserve existing unit semantics: one existing `charge_step` remains one work unit. Do not invent cross-category weights yet.

## Attribution context

Detailed/instrumented mode should associate charges with:

- root operation ID;
- QueryKey / callable;
- source range and expression/site identity where available;
- loop source and loop nesting;
- probe iteration vs final pass;
- work kind.

Avoid retaining an unbounded event log in normal production. Aggregate by compact keys and keep detailed trace opt-in.

## Loop metrics

Record at minimum:

- solver invocation;
- normal probe rounds;
- exhaustion probe;
- final pass;
- convergence reason;
- work units per probe;
- nested loop solver entries per outer probe;
- CFG block transfers/requeues after opt.semantic.cfg-worklist-loop-fixed-point-analysis.

## Grant metrics

Record:

- requested finite grant;
- grant key/site;
- extent;
- requested amount;
- accepted local allowance;
- duplicate/idempotent grant ignored;
- hard capacity remaining.

## Exhaustion report

An instrumented report should be able to render:

~~~text
query: CallableBody(scanner.scan(_,_))
terminal: BudgetExceeded(Steps, limit=..., used=...)
last work: RelationStep
last source: scanner.telos:...
loop: outer args loop, probe 3
work breakdown:
  CallableTransfer ...
  RelationStep ...
  InferenceConstraint ...
  CoverageUsefulness ...
flow structural:
  bindings visited ...
finite grants:
  ...
top source regions:
  ...
~~~

Numbers above are intentionally omitted; the implementation must produce measured values.

## Low-overhead counters

Always-on/perf-observability mode should expose aggregate counters without source maps:

- root hard units;
- query units;
- work units by kind;
- budget exhaustions by dimension;
- query scopes created;
- loop probe count;
- finite grants applied/deduplicated.

## Source anchors

- `types/outcome.rs`
- `checker/context.rs::CheckerControl`
- `checker/loop_analysis.rs`
- `checker/body.rs`
- `checker/inference.rs`
- `types/relation.rs`
- `types/projection.rs`
- `generic_evidence.rs`
- `checker/coverage/*`
- `checker/gadt_proof.rs`
- `types/row_solver.rs`
- `checker/flow/state.rs`
- `telos-observability/src/metric.rs`
- `telos-observability/src/query.rs`

## Required first evidence

Run the unsplit scanner and answer:

1. how many outer loop probes?
2. how many nested short/rest loop solver entries?
3. work units by category?
4. top charged source regions?
5. relation work inside flow join reconciliation?
6. any fresh query scopes/root escapes?
7. exact terminal report before DB normalization?

Until this evidence exists, do not claim one subalgorithm is the dominant cost.

## Acceptance

- The same compiler/source revision produces deterministic structural counts.
- The exact low-level budget report survives.
- Trace data is bounded/opt-in.
- Instrumentation reuses existing observability plumbing.
- Scanner root cause can be ranked quantitatively.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [opt.compile.qualification-baseline](../open/opt.compile.qualification-baseline.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.

## Plan ownership

[Plan](../../plans/optimization/semantic/analysis-budget/README.md) · [Ticket register](../../plans/optimization/semantic/analysis-budget/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
