# HOF comparative synthesis — Flambda, Rust, MLton, Telos

Checkpoint 2026-12-08. No production architecture ratified.

| System | Target knowledge | Environment model | Higher-order execution | Fusion model | Key Telos lesson |
|---|---|---|---|---|---|
| OCaml Flambda | closure approximations / exact closure identity | closure groups, explicit captures, unboxing | direct application + specialization | not primary subject | exact target and environment availability are separate |
| Rust | concrete closure types / monomorphized instances | typed closure aggregate, minimal captures | static direct calls or dynamic Fn trait calls | lazy consumer propagation through fold/try_fold | fusion and devirtualization are independent |
| MLton | whole-program finite lambda-set propagation | generated environment tuples | generated sum-tag case + direct first-order calls | not collection-specific | finite target sets can be made first-order without a generic closure-call ABI |
| Telos current | semantic CallableId selections plus dynamic callable representations | shared upvalue cells + block/frame/context/evidence state | selected invocation and generic block activation coexist | lazy `Iter` adapters already compose source traversal | consume existing target authority; optimize lazy Iter separately from eager collection semantics |

## Emerging architecture

The evidence favors a layered design rather than one monolithic HOF pass:

```text
semantic/executable callable authority
          |
          v
target fact: exact / finite / unknown
          |
          +--> selected direct invocation
          +--> finite-target dispatch specialization
          +--> dynamic fallback
          |
capture + environment + escape facts
          |
          +--> materialized block/closure
          +--> explicit captures
          +--> virtual/scalarized captures (IASR)
          |
lazy Iter contract
          |
          +--> adapter/callback elimination
          +--> source-specific traversal kernel
          |
eager collections
          |
          +--> separate deforestation legality analysis
```

## Major correction from the initial roadmap

A dedicated collection-pipeline IR should not be presumed.

Telos already has an explicit lazy state-machine abstraction in `Iter`, closely matching the semantic role Rust's Iterator layer provides. The first fusion design should investigate specialization/lowering of this existing abstraction.

An explicit pipeline/stream IR remains a later option if generalized specialization cannot remove enough protocol/state overhead or if eager deforestation requires a different representation.

## MLton boundary

MLton's finite target analysis is highly relevant, but the compiler is whole-program and ClosureConvert runs after Monomorphise. Telos must add open-world `Unknown`, bounded target sets, portable summaries and conservative fallback.

## Next evidence gates

1. finish exact Telos callable/closure/source-free fact audit;
2. quantify current lazy iterator and callback costs;
3. study GHC fold/build and stream fusion as alternatives for eager deforestation and stronger stream lowering;
4. define bounded M4 fact domains only after those results.
