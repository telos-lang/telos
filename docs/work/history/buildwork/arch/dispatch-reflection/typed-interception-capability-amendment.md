# Proposed Amendment to `typed-interception.md` — Proceed Capability and Typed Handler Algebra

**Status:** Proposed normative amendment.
**Target:** `typed-interception.md`.
**Builds on:** `surfaces-route-arm-amendment.md`, existing proxy/finality/world rules.
**Preserves:** typed interception, no erasure, caller `Site` versus selected `Arm`, live target reselection, lazy `Message`, escape promotion, creator authority.

## 1. Replace the `Invocation` / `Proceed` surface

Use:

```telos
/// Sealed capability to continue one selected source-arm contract by a new live target send.
/// Ordinary user source may consume but may not implement this trait.
intrinsic trait Proceed<S, Arm>
  where Arm |= RouteArm<S>
{
  proceed() -> Arm::Result
  proceed(with arguments: Arm::Arguments) -> Arm::Result
}

/// VM-constructed typed interception context.
native primitive class Invocation<S, Site, Arm> is Object
  where
    Site |= Call<S>,
    Arm |= Intercepted<S>
{
  /// Checked view of already-evaluated arguments at the selected arm's pack.
  native arguments -> Arm::Arguments

  const selector -> Selector { Site::Sel }
  const typeArguments -> TypeArgumentView { … }

  /// Caller-site message projection. Materialized lazily.
  native message -> Message<Site::Arguments, Site::Result>

  // Existing `forward(to:)` remains here until OPEN-FORWARD-PLACEMENT is
  // explicitly resolved; see §10.
  native forward(to target: S) -> Arm::Result
}

/// Compiler/runtime-owned conformance; not user-written in ordinary source.
impl<S, Site, Arm> Proceed<S, Arm> for Invocation<S, Site, Arm>
  where Site |= Call<S>, Arm |= Intercepted<S>
{
  native proceed() -> Arm::Result
  native proceed(with arguments: Arm::Arguments) -> Arm::Result
}
```

The implementation may expose `proceed` members intrinsically without literally materializing a source `impl`. The semantic requirement is the conformance/capability relationship. **Ordinary user source may not declare an `impl Proceed<S,Arm>`**; the compiler rejects such an implementation. `Proceed` is authority-bearing evidence, not an ordinary structurally implementable interface.

## 2. Site/Arm construction rule

Replace the old `Arm |= Call<S>` constraint with `Arm |= Intercepted<S>` and strengthen the construction rule:

- **INT-SITE-ARM.** `Invocation<S,Site,Arm>` is VM-constructible only when:
  - `Site |= Call<S>`;
  - `Arm |= Intercepted<S>`;
  - `Site::Sel == Arm::Sel`;
  - `Site::Generics == Arm::Generics`;
  - `Arm` is the exact declared route arm selected for the evaluated arguments at the proxy route entry;
  - `Arm::Result <: Site::Result`.

The relationship is compiler/runtime construction evidence, not a user-extensible trait.

## 3. Proceed semantics

Add/replace with:

- **INT-PROCEED-CAPABILITY.** `Proceed<S,Arm>` is continuation authority. Its public semantics do not require a primitive class, `Function` subclass, or separately allocated object.
- **INT-PROCEED-SEALED.** `Proceed<S,Arm>` conformance is compiler/VM-owned. Ordinary user source may quantify over and invoke it but cannot implement/fabricate it.
- **INT-PROCEED-LIVE.** Every `proceed()` / `proceed(with:)` begins a new ordinary target send.
- **INT-PROCEED-FIXED-G.** The new send preserves the already-fixed `Arm::Generics`; it does not repeat generic inference for that source call.
- **INT-PROCEED-RESELECT.** The target send resolves the target's current effective route and performs ordinary route-arm selection again. It may choose a stricter compatible target arm.
- **INT-PROCEED-WORLD.** The target send captures the latest compatible `DispatchWorld` after replacement-argument evaluation and immediately before target resolution, following the same send-boundary rule as ordinary dispatch.
- **INT-PROCEED-NO-FROZEN-WORLD.** An escaping proceed capability does not retain the interception-time world as its dispatch world.
- **INT-PROCEED-REPEATABLE.** Proceed authority may be invoked zero or more times; repeated calls may observe different later compatible worlds.
- **INT-PROCEED-NOT-METHOD.** Proceed is not exact `Method` invocation and must not directly invoke a stored `ResolvedRouteArmKey`/method body as its continuation semantics.

## 4. Replace handler traits

Proposed public names:

