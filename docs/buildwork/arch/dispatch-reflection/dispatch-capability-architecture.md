# Typed Dispatch Capability Architecture

**Status:** Proposed architecture specification.
**Builds on:** `surfaces.md`, `typed-dispatch.md`, `route-sets.md`, `typed-interception.md`, `reified-types.md`, `reflection-authority.md`.
**Normative ownership:** This document defines cross-spec architecture and dependency relationships. Surface-language rules remain owned by the specifications named above.

## 1. Purpose

Telos already has a sound typed-dispatch core: an exact selector, one fixed generic environment `G`, an argument pack, and a caller result contract identify an application; a route set contains the typed arms admitted by one selector entry; the effective receiver/world fixes the route set before reified argument types select an arm; typed interception distinguishes the initiating `Site` from the selected `Arm`; and `proceed`/`forward` are live sends rather than exact-method invocation.

The remaining architectural problem is that those facts are expressed with abstractions that are either too broad or too representation-specific. In particular:

- `Call<S>` currently classifies both arbitrary valid call-site keys and exact selected route-arm keys;
- `Intercepted<S>` therefore carries two distinct meanings at once;
- `Proceed` is modeled as a primitive `Function` class even though its semantics are authority/capability semantics;
- interception handlers are named through an AOP-flavored `around` operation even though the language abstraction is typed interception;
- the public model does not explicitly state how handler invocation avoids creating a second route-selection dimension.

This document introduces an explicit typed dispatch capability algebra.

## 2. Capability lattice

The capability relation is:

```text
Call<S>
  └── RouteArm<S>
        └── Intercepted<S>
```

with continuation and handler capabilities:

```text
Proceed<S, Arm>
Invocation<S, Site, Arm>  |= Proceed<S, Arm>   // compiler/runtime-owned relationship
Intercept<S>
Transform<S, T>
```

The intended meanings are:

| Form | Meaning |
|---|---|
| `Call<S>` | one valid instantiated application contract against surface `S` |
| `RouteArm<S>` | one exact declared route-arm contract of `S` |
| `Intercepted<S>` | one exact route arm that may be delivered to an interception handler |
| `Proceed<S,Arm>` | authority to start the next live target send under selected source-arm contract `Arm` |
| `Invocation<S,Site,Arm>` | typed interception context plus proceed authority |
| `Intercept<S>` | parametric, non-transforming typed handler |
| `Transform<S,T>` | parametric handler mapping source arms into target-surface arms |

## 3. `CallKey` remains the common type identity

No `RouteArmKey` type is introduced.

The existing intrinsic type remains the canonical identity:

```telos
intrinsic type CallKey<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
>
```

A well-formed key always satisfies `Call<S>`. Compiler-derived evidence may additionally prove:

```text
CallKey<...> |= RouteArm<S>
```

when the key denotes exactly one admitted declared arm, and:

```text
CallKey<...> |= Intercepted<S>
```

when that arm is statically eligible for handler delivery.

`RouteArm<S>` and `Intercepted<S>` are classifications of `CallKey`, not distinct key constructors.

### 3.1 Why this distinction matters

A call site may be wider than the runtime-selected arm. For example, a caller may hold an argument as a union or supertype while runtime selection chooses a narrower admitted route. That initiating key is a valid `Call<S>` but is not itself the declared selected arm. Conflating those facts makes `Arm` constraints weaker than their semantics require.

## 4. Proposed declarations

The normative owner is `surfaces.md`; the architectural shape is:

```telos
intrinsic trait Call<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Pack: CompletePack<Type>
  type Arguments: CompletePack<Type>
  type Result
}

/// Compiler-derived evidence that the key denotes one exact declared route arm of S.
intrinsic trait RouteArm<S> |= Call<S> {}

/// Compiler-derived evidence that an exact arm may be delivered to a handler.
intrinsic trait Intercepted<S> |= RouteArm<S> {}
```

No user `impl` is permitted for any of these compiler-derived traits.

## 5. `Site` and `Arm` are different facts

For an interception:

```text
Site = initiating caller application
Arm  = exact selected declared arm
```

They satisfy at least:

```text
Site |= Call<S>
Arm  |= Intercepted<S>

Site::Sel      == Arm::Sel
Site::Generics == Arm::Generics
Arm::Result    <: Site::Result
```

Their argument packs need not be identical.

`Site` answers what the caller was statically entitled to ask. `Arm` answers which declared route contract was selected after the runtime argument types were known.

This distinction is preserved through reflection and middleware. Runtime arm narrowing never retroactively rewrites the caller contract.

## 6. `Proceed` is authority, not representation

`Proceed` should be specified as a trait/capability:

```telos
intrinsic trait Proceed<S, Arm>
  where Arm |= RouteArm<S>
{
  proceed() -> Arm::Result
  proceed(with arguments: Arm::Arguments) -> Arm::Result
}
```

