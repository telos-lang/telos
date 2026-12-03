# SCO-001 — Replace inference full-scan fixed point with a dirty-constraint worklist

Priority: **P0**  
State: **OPEN / source-confirmed**  
Parent: `OPT-006 — compiler inference and proof work`  
Primary source: `telos-semantic/src/checker/inference.rs`  
Depends on: SCO-014 instrumentation. Closely coordinated with SCO-002 and SCO-003.

## Problem

The current inference solver is bounded and correct-oriented, but its convergence strategy repeatedly traverses broad solver state. In the fixed-point loop, the implementation clones `self.constraints`, iterates every constraint, clones `var_terms`, materializes representative vectors, clones lower/upper-bound vectors, performs reconciliation, and repeats until no progress is observed.

That means a local change to one inference variable can cause work proportional to the entire local constraint set on each solver round.

The session already maintains `variable_constraint_indices: HashMap<InferVarId, Vec<u32>>`, which is almost the watcher graph required for an event-driven solver. The top recommendation is therefore to preserve the existing inference semantics and change scheduling, not redesign inference rules.

## Current cost model

Let:

- `C` = number of constraints;
- `V` = number of inference variables;
- `R` = fixed-point rounds;
- `S` = total relation/substitution work triggered by evaluated constraints.

The current scheduling overhead trends toward:

```text
O(R * (C + V)) + S
```

with additional allocation from cloning vectors/maps/bounds each round.

The target is closer to:

```text
O(initial constraints + actual dirty re-evaluations) + S
```

## Required design

Introduce a stable `ConstraintId` (a dense integer index into the existing constraint arena) and a work queue:

```rust
struct InferenceSession {
    constraints: Vec<InferenceConstraint>,
    watchers: Vec<SmallVec<[ConstraintId; 4]>>, // or equivalent indexed structure
    dirty: VecDeque<ConstraintId>,
    queued_epoch: Vec<u32>,
    current_epoch: u32,
    ...
}
```

Exact container choice should follow measured cardinality; `Vec<Vec<_>>` is acceptable initially if avoiding a new dependency is preferable.

### Scheduling rules

1. Every newly created constraint is initially queued exactly once.
2. Every solver mutation that can change a constraint's solvability must identify the affected variable(s) and enqueue their watchers.
3. A constraint already queued must not be duplicated in the queue.
4. A constraint may be re-evaluated after a relevant variable version changes.
5. The fixed point is reached when the queue is empty, not when a complete pass reports `changed == false`.
6. Existing cancellation and query-budget checks remain active.
7. Existing SCC/recursive inference rules remain semantically authoritative; the worklist is only scheduling.

## Mutation-to-wakeup audit

Before implementation, enumerate every inference mutation in `inference.rs` and classify its watcher impact. At minimum inspect:

- variable alias / representative union;
- canonical type substitution assignment;
- static value substitution assignment;
- lower-bound insertion;
- upper-bound insertion;
- structural `InferenceTerm` assignment/change;
- row/pack/type-level side constraints;
- creation of new subtype edges;
- any normalization that changes representative ownership;
- propagation of a resolved value into dependent constraints.

For each mutation, define one helper that both mutates state and schedules affected work. Avoid direct field mutation outside those helpers once the worklist lands.

Example shape:

```rust
fn add_lower_bound(&mut self, var: InferVarId, ty: TypeId) -> bool {
    let rep = self.find_var(var);
    if self.vars[rep.index()].lower_bounds.contains(&ty) {
        return false;
    }
    self.vars[rep.index()].lower_bounds.push(ty);
    self.mark_var_changed(rep);
    true
}
```

## Constraint versioning

Do not blindly re-evaluate a queued constraint if none of its observed variable versions changed since its last evaluation. Optional second step after correctness:

```rust
struct ConstraintRuntime {
    last_observed_version: u64,
}
```

A cheaper first implementation can rely on de-duplicated queueing and measure whether version skipping is necessary.

## Budget semantics

Current step budgets protect against pathological inference. Preserve bounded behavior but charge for **actual work**:

- constraint evaluation;
- expensive relation invocation;
- expansion/materialization operations as currently defined.

Do not preserve an artificial “round” budget if rounds cease to exist. If tests assert iteration counts, migrate them to explicit evaluation/requeue counters while preserving the intended maximum-work protection.

## Implementation sequence

1. Add counters in SCO-014: constraints generated/evaluated/requeued/max queue.
2. Introduce `ConstraintId` helpers without changing behavior.
3. Build watcher lists from the same dependency discovery currently used by `variable_constraint_indices`.
4. Add queue and enqueue every constraint at solver start.
5. Route mutation sites through `mark_var_changed`.
6. Run both the old full-scan solver and new worklist under test-only differential mode on a focused fixture set if practical.
7. Remove the round clone/scan loop after semantic equivalence is established.
8. Delete redundant clone-only scheduling code.
9. Re-evaluate whether `variable_constraint_indices` can be replaced by the new indexed watcher structure.

## Correctness risks

### Missed wake-up

The primary risk. A constraint may remain unresolved because a mutation did not enqueue its watchers. Countermeasure: mutation helpers + differential tests.

### Infinite requeue cycle

A constraint that produces no new fact must not perpetually enqueue itself. Mutation helpers should schedule only on actual state change.

### Alias merge ownership

When two representatives are unified, watchers of both sets must become reachable from the surviving representative, or both watcher lists must be scheduled immediately before consolidation.

### Diagnostic ordering

Changing evaluation order may change which equivalent diagnostic is observed first. Required result: stable semantic meaning and deterministic diagnostic ordering according to existing canonical ordering rules, not incidental queue timing.

## Tests

Add focused tests under the existing inference/checker test organization for:

- independent constraints: each evaluated once;
- dependency chain: downstream re-evaluates only after upstream resolution;
- diamond dependency: shared consumer queued once per effective change;
- alias merge: watchers of both representatives wake;
- lower/upper bound reconciliation;
- recursive/cyclic inference termination;
- cancellation while queue nonempty;
- budget exhaustion at equivalent or stricter work bound;
- diagnostic equivalence versus current behavior;
- large synthetic 10/100/1,000 constraint chain.

## Structural acceptance

After implementation:

- no `self.constraints.clone()` inside the convergence loop;
- no complete constraint scan after every local mutation;
- `constraints_evaluated` is near generated/actually affected constraints on sparse workloads;
- duplicate queue insertion is bounded/eliminated;
- all existing semantic tests pass;
- no global budget increase.

## Performance acceptance

For a synthetic sparse-change workload, demonstrate that increasing unrelated constraint count does not linearly increase re-evaluation after the local dependency chain has been established. Record before/after constraint evaluation counts and allocation bytes. Wall-time improvement is expected but structural work reduction is the primary gate.

## Non-goals

- changing type inference semantics;
- solving relation memoization (SCO-003);
- dense variable representation (SCO-002), except interfaces needed for the queue;
- parallel inference;
- globally caching inference results across semantic queries.
