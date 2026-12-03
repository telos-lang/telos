# SCO-003 — Add query-local relation memoization with explicit in-progress state

Priority: **P0**  
State: **OPEN / source-confirmed**  
Parent: OPT-006  
Primary source: `telos-semantic/src/types/relation.rs`  
Dependencies: SCO-014. Integrates strongly with SCO-001 and SCO-004.

## Problem

Top-level subtype/relation checks currently allocate a fresh cycle-tracking `HashSet`. The set prevents recursive loops while a pair is active, but the pair is removed after the recursive branch completes. Therefore it is **cycle detection, not result memoization**.

Repeated structural judgments inside one checker query may recompute the same pair many times, especially with:

- unions/intersections;
- callable variance;
- tuple/pack comparisons;
- generic applications;
- projections;
- inference bound reconciliation;
- repeated candidate/proof checks.

Inference can multiply this cost because many constraints request semantically identical relations.

## Recommended design

Introduce a reusable relation execution context:

```rust
struct RelationContext {
    memo: HashMap<RelationKey, RelationMemo>,
    // reusable scratch owned by SCO-004 may live here
}

#[derive(Hash, Eq, PartialEq)]
struct RelationKey {
    sub: TypeId,
    sup: TypeId,
    mode: RelationModeKey,
}

enum RelationMemo {
    InProgress,
    Proven,
    Refuted(RelationFailureCompact),
    StableBlocked(BlockReason),
}
```

The exact relation-mode key must capture every semantic input that changes the meaning of the relation. If current relation APIs include flags/modes beyond subtype direction, include them explicitly.

## Scope

Start **query-local**:

- one callable-body checker query;
- one inference session;
- one conformance/proof provider where repeated relation work is known.

Do not immediately make this a `SemanticDb` product or session-global cache. Query-local scope gives simple invalidation: all memo entries die when the semantic query finishes.

## Evaluation algorithm

```text
request key
  -> memo Proven/Refuted/StableBlocked => reuse
  -> memo InProgress => recursive fixpoint handling
  -> absent:
       insert InProgress
       compute
       if definitive -> replace with final memo
       if operational terminal -> remove key
       return
```

### Outcomes that must not be persisted in the memo

- cancellation;
- query budget exhaustion;
- transient provider failure;
- any result whose validity depends on mutable solver facts not included in the key.

If relations involving unresolved inference variables currently pass through this engine, either:
1. keep those calls outside completed-result memoization; or
2. include a stable inference variable version/epoch in the key.

Prefer memoizing canonical `TypeId` judgments first.

## Failure representation

Do not store a large diagnostic tree per memo entry unless required. Use a compact refutation reason sufficient to reconstruct or return the semantic result. If callers need source-specific diagnostics, memoize the relation truth/failure class and attach caller context separately.

## Hierarchy/conformance authority

The relation engine observes hierarchy and potentially other semantic authority. Query-local scope assumes those inputs are immutable for the duration of the query. Document/assert this. If a later session-global cache is proposed, its key must include hierarchy/conformance epochs/fingerprints.

## API direction

Prefer:

```rust
impl RelationContext {
    fn check_subtype(
        &mut self,
        store: &mut TypeStore,
        hierarchy: &Hierarchy,
        sub: TypeId,
        sup: TypeId,
        budget: &mut QueryBudget,
        cancel: &CancellationToken,
    ) -> RelationOutcome
}
```

Callers that perform many relations should retain one context rather than calling a stateless helper that allocates a new set.

Keep compatibility wrappers temporarily:

```rust
pub fn is_subtype(...) -> bool {
    let mut cx = RelationContext::new();
    cx.is_subtype(...)
}
```

Then migrate hot callers.

## Integration with inference

SCO-001's inference session should own one `RelationContext` for canonical bound checks. This is a high-value integration because repeated reconciliation currently invokes fresh subtype checks.

Do not cache outcomes involving a candidate bound until all semantically relevant canonical operands are stable.

## Counters

Add:

- relation requests;
- memo hits;
- memo misses;
- in-progress recursive hits;
- proven inserts;
- refuted inserts;
- stable-blocked inserts;
- memo peak entries;
- operational outcomes not cached.

## Tests

- same pair requested twice -> provider/recursive steps execute once;
- repeated refuted pair -> refutation reused;
- recursive type pair -> `InProgress` preserves existing fixpoint behavior;
- cancelled first request -> second request computes normally;
- budget-exceeded request -> no reusable entry remains;
- union/intersection DAG with repeated shared subpair -> memo hit observed;
- inference bound reconciliation reuses repeated canonical pair;
- no behavior difference in diagnostic/proof result.

## Acceptance

- current recursion protection remains correct;
- completed canonical relation pairs are reused within the intended scope;
- repeated pair stress fixture shows relation steps scale with unique pair/mode count, not total duplicate requests;
- no cancellation/budget result is cached;
- memo lifetime is bounded to the checker/query unless separately justified;
- all existing relation/inference/conformance tests pass.

## Non-goals

- cross-process relation cache;
- revision-global hierarchy cache;
- changing subtype semantics;
- eliminating TypeData clones/scratch allocation (SCO-004).