`Proceed<S,Arm>` is a **sealed intrinsic capability relation**. Ordinary source may quantify over it and invoke its members, but may not introduce an `impl Proceed<...>` or otherwise fabricate continuation authority. Only compiler/VM-owned runtime forms such as `Invocation` (or an equivalent private promoted capability) may establish the conformance.

The public semantics do not require `Proceed` to be:

- a heap allocation;
- a class instance;
- a `Function` subclass;
- a separately materialized value on every interception;
- a stored exact `ResolvedRouteArmKey` invocation handle.

A runtime may implement proceed authority as frame-local state, an embedded portion of `Invocation`, a compact promoted object after escape, or another representation preserving the rules below.

### 6.1 `Invocation` provides proceed authority

Users should retain the ergonomic operations:

```telos
inv.proceed()
inv.proceed(with: arguments)
```

Therefore `Invocation<S,Site,Arm>` provides `Proceed<S,Arm>` through compiler/runtime-owned conformance or equivalent intrinsic typing. The compiler rejects ordinary user-written `impl Proceed<S,Arm>` declarations; this is what lets a `P |= Proceed<S,Arm>` bound denote possession of real continuation authority rather than mere method-shape compatibility.

The language should not force handlers to unpack a continuation object merely to proceed.

## 7. Proceed is a fresh live send

This rule is fundamental:

```text
Method.invokeOn
    = exact captured implementation invocation

Proceed.proceed
    = new live target send
```

`proceed()` and `proceed(with:)` do not mean “invoke the route arm that was previously selected on the proxy.” They mean:

```text
selected proxy source Arm
        │
        │ supplies selector + fixed G + argument/result upper contract
        ▼
new target send
        │
        ├── evaluate replacement arguments first, when present
        ├── capture the latest compatible target DispatchWorld
        ├── resolve the target entry in that world
        ├── apply conditional behavior in that world
        ├── route-select again under the fixed G
        └── invoke the newly selected target arm
```

The target may therefore choose an arm stricter than the source proxy arm. Route monotonicity/result covariance must keep that result within `Arm::Result`.

## 8. Fixed `G`, live world

Proceed authority freezes the already-selected generic instantiation, not behavior publication.

An escaping capability retains enough information to reproduce the typed send:

```text
target or next dispatch layer
exact selector
fixed G
selected source Arm contract
creator/call authority
original arguments for proceed()
```

It does **not** permanently capture the interception-time `DispatchWorld`.

Therefore:

```text
interception in W17
    ↓
Proceed escapes
    ↓
compatible W18 published
    ↓
proceed()
    ↓
new target send captures W18
```

Repeated calls are permitted and may observe different later compatible worlds.

## 9. Proposed handler traits

The handler abstraction should use capability-oriented naming:

```telos
trait Intercept<S> {
  intercept<Site, Arm>(_ invocation: Invocation<S, Site, Arm>)
    -> Arm::Result
    where
      Site |= Call<S>,
      Arm |= Intercepted<S>
}

trait Transform<S, T> {
  intercept<Site, Arm>(_ invocation: Invocation<S, Site, Arm>)
    -> Rekey<Arm, T>::Result
    where
      Site |= Call<S>,
      Arm |= Intercepted<S>,
      Rekey<Arm, T> |= RouteArm<T>
}
```

The names express capability and semantic operation rather than implementation technique.

`Intercept<S>` preserves the exposed route. `Transform<S,T>` maps it.

## 10. Parametric universality

`Intercept<S>.intercept` is checked as one generic implementation over every handler-reachable pair satisfying its bounds.

It is not a route family whose implementation is selected again based on concrete `Site` or `Arm`.

Normative architectural invariant:

> **INTERCEPT-PARAMETRIC-UNIVERSAL.** A handler implementation is checked with `Site` and `Arm` abstract. Handler invocation does not perform a second overload-selection process on the concrete `Site` or `Arm`.

This parametricity is what prevents unchecked fabrication of an unknown `Arm::Result`.

## 11. Exact conformance-witness handler invocation

A proxy stub already has evidence:

```text
I |= Intercept<S>
```

and exact runtime type identities for `Site` and `Arm`.

Handler invocation should therefore lower through the exact conformance witness with explicit `Site`/`Arm` type arguments. It should not perform Dynamic selector lookup for `#intercept(_)`, runtime generic inference for the handler, or another route selection over interceptor overloads.

This keeps handler delivery outside ordinary route discovery while leaving handler-body sends ordinary and live.

## 12. `Invocation` remains opaque

Changing `Proceed` into a trait does not make `Invocation` structural data.

User source cannot:

- construct an `Invocation`;
- select its `Site` or `Arm`;
- unwrap its target;
- unwrap the next proxy/interceptor;
- inspect continuation captures;
- inspect the current frame/world pointer.

Conceptually:

