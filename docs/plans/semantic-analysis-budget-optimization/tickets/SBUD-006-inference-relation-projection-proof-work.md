# SBUD-006 — Reduce redundant inference, relation, projection and proof work under the shared budget

Priority: **P1**  
State: OPEN / measure first  
Depends on: SBUD-003  
Coordinates: OPT-006, SBUD-005

## Problem

Several expensive semantic algorithms correctly share the parent Steps budget, but their internal execution can revisit work.

### Inference

**checker/inference.rs** runs bounded fixed-point propagation. It resets the SCC-iteration counter per solve, then charges ordinary steps while traversing constraints/variables/edges. Constraint replay is legitimate when bounds change, but scanning unchanged obligations each round is avoidable.

### Relations

**types/relation.rs** charges every recursive relation step and RelationPairs. Each top-level relation has a fresh visited set. Repeated identical relations from loop probes/call inference can therefore repeat the same traversal.

### Projection and generic evidence

**types/projection.rs** and **generic_evidence.rs** charge QueryBudget while normalizing projections/refining generic terms and proving obligations. Exact repeated goals can recur across call inference, coverage/type formation and loop probes.

The ticket does not assume one of these is the dominant scanner cost; SBUD-003 must rank them first.

## Required optimization direction

### Inference worklist

Move from whole-constraint rescans toward an explicit dependency worklist:

- index constraints by variables/evidence they consume;
- enqueue only constraints affected by a changed bound/substitution;
- record progress by changed semantic state, not iteration count alone;
- deduplicate equivalent obligations while merging source/provenance support.

Retain max_scc_iterations as a local safety bound.

### Query-local relation memo

Within one immutable semantic authority scope, memo definitive relation results by exact normalized operands + relation mode + relevant hierarchy/evidence identity.

Do not cache blocked/missing results as durable negatives unless completeness of the search authority is proven.

### Projection/proof memo

Memo exact projection/conformance goals in the current proof context. Include substitution, Self/receiver specialization, trait/conformance authority and current exact evidence.

Preserve all terminal distinctions:

- proven;
- refuted/missing where semantically complete;
- ambiguous;
- blocked;
- dynamic;
- recursive;
- cancelled;
- budget exceeded;
- internal failure.

### Allocation discipline

Measure temporary constraint clones, substitution maps, proof stack/memo growth and TypeStore mutations. Failed speculative candidates must not retain large scratch structures unnecessarily.

## Files

- **telos-semantic/src/checker/inference.rs**
- **telos-semantic/src/checker/call.rs**
- **telos-semantic/src/types/relation.rs**
- **telos-semantic/src/types/projection.rs**
- **telos-semantic/src/types/specialization.rs**
- **telos-semantic/src/generic_evidence.rs**
- **telos-semantic/src/types/substitution.rs**
- **telos-observability/src/metric.rs**

## Verification matrix

Use controlled series varying:

- generic call count;
- constraints per call;
- variables per constraint graph;
- union/intersection relation branching;
- nested associated projections;
- conditional conformances;
- ambiguous/failed candidates;
- higher-kinded and row/pack parameters.

Record:

- solve calls;
- SCC rounds;
- generated versus visited constraints;
- distinct versus repeated relation pairs;
- projection calls and unique goals;
- proof attempts and memo hits;
- work units and temporary allocations.

## Acceptance

- Repeated unchanged obligations no longer dominate solver work.
- Work scales with changed constraint dependencies rather than all constraints per round.
- No semantic result, diagnostic provenance or evidence identity changes.
- BudgetExceeded remains distinct from refutation and is reproducible under tight limits.
- Improvements are demonstrated with structural counters, not only wall time.