```telos
trait Intercept<S> {
  intercept<Site, Arm>(_ invocation: Invocation<S, Site, Arm>) -> Arm::Result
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

`Intercept<S>` preserves the exposed route. `Transform<S,T>` maps the exposed route.

Compatibility aliases, if any, are migration policy and not defined here.

## 5. Parametric handler rule

Add:

- **INT-INTERCEPT-PARAMETRIC.** `intercept<Site,Arm>` is checked once with `Site` and `Arm` abstract under the declared bounds. A handler cannot rely on an implementation being selected by the concrete runtime `Site` or `Arm` unless it performs explicit checked refinement in its body.
- **INT-INTERCEPT-NO-SECOND-DISPATCH.** Proxy delivery does not perform ordinary route selection over multiple handler arms keyed by the selected source arm.
- **INT-INTERCEPT-WITNESS.** The proxy stub invokes the exact `Intercept<S>` / `Transform<S,T>` conformance witness with explicit ground `Site`/`Arm` type arguments. It does not use Dynamic selector lookup or runtime generic inference for handler discovery.

## 6. Message and arguments

Preserve and tighten:

- **INT-ARGUMENT-VIEW.** `Invocation.arguments` is typed as `Arm::Arguments` and may be a non-allocating checked view over the already-evaluated call window.
- **INT-MESSAGE-CALLER.** `Invocation.message` remains `Message<Site::Arguments,Site::Result>`; selected-arm narrowing never rewrites caller argument/result metadata.
- **INT-MESSAGE-LAZY.** A `Message` need not exist unless `message` is evaluated.
- **INT-HANDLER-NO-MESSAGE.** The handler receives `Invocation`, not an eagerly built `Message`. Typed interception never becomes the dNU/untyped-message path.

## 7. Stacked proxy site rebasing

Add:

- **INT-SITE-REBASE.** A `proceed` or `forward` into another proxy layer is a new send. The next layer's `Site` is formed from that new send's static/typed contract, not automatically copied from the original outer `Site`.

For an outer selected arm:

```text
Site1 = CallKey<
  InnerSurface,
  OuterArm::Sel,
  OuterArm::Generics,
  OuterArm::Arguments,
>
```

where that application is well-formed against the inner exposed surface.

The original `Site0` remains observable in the outer invocation only unless explicitly propagated by user/library data.

## 8. Runtime representation

Replace any implication that logical `Proceed` semantics require a permanent standalone heap `Function` object.

Keep:

- **INT-NONESCAPE-VIRTUAL.** Proven-nonescaping invocation/proceed capability state may remain frame-local or virtual.
- **INT-ESCAPE-PROMOTE.** Escape or observable identity promotes all necessary durable state to GC-traced storage before the call frame becomes invalid.
- **INT-GC-REENTRY-ROOT.** Runtime-native state holding guest values is rooted across guest re-entry.

A no-op nonescaping interceptor may execute with zero mandatory heap allocations for argument pack, message, invocation wrapper, and proceed capability.

## 9. Finality and interception eligibility

Preserve:

- `Intercepted<S>` describes possible handler calls, not a delivery guarantee;
- exact target-effective finality is checked in the target-send world;
- final entries bypass the handler;
- sacred selectors remain unstubbed;
- a protocol view cannot erase finality.

Add:

- **INT-FINAL-EVIDENCE-SEPARATE.** World-dependent target finality is not encoded in `Intercepted<S>` conformance.

## 10. `forward(to:)` — explicit unresolved placement

Existing semantics define `forward(to:)` as an ordinary live send that may reselect a target arm and captures the world current at that call.

This amendment does **not** silently remove it.

Before final adoption choose one of:

1. keep `Invocation.forward(to:)` with the existing semantics;
2. introduce a separate forwarding capability with equivalent typed/world semantics;
3. explicitly remove it only together with a specified replacement for current use cases.

Until then the declaration above retains `forward(to:)` and all current `INT-TARGET-RESELECTS` behavior applies to it.

## 11. Revised proxy signatures

Subject to naming ratification:

```telos
native class Proxy {
  native Self.of<T, I>(_ target: T, via interceptor: I) -> T::Surface
    where I |= Intercept<T::Surface>

  native Self.transforming<T, U, X>(_ target: T, via transformer: X) -> U
    where
      U |= Protocol,
      X |= Transform<T::Surface, U>
}
```

All existing creation-time surface shape, authority, finality, exact/rest stub, and generated-type rules remain.

## 12. Revised invariants

| ID | Statement |
|---|---|
| INT-NO-ERASURE | typed interception never routes through untyped `Message`/dNU. |
| INT-SITE-ARM | invocation preserves caller `Site` and exact selected `Arm`. |
| INT-PROCEED-CAPABILITY | proceed is capability semantics, not a required concrete continuation class. |
| INT-PROCEED-SEALED | proceed authority is compiler/VM-owned and cannot be fabricated by ordinary user impls. |
| INT-PROCEED-LIVE | every proceed starts a fresh target send. |
| INT-PROCEED-FIXED-G | proceed preserves fixed `G`. |
| INT-PROCEED-RESELECT | target route selection runs again. |
| INT-PROCEED-WORLD | each proceed captures the world at its own send boundary. |
| INT-PROCEED-NO-FROZEN-WORLD | escaping proceed does not freeze interception-time behavior. |
| INT-PROCEED-REPEATABLE | proceed may be called zero or more times. |
| INT-PROCEED-NOT-METHOD | proceed is not exact method invocation. |
| INT-INTERCEPT-PARAMETRIC | one generic handler covers every admissible `Site`/`Arm`. |
| INT-INTERCEPT-NO-SECOND-DISPATCH | handler delivery adds no second arm-selection dimension. |
| INT-INTERCEPT-WITNESS | delivery uses exact trait-conformance evidence. |
| INT-SITE-REBASE | each middleware-layer send forms its own `Site`. |
| INT-ARGUMENT-VIEW | selected arguments need not materialize a pack. |
| INT-MESSAGE-CALLER | message metadata remains caller-site typed. |
| INT-MESSAGE-LAZY | message materialization occurs only on demand. |
| INT-FINAL-EVIDENCE-SEPARATE | finality remains a target-world fact outside `Intercepted`. |
| INT-INVOCATION-OPAQUE | target/interceptor/continuation captures remain unreflectable. |