```text
Invocation
├── public typed context
│   ├── Site
│   ├── Arm
│   ├── argument view
│   ├── selector/type-argument projections
│   └── caller-typed Message projection
│
└── private proceed authority
    ├── next target/layer
    ├── selector
    ├── fixed G
    ├── creator authority
    └── captured original-argument window
```

The runtime may physically fuse all of this.

## 13. `Invocation.message` remains caller-typed and lazy

The selected arm and caller contract deliberately expose different precision:

```text
inv.arguments : Arm::Arguments
inv.message   : Message<Site::Arguments, Site::Result>
```

The handler should receive `Invocation`, not `Message`.

Eagerly constructing a message would widen away the selected `Arm`, encourage Dynamic-style handling, and allocate unnecessarily. `message` remains a lazy compatibility/reflection projection.

## 14. Stacked proxies rebase `Site` at each new send

Given:

```telos
Proxy.of(
  Proxy.of(target, via: inner),
  via: outer,
)
```

an initial call has `Site0`. The outer handler receives `Site0` and `OuterArm`.

If the outer handler calls `proceed()`, that operation is a new send into the inner proxy. The inner site is therefore derived from the new send contract:

```text
Site1 = CallKey<
  InnerSurface,
  OuterArm::Sel,
  OuterArm::Generics,
  OuterArm::Arguments,
>
```

It is not automatically `Site0`.

The original caller site remains available only in the outer invocation unless middleware explicitly carries it as data.

## 15. Finality remains outside `Intercepted` evidence

`Intercepted<S>` means “this source arm is statically eligible to reach a handler.” It does not guarantee delivery.

At a concrete target-send world, effective finality may bypass the handler. That world-dependent fact must not be encoded into the global `Intercepted<S>` conformance.

```text
RouteArm<S>      semantic exact arm
Intercepted<S>   statically handler-eligible arm
actual delivery  world-dependent
```

## 16. Forwarding placement remains open

The existing model defines `Invocation.forward(to:)` as a fresh live target send with the same fundamental world behavior as `proceed`.

The architectural analysis does not establish whether forwarding should remain:

1. a member of `Invocation`;
2. a separate `Forward<S,Arm>` capability;
3. removed only together with an explicitly specified replacement.

Until that choice is ratified, existing `forward(to:)` semantics remain normative. No implementation in this packet may remove or reinterpret it merely because it is absent from the proposed concise API sketch.

## 17. Architecture invariants

| ID | Requirement |
|---|---|
| CALL-ARM | `RouteArm<S>` classifies exact declared-arm `CallKey`s only. |
| CALL-INTERCEPTED-ARM | `Intercepted<S> |= RouteArm<S>`. |
| CALL-ONE-KEY | `CallKey` remains the shared underlying key identity; no `RouteArmKey` is introduced. |
| INT-PROCEED-TRAIT | `Proceed<S,Arm>` is capability semantics; public meaning does not require a continuation class. |
| INT-PROCEED-ARM | `Arm |= RouteArm<S>` is required. |
| INT-PROCEED-LIVE | every proceed invocation starts a fresh target send. |
| INT-PROCEED-FIXED-G | proceed preserves the already-fixed generic environment. |
| INT-PROCEED-RESELECT | target route selection runs again and may select a stricter compatible arm. |
| INT-PROCEED-NO-WORLD-CAPTURE | escaping proceed authority does not freeze the interception-time world. |
| INT-PROCEED-REPEATABLE | proceed authority may be invoked zero or more times. |
| INT-PROCEED-OPAQUE | reflection does not expose target/capture/world internals. |
| INT-INTERCEPT-TRAIT | non-transforming typed handlers implement `Intercept<S>`. |
| INT-TRANSFORM-TRAIT | transforming handlers implement `Transform<S,T>`. |
| INT-INTERCEPT-PARAMETRIC | one generic handler implementation covers every admissible `Site`/`Arm` pair. |
| INT-INTERCEPT-WITNESS | proxy stubs invoke the exact conformance witness, not Dynamic handler lookup. |
| INT-SITE-REBASING | each new proxy-layer send forms a new `Site` from that send's contract. |
| INT-MESSAGE-CALLER | the message projection retains caller-site argument/result types. |
| INT-MESSAGE-LAZY | interception does not require eager `Message` construction. |
| INT-FINAL-OUTSIDE-EVIDENCE | target-world finality controls actual delivery without changing `Intercepted<S>` evidence. |

## 18. Normative owners and required amendments

- `surfaces.md`: `RouteArm<S>`, revised `Intercepted<S>`, `Rekey` bounds.
- `typed-interception.md`: `Proceed` trait semantics, `Invocation` relationship, `Intercept`/`Transform`, stacked-site rebasing.
- `typed-dispatch.md` / `route-sets.md`: fresh-send world capture and fixed-`G` reselection.
- `reified-types.md`: ground `CallKey` reification; no descriptor cases for capability evidence.
- `reflection-authority.md`: capability opacity and no-unwrapping guarantees.
