# Prototype specification — same-package callable-value target propagation

State: research prototype design only. No production implementation has been authorized or performed.

## Objective

Prove the minimum analysis extension needed for a block literal passed through a higher-order parameter to remain identifiable at a later callable-value invocation.

Canonical fixture:

```telos
fn apply100(_ f: (Int) -> Int) -> Int {
  ...
  acc = acc + f.call(i)
}

apply100(|x| { x + 1 })
```

The target result is not closure elimination yet. The target is a sound target-flow product.

## Existing machinery to reuse

The advisory subsystem already supplies:

- canonical ValueShape joins;
- bounded Union with cap 8;
- binding facts;
- call-argument -> CallableParameterId contributions;
- iterative interprocedural parameter seeding;
- deterministic fingerprints;
- explicit budgets and BudgetExceeded fallback.

Therefore do not build a second dataflow solver.

## Missing identity

CallableId cannot represent arbitrary nested block literals without violating its dispatch-entry identity contract.

Same-package analysis should add a block-site target identity that is snapshot-local and anchored by the block expression's SourceSiteId/SourceSiteRef.

Conceptually only:

```text
CallableValueTarget =
    Declared(CallableId)
  | BlockSite(SourceSiteRef)
```

The exact type/location remains open. It may be encoded as a ValueShape variant or as a dedicated HOF projection around ValueShape. SourceSiteId alone must not escape its snapshot.

## Missing producer

Advisory Expr::Block currently returns Unknown.

Prototype producer:

1. analyze block body as today;
2. acquire the unique block expression SourceSiteId;
3. emit an exact local block-target fact;
4. retain all existing type/capture checking unchanged.

No formal type evidence is changed.

## Existing propagation that should work unchanged

Once the block fact is non-Unknown:

- let-binding propagation stores it;
- argument analysis records it as an interprocedural parameter contribution;
- parameter contribution joins retain one target or bounded alternatives;
- callee parameter seed exposes it at Var reads.

A two-branch caller should therefore produce a finite two-block union at the callee parameter, subject to the existing union cap.

## Missing consumer: callable-value invocation

Expr::MethodCall currently sends the receiver shape through ordinary method resolution. resolve_callable_for_shape understands Instance/ClassObject but not an underlying block target.

For selector `call(...)` on a block-target fact, HOF needs a separate observation:

```text
HigherOrderCallSite {
    site,
    target_shape: exact block / bounded union,
    arguments,
}
```

Do not pretend the nested block is an ordinary dispatch CallableId.

The ordinary Function.call semantic edge remains the correctness fallback.

## Authority

Advisory facts are non-formal. The initial prototype may use them to demonstrate propagation and candidate selection only.

Any unconditional lowering must either:
- be revalidated into a formal optimization product; or
- carry a runtime guard with generic Function.call fallback.

A same-package literal callsite may eventually admit stronger compiler authority, but that is a separate design decision.

## Required prototype cases

Positive:
- literal noncapturing block;
- block stored in immutable local;
- block passed one helper level;
- branch between two literal blocks -> finite set;
- same block through tuple field if structural advisory flow supports it.

Fallback:
- mutable reassignment to unknown callback;
- union > 8 -> Unknown;
- unresolved/dynamic source;
- budget exhaustion;
- block escape beyond analyzed scope.

## Exit criterion

The prototype succeeds when E001's callback invocation site can be shown to carry an exact block-site target, E004-style branch input carries a bounded finite set, and all unknown cases conservatively retain current Function.call behavior.
