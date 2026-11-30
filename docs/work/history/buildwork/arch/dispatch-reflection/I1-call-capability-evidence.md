# I1 — Call Capability Evidence and `CallKey` Reification Foundation

**Status:** Proposed implementation specification.
**Prerequisites:** ratified definitions of `CallKey`, `Call`, and `Applies`; the current typed-route products and canonical type interning. The first three are specification concepts, not current compiler products.
**Output:** exact arm evidence and the semantic identity needed by later reflection/interception stages.

## 1. Scope

Implement:

```text
RouteArm<S> compiler-derived evidence
Intercepted<S> as a refinement of RouteArm<S>
arm-specific Rekey constraints
canonical ground CallKey descriptor support or descriptor-ready semantic form
```

Do not yet migrate proxy runtime behavior or `MethodTable` APIs.

## 2. Semantic representation

The semantic layer must be able to answer for a ground/canonical call key:

```text
is valid Call<S>?
is exact declared RouteArm<S>?
is potentially Intercepted<S>?
what stable DeclaredRouteArmId, if exact arm?
what ResolvedRouteArmKey applies after exact/rest selector specialization?
```

Prefer derived evidence from canonical route application data rather than materialized trait witness objects.

### 2.1 Exact-arm test

`RouteArm<S>` holds only if the key's application pack is exactly the instantiated declared domain of one admitted arm after selector/rest specialization and generic instantiation.

It must **not** hold merely because:

- one arm happens to be selected for one runtime value;
- the caller pack is a subtype of one arm's argument domain;
- a multi-arm covered application has a singleton result after simplification;
- Dynamic data happened to narrow at runtime.

The evidence describes the key type itself.

## 3. Derived conformance plumbing

Extend the same compiler-only derivation machinery used by `Call`, `Responds`, `Understands`, `Accepts`, and `Applies`.

Required properties:

- no user `impl RouteArm<S>`;
- no user `impl Intercepted<S>`;
- no source syntax can directly construct witness values bypassing derivation;
- conformance queries participate in ordinary memoization/canonical type relation machinery;
- evidence remains stable across compatible world publication because it describes semantic surface contracts, not one executable world.

## 4. `Intercepted` derivation

Implement `Intercepted<S>` derivation to require `RouteArm<S>` first. The ratified surface model defines `Intercepted`, but the current compiler has no corresponding derived-conformance implementation to refactor.

Its predicate should be expressed in terms of static/source-surface interceptability:

```text
exact arm
AND route is potentially proxy-stubbable/handler-deliverable
AND not sacred / otherwise statically excluded
```

Do not incorporate current target-effective finality into the evidence. Finality is evaluated when the concrete target send occurs.

## 5. Rekey

Audit every `Rekey` use.

Classify it as either:

1. arbitrary application correspondence; or
2. exact arm correspondence.

For category 2, require/produce `RouteArm` evidence.

Transform mapping is category 2.

Add compile-time assertions that mapped arm keys preserve:

```text
selector
fixed generic environment
arm correspondence under MapResults / MapArguments
mapped argument/result equations
```

## 6. Call-key reification semantic form

Before the public descriptor is exposed, ensure the type system can produce canonical components for any ground call key:

```text
receiver descriptor/type id
exact selector
canonical fixed type-argument vector
instantiated argument pack descriptor(s)
result descriptor
```

The representation must not depend on a current executable `DispatchWorld` or selected method body.

## 7. Internal arm identity

If not already explicit, distinguish two internal identities:

```text
DeclaredRouteArmId
    stable identity of one canonical admitted declared arm

ResolvedRouteArmKey
    (DeclaredRouteArmId, exact selector specialization)
```

Requirements:

- `DeclaredRouteArmId` is stable within semantic/artifact reconstruction and independent of heap method addresses;
- distinct declared arms remain distinct even when they share a primitive body;
- exact declarations use their exact selector as the specialization;
- rest-backed applications form `ResolvedRouteArmKey` values without inventing infinitely many stored declaration records;
- fixed generic arguments are carried by the route instantiation/selection result, not baked into `DeclaredRouteArmId`;
- neither identity is directly user-visible.

## 8. Static checker tests

Add positive tests:

```text
exact monomorphic arm key |= Call + RouteArm
exact generic instantiated arm key |= Call + RouteArm
handler-eligible exact arm |= Intercepted
rest-backed exact selected arm |= RouteArm with exact selector preserved
mapped transformer arm Rekey |= RouteArm<T>
```

Add negative tests:

```text
multi-arm covered caller application !|= RouteArm when its pack is not exactly one arm
arbitrary CallKey cannot user-impl RouteArm
user cannot impl Intercepted
sacred/non-interceptable arm !|= Intercepted
invalid Rekey arm correspondence rejected
```

## 9. Type-equality/canonicalization tests

Verify:

- same `(S,Sel,G,A)` gives one canonical call-key type;
- alpha-equivalent generic declaration binder names do not change the instantiated call key;
- exact selector identity is preserved through rest-backed resolution;
- `RouteArm` derivation does not alter underlying call-key identity;
- `Intercepted` derivation does not alter underlying call-key identity.

## 10. No-runtime-regression gate

At the end of I1, ordinary send runtime behavior should be unchanged.

Run the existing semantic/type suites and route-set tests. If runtime changes are necessary merely to support the semantic IDs, they must be representation-only and differential against the pre-I1 branch.

## 11. Acceptance gate

I1 is complete when:

- `RouteArm` and revised `Intercepted` are derivable and unforgeable;
- every intercepted `Arm` type can be constrained as `Intercepted<S> |= RouteArm<S>`;
- arm-specific `Rekey` proofs compile;
- ground call keys have stable descriptor-ready semantic components;
- no ordinary send semantics change;
- all new negative conformance tests pass.
