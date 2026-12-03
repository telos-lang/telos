# SCO-007 — Make substitution/materialization relevance-aware and memoized

Priority: **P1**  
State: **OPEN / source-confirmed**  
Parent: OPT-006  
Primary sources: `telos-semantic/src/types/substitution.rs`, related instantiation/projection materialization code  
Depends on: SCO-014; benefits from SCO-008.

## Problem

Structural substitution/materialization frequently traverses canonical type trees and reconstructs child arrays using `collect::<Vec<_>>()` / `into_boxed_slice()` even when:
- the substitution domain does not occur in the subtree;
- every child materializes to the same canonical ID;
- the same `(TypeId, substitution)` pair is rewritten repeatedly within one query.

With type lambdas, projections, packs, unions/intersections and associated-type-heavy code, this can become a large allocation multiplier.

## Target architecture

Introduce a query-local rewrite context:

```rust
struct SubstitutionContext {
    memo: HashMap<SubstitutionMemoKey, TypeId>,
    // reusable scratch buffers as appropriate
}

struct SubstitutionMemoKey {
    ty: TypeId,
    substitution_id: LocalSubstitutionId,
    mode: RowMaterializationMode,
}
```

The substitution identity must be immutable for the context lifetime. Do not hash a mutable map on every lookup. Give the active substitution a stable local identity/fingerprint when constructed.

## Relevance fast path

Add or derive a compact free-parameter summary for canonical types.

Possible staged approach:

### Stage 1
For common variants, directly inspect whether children contain any parameter owner/index in the substitution domain and early-return the original `TypeId`.

### Stage 2
Cache a canonical `FreeVariableSummary` per `TypeId`:

```rust
struct FreeVariableSummary {
    // compact representation chosen from measured owner/index distribution
}
```

Then:

```rust
if !summary.may_intersect(substitution.domain_summary()) {
    return ty;
}
```

A false positive is acceptable; false negative is not.

## Changed-child reconstruction

For structural variants:

1. visit children;
2. track `changed |= new_child != old_child`;
3. if no child changed and no binder metadata changed, return original `TypeId`;
4. only then allocate/rebuild and intern a new structural node.

Do not allocate the output vector before knowing it is needed where practical. For small arities, a stack/small buffer may be useful.

## Binder correctness

Type lambdas/generic binders require capture-avoidance and owner-sensitive parameter semantics. Relevance summaries must respect binder scope. A parameter shadowed/rebound inside a nested binder must not be treated as a free variable of the outer substitution.

## Projection behavior

Associated projections may normalize/materialize based on semantic authority beyond pure syntactic substitution. Separate:
- pure structural substitution memo;
- projection resolution memo keyed by the exact projection + semantic authority inputs.

Do not make an unresolved/blocked projection permanently memoized after cancellation/budget exhaustion.

## Tests

- irrelevant substitution returns identical `TypeId`;
- relevant substitution changes only affected branch;
- unchanged parent with unchanged children preserves ID;
- repeated same rewrite hits memo;
- union/intersection/tuple/callable/pack/labeled-pack/application/family variants;
- nested type lambda capture avoidance;
- associated projection with changed environment;
- row materialization modes produce distinct memo keys;
- cancellation/budget terminal is not cached as successful rewrite.

## Counters

- substitution requests;
- relevance fast-path returns;
- memo hits/misses;
- structural nodes visited;
- child arrays allocated;
- rebuilt nodes whose result interns to an existing ID;
- projection normalization requests/hits.

## Acceptance

- irrelevant substitution cost is near constant after summary lookup;
- repeated identical rewrite within one query reuses result;
- unchanged structural nodes preserve original canonical ID without rebuilding;
- canonical type semantics and binder correctness unchanged;
- allocation bytes decrease on type-lambda/pack-heavy synthetic fixture.

## Non-goals

- global permanent substitution cache;
- changing type identity semantics;
- persistence of rewrite caches across revisions.
