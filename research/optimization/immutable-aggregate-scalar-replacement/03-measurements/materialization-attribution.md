# Materialization attribution model

This document specializes the existing T0019 plan for IASR research. T0019 remains the implementation owner.

## Three-layer ledger

### A. Planner outcome

For each source candidate:
- identity: callable/body owner + source range + BindingId when available;
- shape: kind, exact constructor/variant identity where legal, leaf count;
- use summary;
- decision: Virtualize or Materialize(reason).

This answers why a construction never entered virtual form.

### B. Compiler materialization frontier

For each virtual product reconstructed:
- virtual value/root identity;
- value version where mutable/alias work exists;
- source range of the consumer;
- cause;
- source product origin;
- emitted callable/prototype and instruction index.

This answers where virtualization ended.

### C. Runtime cost

For each executable site or the closest available grouping:
- ConstructData executions;
- DataObject allocations;
- descriptor identity/count;
- represented initialization/read path executions;
- component projections;
- scratch reserve/release;
- call/frame activations;
- GC activity.

This answers which static boundaries matter dynamically.

## Reconciliation laws

For ordinary positive-arity Data over a measured execution, DataObject allocations attributable to ConstructData should not exceed successful relevant construction executions; descriptor/runtime helper allocations must remain separately classified. Represented builds may begin ConstructData and fail/raise before DataObject allocation, so equality is not a universal invariant.

A rematerialization site can execute zero, one or many times. A planner rejection can emit multiple canonical construction sites through duplicated/cold lowering. Correlation must therefore be many-to-many where compilation structure requires it, not forced into a one-record-per-source-site fiction.

## First canonical reports

Produce:
1. static decision histogram by MaterializationReason and product kind;
2. top rematerialization sites by dynamic executions;
3. top runtime Data descriptors by allocation count;
4. product projection and scratch traffic per benchmark iteration;
5. call/frame counts around product-heavy regions;
6. GC objects/time attributable at workload level.

Then derive a queue decision: aliases, mutable locals, CFG joins, call boundaries, nested materialization or physical slot traffic. Do not rank future tickets from static rejection counts alone.

## Existing counter caveat

As of this audit, ProductCounters.construct_data/load_singleton/data_object_alloc are declared but not incremented. HeapCounters.data_allocations and data_descriptor_counts are live. Any report must state which authority supplied each number.

## Precondition: make rejection causes truthful

Before emitting a planner histogram, change the diagnostic/reporting model conceptually from:

    Option<VirtualShapePlan>

to a typed observation equivalent to:

    ShapeBuildOutcome::Virtual(VirtualShapePlan)
    ShapeBuildOutcome::NotApplicable
    ShapeBuildOutcome::Rejected(ShapeBuildReason)

This research does not prescribe the production type name.

The reason must be captured where information is lost: nullary-immediate, leaf budget, recursion budget/partial flattening, dynamic expansion, missing lowering evidence, unsupported variant witness environment, and unsupported construction form. CandidateBinding can then distinguish “no product candidate” from “product candidate rejected for X.”

Do not reuse MaterializationReason for every shape-build failure if that mixes planner legality, profitability and runtime materialization frontier causes. Reports should present those dimensions separately.

Also count skipped product constructions whose binding pattern never becomes CandidateBinding, and ephemeral direct constructor projections, otherwise the static denominator is incomplete.

## Exact current rematerialization frontier

Live LANG005 has only two direct external call sites of emit_virtual_materialization:

1. whole read of a transparent active virtual local in Expr::Var lowering;
2. projection of a nested virtual subshape where the requested path denotes the subproduct itself rather than a scalar leaf.

Recursive calls inside emit_virtual_materialization reconstruct nested components and are implementation detail of one frontier event, not independent source causes.

This matters for attribution. A call argument, call receiver, return expression, collection insertion, equality operation, etc. can all reach the same whole-local-read lowering and currently lose the consumer reason before codegen. T0019 should not label every such event merely WholeRead if the purpose is to choose the next optimization.

### Refine use context before reporting

The planner currently distinguishes only Value, DataProjection, AssignmentTarget and MatchScrutinee. For diagnostic builds, refine Value uses enough to identify at least:

- ReturnValue;
- CallReceiver;
- CallArgument;
- CallableCapture/reference receiver;
- Store/collection/index operand where distinguishable;
- StructuralObservation;
- GenericWholeValue.

The production optimizer does not need every distinction in its legality enum. A diagnostic use-kind can remain zero-cost-off.

### Instrumentation insertion points

Compile-time:
- ProductPlanner::build_virtual_shape: typed shape-build outcome at the failure site;
- ProductPlanner::finish_plan: one final binding decision record;
- ephemeral_projections insertion: explicit ephemeral candidate/accept record;
- emit_virtual_projection: nested-subshape materialization frontier;
- Expr::Var active virtual whole read: consumer-aware materialization frontier;
- emit_virtual_materialization: one emitted construction record, carrying the already-selected cause rather than inventing one recursively.

Runtime:
- Bytecode::ConstructData dispatch: increment ProductCounters.construct_data and optionally diagnostic site key (prototype/chunk identity + ip + construction index);
- LoadDataSingleton dispatch if required for denominator separation;
- Heap::insert(Object::Data): retain guest Data allocation authority;
- DataObject Box creation and ProductWords::Heap creation: targeted secondary host-allocation counters.

The runtime report must keep “ConstructData began”, “represented initialization completed”, and “DataObject allocated” separate because initialize may raise before allocation.
