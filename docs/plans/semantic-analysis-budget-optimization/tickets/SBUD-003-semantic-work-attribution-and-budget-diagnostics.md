# SBUD-003 — Add semantic work attribution and actionable budget diagnostics

Priority: **P0 measurement**  
State: OPEN  
Depends on: SBUD-001  
Coordinates: OPT-010

## Problem

A Steps exhaustion currently answers only “some charged semantic work reached the shared ceiling.” It does not answer which operations consumed the allowance.

The existing observability substrate already records useful aggregate counters:

- TypeRelationSubtypeChecks
- TypeRelationAssignabilityChecks
- TypeRelationSteps
- TypeNormalizationCalls
- GenericInferenceSessions
- GenericInferenceConstraintsGenerated
- GenericInferenceSolveCalls
- GenericInferenceConstraintsVisited
- QueryBudgetExhaustions

What is missing is one attributable ledger that ties the actual QueryBudget charges to a callable, source region and semantic phase.

## Required implementation

### SemanticWorkKind

Replace or supplement untyped charge_step calls with a stable category. Initial categories should include:

- CallableStatementTransfer
- LoopProbeTransfer
- InferenceConstraintVisit
- InferenceVariableOrBoundVisit
- RelationStep
- ProjectionNormalization
- GenericConformanceProof
- CoverageUsefulnessState
- CoverageInhabitationNode
- GadtProofStep
- RowSolverStep
- StaticSemanticSpecialization
- ResidualSemanticConstruction
- Other/Legacy

Do not introduce relative weights yet. One existing charge remains one unit. The first goal is attribution, not a tuned cost model.

### Scope stack

CheckerControl/resource control should optionally track:

- QueryKey/callable,
- source range,
- current loop range and probe iteration,
- expression/call site where available,
- semantic phase/work kind.

Keep detailed attribution disabled or sampled in normal release operation if necessary. Aggregate counters must remain low-overhead.

### Exhaustion report

The replay/debug trace should include:

~~~text
query/callable
budget kind + exact limit/used
last charged work kind
last source range
work totals by kind
loop probe counts and work
top charged source regions
~~~

Do not make this verbose structure part of stable user-facing semantic product fingerprints.

## Instrumentation anchors

- **types/outcome.rs::QueryBudget::charge_step**
- **checker/context.rs::CheckerControl::charge_step**
- **checker/body.rs** top-level statement charging
- **checker/loop_analysis.rs** probe rounds/convergence
- **checker/inference.rs** constraints/rounds
- **types/relation.rs** relation recursion
- **types/projection.rs**
- **generic_evidence.rs**
- **checker/coverage/usefulness.rs**
- **checker/coverage/inhabitation.rs**
- **checker/gadt_proof.rs**
- **types/row_solver.rs**
- **telos-observability/src/metric.rs**
- **telos-observability/src/query.rs**

## Metrics required

At minimum record:

- loop solver invocations;
- probe iterations and exhausted-convergence count;
- work units per probe/final pass;
- relation steps;
- inference constraints visited and solve rounds;
- projection normalization steps/calls;
- conformance proof attempts;
- coverage witness states and inhabitation nodes;
- GADT/row work;
- flow joins/widens/fixpoint-key constructions from SBUD-008;
- total work units per callable query.

## Acceptance evidence

Run the original monolithic scanner under an instrumented build and produce a report that answers:

1. how many loop probes ran for the outer loop;
2. how many times each nested loop was analyzed;
3. which work category consumed the largest share;
4. which source regions consumed the largest share;
5. whether the budget failure happened in relation, inference, coverage, projection or another operation.

The report must be deterministic for structural counts on the same source and compiler revision.

## Non-goals

- No new independent telemetry framework.
- No weighted scoring until measured distributions exist.
- No budget increase justified solely by new observability.
