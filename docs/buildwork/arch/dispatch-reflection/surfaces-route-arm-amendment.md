# Proposed Amendment to `surfaces.md` — Exact Route-Arm Call Keys

**Status:** Proposed normative amendment.
**Target:** `surfaces.md`, principally the **Call keys** section and `SURF-DERIVED-ONLY` invariants.
**Depends on:** existing `Applies`, `CallKey`, `Call`, `Rekey`, route-set semantics.

## 1. Purpose

The existing call-key model correctly gives every valid instantiated call application one `CallKey<S,Sel,G,A>` and derives `Call<S>` for those keys. Typed interception additionally needs to express a stricter fact: the runtime-selected `Arm` is not merely a valid application; it denotes exactly one declared admitted route arm.

This amendment introduces compiler-derived `RouteArm<S>` evidence and narrows `Intercepted<S>` to that domain.

## 2. Replace the call-key declarations with

```telos
/// Opaque key type: one valid application of `S` at exact selector `Sel`,
/// fixed generic environment `G`, and caller/application pack `A`.
/// Well-formed only when `S |= Applies<Sel, G, A>`.
intrinsic type CallKey<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
>

/// Compiler-derived: every well-formed CallKey for S conforms.
intrinsic trait Call<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Pack: CompletePack<Type>
  type Arguments: CompletePack<Type>     // == Pack
  type Result                            // == ResultFor<S, Sel, Generics, Pack>
}

/// Compiler-derived: the key denotes exactly one declared admitted route arm
/// of S after generic instantiation. Arbitrary valid caller applications need
/// not satisfy this refinement.
intrinsic trait RouteArm<S> |= Call<S> {}

/// Compiler-derived: the exact arm may be delivered to an interception
/// handler. Exact target-effective finality may still bypass delivery.
intrinsic trait Intercepted<S> |= RouteArm<S> {}

/// Corresponding arm/application key against another surface.
intrinsic type Rekey<C, T>
```

## 3. Route-arm derivation

Add:

- **CALL-ARM-DERIVED.** `C |= RouteArm<S>` is compiler-derived only. It holds exactly when `C` is a `CallKey<S,Sel,G,Aarm>` whose `Aarm` is the exact declared argument pack of one admitted instantiated route arm of `S` at `Sel`/`G`, after exact/rest declaration resolution has produced the exact selector-specific route.
- **CALL-ARM-NO-USER-IMPL.** User code cannot implement `RouteArm<S>` directly or indirectly fabricate its evidence.
- **CALL-ARM-EXACT-SELECTOR.** A route-arm key retains the exact call selector. If the implementation came from a rest declaration, declaration rest shape remains declaration metadata and does not replace `C::Sel`.
- **CALL-ARM-ONE-ARM.** `RouteArm<S>` denotes one admitted arm, not the whole multi-arm route-set type and not a union of application packs.
- **CALL-ARM-G-FIXED.** `C::Generics` is the already-fixed generic environment for the selected arm. `RouteArm` derivation never means “infer `G` later.”
- **CALL-ARM-RESULT.** `C::Result` is the selected arm's declared/instantiated result type.

## 4. `Call` versus `RouteArm`

A well-formed caller application may be wider than one route arm:

```text
CallKey<S, Sel, G, A>
    |= Call<S>
```

without:

```text
CallKey<S, Sel, G, A>
    |= RouteArm<S>
```

For example, a union-typed caller pack may be covered by multiple arms and receive a joined `ResultFor`; the runtime-selected exact arm has its own `RouteArm` key.

This distinction is the type-level form of:

```text
Site = caller/application contract
Arm  = selected declared route-arm contract
```

## 5. `Intercepted`

Replace the existing conceptual meaning “handler-reachable call keys” with the stricter meaning:

> `Intercepted<S>` classifies exact route-arm keys that proxy synthesis may deliver to a typed handler.

Add:

- **CALL-INTERCEPTED-ARM.** `Intercepted<S> |= RouteArm<S>`.
- **CALL-INTERCEPTED-POTENTIAL.** Conformance means statically eligible for handler delivery, not that every execution reaches a handler. Target-effective finality and sacredness may bypass interception at runtime.
- **CALL-INTERCEPTED-NO-WORLD.** `Intercepted<S>` evidence is a semantic/static classification. It does not encode one `DispatchWorld`'s effective finality.

## 6. `Rekey`

`Rekey<C,T>` remains the common key transformation. Tighten arm-specific uses:

- **SURF-REKEY-ARM.** Where an operation requires arm correspondence rather than arbitrary application correspondence, its bound is `C |= RouteArm<S>` and the result must satisfy `RouteArm<T>`.
- **SURF-MAP-REKEY.** Existing map equations continue to hold for `C |= Intercepted<S>` and produce the corresponding exact mapped arm key.
- **SURF-REKEY-NO-NEW-KEY-KIND.** No separate `RouteArmKey` constructor exists; `Rekey` reduces to the corresponding `CallKey` identity.

For transformed interception the intended bound becomes:

```telos
Rekey<Arm, T> |= RouteArm<T>
```

rather than merely `Call<T>`.

## 7. Match refinement

Existing `CALL-MATCH-REFINES` continues to refine arbitrary `Call` keys. Add:

- **CALL-ARM-MATCH.** When `C |= RouteArm<S>`, matching `C::Sel` and/or `C::Arguments` refines within one exact declared arm identity; it never changes `C` into another arm of the same route set.

## 8. Derived-only rule

Amend `SURF-DERIVED-ONLY` to include `RouteArm`:

> **SURF-DERIVED-ONLY.** `Responds`, `Understands`, `Accepts`, `Applies`, `Call`, `RouteArm`, `Intercepted`, `CallShape`, `Behavioral`, and `Protocol` are compiler-derived semantic evidence. No user `impl` may establish them.

## 9. Invariants

| ID | Statement |
|---|---|
| CALL-ARM-DERIVED | `RouteArm<S>` is derived only for exact declared admitted arm keys. |
| CALL-ARM-NO-USER-IMPL | no user conformance can fabricate route-arm evidence. |
| CALL-ARM-EXACT-SELECTOR | route-arm keys retain the exact call selector even when rest-backed. |
| CALL-ARM-ONE-ARM | route-arm evidence denotes exactly one admitted arm. |
| CALL-ARM-G-FIXED | route-arm keys carry an already-fixed generic environment. |
| CALL-ARM-RESULT | a route-arm key's result is that arm's result contract. |
| CALL-INTERCEPTED-ARM | `Intercepted<S> |= RouteArm<S>`. |
| CALL-INTERCEPTED-POTENTIAL | interceptable means handler-eligible, not guaranteed delivery. |
| CALL-INTERCEPTED-NO-WORLD | `Intercepted` does not encode runtime-world finality. |
| SURF-REKEY-ARM | arm-specific rekeying preserves exact arm correspondence. |
| SURF-REKEY-NO-NEW-KEY-KIND | `CallKey` remains the only application/arm key constructor. |

## 10. Compatibility

No ordinary typed send changes meaning. Existing `CallKey` identities remain the same. This amendment adds a more precise compiler-derived classification used by interception, route reflection, and other APIs that need to prove “this key is one exact arm.”
