# Telos statically selected invocation authority

Source-confirmed against `feat/const-data` HEAD `89fa9338f45d`, 2026-12-08.

## Existing executable authority

Telos already projects semantic selections into executable/source-free metadata.

`chunk.rs` defines `ExecutableTraitSelectionTarget` with an exact `Callable(CallableId)` lane and `ExecutableTraitInvocationSpec` containing the selected target, requirement identity, nested requirement targets, type bindings, and optional call-environment recipe.

`modules/semantic_lowering.rs` defines `ExecutableInvocationTarget::Behavioral { lookup_owner, callable, operation, rest_mode }` for exact resolved associated behavior. `AssociatedLoweringSpec::InvokeResolvedAssociated` explicitly documents that it is a direct resolved behavioral call with no hierarchy walk or does-not-understand fallback.

`ExecutableSemanticPool` retains runtime trait invocation projections, associated targets and associated-target caches alongside the source semantic products needed for portable artifact capture.

## Current trait-selected activation

`vm/dispatch.rs::invoke_trait_selected` does not rediscover the semantic candidate set. It loads the executable invocation spec, obtains the receiver, captures the dispatch world, materializes the selected trait environment/binding, derives the invocation layout and enters the canonical binding call path.

The residual work may therefore include:

- selected witness/binding materialization;
- runtime type/conformance environment construction;
- invocation-layout handling;
- canonical activation/frame work.

Those costs are distinct from semantic target discovery.

## HOF requirement

Higher-order specialization must consume this authority where applicable rather than build another callable-resolution mechanism.

An exact target fact can potentially authorize:

```text
exact selected activation
  -> specialized worker/direct entry
```

but environment, checked-boundary, interception, current-world and closure-context requirements remain independent.

T0070 remains the canonical owner of general selected direct invocation. HOF should extend/consume its products for first-class callbacks rather than duplicate it.
