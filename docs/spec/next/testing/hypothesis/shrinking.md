# Structural spans, complexity, and generalized shrinking

Status: **candidate library specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Existing foundation

The current package contains:

```telos
data Span(
  start: Int,
  end: Int,
  depth: Int,
)
```

as unused scaffolding and an `ExampleComplexity(choiceCount, magnitude)`
lexicographic order.

The target design activates and extends these ideas rather than discarding
them.

## 2. Span representation

Spans use half-open choice intervals:

```text
[start, end)
```

and a depth/preorder encoding sufficient to recover nesting.

A future compatible extension may add a kind/role field:

```telos
data SpanKind {
  Argument,
  Product,
  Component,
  Sum,
  VariantPayload,
  Collection,
  Element,
  RecursiveNode,
  Primitive,
}
```

The implementation may store kind/role in a parallel compact array instead of
changing the source `Span` data immediately.

## 3. Span invariants

For one `Example`:

- `0 <= start <= end <= choices.size`;
- spans are emitted in deterministic preorder;
- intervals are either disjoint siblings or properly nested;
- depth changes consistently with containment;
- a child interval lies within its parent;
- zero-length spans are permitted for structural values that consume no
  primitive choice;
- a strategy replay produces the same span topology for the same compatible
  decision trace and strategy fingerprint.

## 4. Pass pipeline

The current `IntegerShrinkPass` becomes one pass in a deterministic pipeline:

```text
StructuralDeletionPass
BranchSimplificationPass
NumericPass
BooleanPass
BytesPass
TextPass
CollectionPass
UserHintPass
```

## 5. Structural deletion

Deletion is structure-aware.

A shrinker does not delete arbitrary tape cells. It asks the strategy/span
model for a legal rewrite of controlling decisions plus the removed child span.

This prevents incompatible choices from sliding into different requests.

## 6. Complexity

The existing "choice count, then magnitude" ordering remains a useful prefix.

The mature deterministic key may be:

```text
1. structural node count
2. primitive choice count
3. aggregate branch/collection complexity
4. primitive shrink magnitude
```

The exact encoding must be total enough for deterministic comparison and
well-founded for accepted transitions.

## 7. Same-failure relation

A candidate is accepted only when replay:

1. is compatible;
2. re-executes the property successfully as a test invocation;
3. produces the required same `FailureOrigin`;
4. has strictly smaller complexity.

## 8. Restart behavior

After an accepted candidate the engine may restart higher-priority passes.
Structural deletion often unlocks new primitive simplifications.

## 9. Verification

At the final minimum, the engine performs configured verification replays.

A candidate that does not reproduce consistently becomes `Flaky`, preserving
the current kernel's verification principle.
