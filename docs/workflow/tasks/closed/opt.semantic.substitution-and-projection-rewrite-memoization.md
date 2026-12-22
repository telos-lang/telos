---
ticket_code: T0122
---

# opt.semantic.substitution-and-projection-rewrite-memoization — Make substitution and projection rewriting relevance-aware

Priority: **P1**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/types/substitution.rs`  
Prerequisite: opt.runtime.allocation-and-memory-observability. Benefits from opt.semantic.type-store-borrowed-interning.

## Verified source behavior

`TypeSubstitution::apply_with_arena` first checks only whether the substitution itself is empty, then executes:

```rust
match store.get(ty).clone() {
```

For a non-empty substitution, even a subtree containing no relevant parameter may:

- clone its full canonical `TypeData`;
- recurse through children;
- collect new Vecs/boxed slices;
- reintern/reconstruct a semantically identical node.

Verified structural branches include:

- `Applied`;
- `StaticApplication`;
- `ExactCase`;
- `Union`;
- `Intersection`;
- `Tuple`;
- `Record`;
- Surface forms;
- `Callable`;
- `Family`;
- `AssociatedProjection`;
- `TypeMemberProjection`.

## Goal

Turn substitution into a change-aware tree rewrite:

```text
irrelevant subtree -> return original TypeId
repeated same rewrite -> memo result
children unchanged -> return original TypeId
children changed -> allocate/intern only changed parent
```

## Phase A — query-local memo identity

A memo key must not hash an arbitrary substitution map on every lookup.

Give one immutable substitution instance a local identity:

```rust
struct LocalSubstitutionId(u32);

struct SubstitutionMemoKey {
    ty: TypeId,
    substitution: LocalSubstitutionId,
    mode: SubstitutionModeKey,
}
```

If one `TypeSubstitution` object is immutable during its use, the object/context itself can own the memo and omit explicit ID.

Include row/projection/materialization mode if the same TypeId can rewrite differently under mode.

## Phase B — relevance summary

A canonical type should expose whether it may contain a parameter from the substitution domain.

Safe staged design:

1. build a compact domain summary for the active substitution;
2. compute/cache a free-parameter summary per canonical TypeId;
3. if summaries cannot intersect -> return original ID.

False positives are acceptable. False negatives are correctness bugs.

Binder-aware summary rules are mandatory for type lambdas and nested binders.

## Phase C — changed-child reconstruction

For every structural branch:

1. walk child IDs;
2. rewrite;
3. track whether any child/argument changed;
4. if unchanged, return original `ty`;
5. allocate output child storage only if needed;
6. intern changed parent.

When output allocation cannot be deferred because of borrow constraints, use reusable scratch and still avoid final reconstruction when no child changed.

## Phase D — remove dispatch clone

opt.semantic.substitution-and-projection-rewrite-memoization shares the same borrowing problem as opt.semantic.borrowed-relation-views-and-scratch-elision. Do not leave `store.get(ty).clone()` as the permanent dispatcher after relevance/memo work.

Preferred design: inspect variant + compact child IDs without cloning recursive payload, release borrow, then recurse.

## Projection-specific rule

Associated/type-member projection rewriting may depend on semantic authority beyond pure syntactic parameter substitution. Keep two concepts distinct:

- structural substitution memo;
- projection normalization/resolution cache.

Do not cache a projection result that is Blocked/Cancelled/BudgetExceeded as if it were a stable substitution result.

## Free-variable summary representation

Do not immediately store an unbounded set per TypeId. Candidate hierarchy:

- no free parameters;
- one parameter/owner;
- small compact sorted IDs;
- bloom/bit summary with conservative false positives;
- shared immutable set only for large cases.

Measure actual parameter fanout.

## Tests

- empty substitution -> original ID;
- nonempty but irrelevant -> original ID without child traversal after summary warmup;
- one changed leaf -> unchanged sibling branches preserve IDs;
- repeated same rewrite -> memo hit;
- Applied/StaticApplication;
- union/intersection;
- tuple/callable;
- family;
- associated/type-member projection;
- nested binder capture avoidance;
- row materialization mode separation;
- cancellation/blocked projection not memoized as success.

## Metrics

- requests;
- memo hit/miss;
- relevance skips;
- canonical nodes visited;
- TypeData recursive clones;
- child elements copied;
- parents rebuilt;
- rebuilt parent returning an already-existing ID.

## Closure

A large tree with a nonempty but irrelevant substitution must become approximately O(summary lookup), and one-leaf rewrites must allocate only the changed path rather than all structural child arrays.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [opt.semantic.probe-local-exact-reuse](opt.semantic.probe-local-exact-reuse.md), [opt.compile.remaining-hotspots-and-deferrals](../open/opt.compile.remaining-hotspots-and-deferrals.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
