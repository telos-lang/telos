# Higher-order callable flow analysis — Telos integration requirements

State: provisional research design, source-backed against feat/const-data HEAD 89fa9338f45d.

## Core conclusion

Telos does not need a second whole-program flow solver to obtain the first useful higher-order target facts.

The existing advisory subsystem already provides:

- per-expression and per-binding facts;
- bounded canonical unions;
- interprocedural parameter contributions;
- convergence over callable summaries;
- explicit analysis budgets;
- conservative Unknown fallback;
- source-site publication.

The missing HOF work is concentrated at two edges:

1. produce an exact identity fact for block literals;
2. consume that identity when a callable value is invoked through `call(...)`.

## Block-site producer

`AdvisoryExpressionContext` already carries:

```rust
source_site_for_range: Fn(SourceRange) -> Option<SourceSiteId>
```

Advisory workspace construction builds this resolver from the callable's canonical expression-site attachment. It groups sites by exact SourceRange and returns a SourceSiteId only when exactly one candidate exists.

Therefore same-snapshot block identity can fail closed without new source-index machinery.

Candidate local analysis representation:

```text
BlockSite(SourceSiteId)
```

or an equivalent wrapper carrying snapshot authority.

Do not encode it as CallableId or CallableLocalId.

### Producer behavior

For `Expr::Block(block)`:

1. analyze the body exactly as today;
2. resolve the block expression's canonical source site;
3. if one unambiguous site exists, publish an exact local block-target shape;
4. otherwise publish Unknown.

No formal type result or capture semantics change.

## Existing propagation

Once a non-Unknown target fact is emitted, existing machinery already:

- stores it in local binding facts;
- records it for resolved call arguments;
- turns argument facts into `CallableParameterId` contributions;
- joins contributions deterministically;
- seeds callee parameter bindings;
- reruns advisory callables to convergence.

A branch between two block targets should therefore converge to a bounded two-target union without a new solver.

## Higher-order invocation consumer

Current `Expr::MethodCall` resolution treats `f.call(...)` as ordinary method dispatch. `resolve_callable_for_shape` understands ordinary receiver instance/class shapes, not a block-site target.

HOF needs an explicit callable-value invocation observation:

```text
HigherOrderInvocation {
    call_site,
    target_shape,
    argument_facts,
}
```

For an exact block site this identifies one candidate callback body. For a bounded union it identifies a small candidate set. Unknown remains ordinary Function.call.

This observation is an optimization input, not a replacement for formal Function call semantics.

## Authority rule

Advisory facts are explicitly non-formal.

An exact local block-site fact can nominate specialization because it is tied to immutable source syntax in the same snapshot. Unconditional code transformation still needs a compiler-owned HOF admission product that verifies:

- source-site snapshot/owner consistency;
- the invocation is the canonical Function call edge;
- the block body associated with the site is the expected body;
- required environment/control facts are satisfied;
- specialization budget is available.

If any check cannot be established, retain ordinary Function.call.

## Budget behavior

Reuse:
- ValueShape union cap = 8;
- advisory solver budget;
- deterministic contribution join.

Add only code-generation specialization budgets later.

No target-analysis budget miss may become a type/check failure.

## Cross-package boundary

SourceSiteId is intentionally snapshot-local and advisory products are not currently persisted.

Initial prototype should therefore be same-package only.

Cross-package block specialization requires a separate portable optimization identity/summary and should not block the local proof of concept.
