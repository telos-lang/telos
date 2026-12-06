# Architecture skeleton

## Core invariant

A transparent immutable product may be represented as virtual scalar leaves while the compiler/runtime can recover its semantic type/shape and no operation requires a universal materialized `Value`.

## Authority pipeline

```text
semantic proof / exact identities
        |
        v
optimization-fact projection
        |
        +--> product planning
        +--> exact-call selection/inlining
        +--> callable-capability virtualization
        |
        v
portable executable identities/recipes
        |
        v
VM-local preparation/cache
        |
        +--> guarded fast path
        \--> canonical slow path
```

## Representation preference

1. virtual product leaves;
2. lazily cached ordinary materialization when a boundary requires it;
3. residual specialized physical representation only when fresh evidence justifies it.

## Ownership

Semantic/type layers prove legal identities/selection. Compiler optimizers consume proofs and decide profitability. Executable metadata stores portable identities/recipes. VM preparation resolves runtime-local descriptors/targets/caches. Guards protect runtime-dependent assumptions; canonical behavior is the fallback.

## To expand before Wave B

- exact `OptimizationFacts` ownership/lifetime;
- selected-activation contract;
- inline-region/product-plan interaction;
- lazy-materialization dominance/liveness;
- callable-capability escape/materialization;
- artifact/version impact matrix.
