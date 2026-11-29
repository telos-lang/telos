# Typed interception and continuations

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

This document owns plain typed interception: Invocation, Proceed, Intercept and
live handler delivery. Proxy construction/shape is specified by
[proxies.md](proxies.md); transforming mediation by
[transformers.md](transformers.md); authority by [authority.md](authority.md);
world lifetime by [worlds.md](worlds.md); physical representation by
[representation.md](representation.md).

## 1. Mediation model

A proxy is a generated object whose static promise is an explicit protocol
surface `S`.

The same `S` is:

- the result type promised to the creator;
- the surface the target is proven to satisfy;
- the source of the generated stub shape;
- the surface used in call-site/selected-arm evidence;
- the authority grant exposed by the proxy.

There is no second implicit target surface.

For an intercepting proxy:

```text
caller
  -> generated stub shaped from S
  -> source route resolution/arm selection in S
  -> typed handler
  -> optional proceed/forward
  -> live ordinary target send
```

For an attenuated proxy:

```text
caller
  -> generated stub shaped from S::Closed
  -> live ordinary target send
```

Reserved root selectors never enter either path; they execute on the generated
proxy itself.

- **PROXY-SURFACE-EXPLICIT.** The promised surface is an explicit type
  parameter `S`.
- **PROXY-ONE-SURFACE.** Static promise, stub shape and call evidence use the
  same `S`.
- **PROXY-NO-IMPLICIT-T-SURFACE.** A Universe declaration never determines the
  promise by spelling `T::Surface` in Universe's lexical viewer.

## 2. Invocation

A plain interceptor receives a VM-constructed typed capability:

```telos
primitive class Invocation<S, Site, Arm> is Object
  where Site |= CallSite<S>,
        Arm |= Intercepted<S>
{
  native arguments -> Arm::Arguments

  const selector -> Site::Sel { Site::Sel }

  const typeArguments
    -> PositionalPack<TypeDescriptor>
  { reifyTypes(Site::Generics) }

  native message
    -> Message<
         Site::Sel,
         Site::Arguments,
         Site::Result
       >

  native proceed() -> Arm::Result

  native proceed(
    with arguments: Arm::Arguments
  ) -> Arm::Result

  native continuation
    -> Proceed<S, Arm>

  /// Explicit redirect. Unlike proceed, this does not borrow the hidden
  /// target's creator authority.
  native forward(
    to target: S
  ) -> Arm::Result

  native forward(
    to target: S,
    with arguments: Arm::Arguments
  ) -> Arm::Result
}
```

The runtime may implement projection accessors intrinsically; the semantic
types above are normative.

### Construction invariants

For every Invocation:

```text
Site::Sel      == Arm::Sel
Site::Generics == Arm::Generics
Arm            is the actual source arm selected for the evaluated values
```

If `Site |= Call<S>`, additionally:

```text
Arm::Result <: Site::Result
```

If Site is a checked boundary site rather than a proven Call, that subtype
equation is not fabricated. The outer Dynamic/Message boundary checks the final
value against `Site::Result`.

- **INT-SITE-ARM.** Site and Arm represent the same exact operation and fixed
  `G`; Arm is actual selected-arm evidence.
- **INT-PROVEN-SITE-RESULT.** Proven sites receive the
  `Arm::Result <: Site::Result` guarantee.
- **INT-CHECKED-SITE-RESULT.** Checked sites retain their caller result contract
  and rely on the boundary result check.
- **INT-SELECTOR-EXACT.** Rest-backed selection never changes either key's
  exact selector.
- **INT-G-PRESERVED.** Site, Arm, Message, proceed and forward retain the same
  fixed route `G`.

### Argument views

`Invocation.arguments` is typed at the selected arm's declared pack. The
evaluated argument values are known to inhabit that pack because the route
kernel selected the arm.

The caller's own static pack remains separately observable through
`Invocation.message`.

- **INT-ARGUMENT-ARM.** `arguments` uses `Arm::Arguments`.
- **INT-MESSAGE-CALLER.** `message` uses `Site::Arguments` and
  `Site::Result`.
- **INT-NO-CALLER-REWRITE.** Runtime arm selection never rewrites caller
  Message A/R.

### Opaque capability

Invocation state includes hidden target, selected arm identity, access
provenance and continuation state.

User source cannot construct or mutate it.

- **INT-INVOCATION-OPAQUE.** Invocation is an identity-bearing capability with
  runtime-private captures.
- **INT-INTERNAL-CONSTRUCTION.** Only compiler/VM mediation paths construct
  Invocation and choose Site/Arm.
- **INT-NO-UNWRAP.** Ordinary reflection never reveals target, interceptor,
  authority token, selected implementation handle or continuation captures.

## 3. Proceed

```telos
primitive class Proceed<S, Arm> is Function
  where Arm |= ArmOf<S>
{
  native call(
    with arguments: Arm::Arguments
  ) -> Arm::Result
}
```

A Proceed is the first-class repeatable continuation for one source declared
arm contract. Plain Invocation supplies a selected `Intercepted<S>`, which is
also an `ArmOf<S>`; transforming mediation may supply the source
`ArmOf<S>` corresponding to a selected mapped exposed arm.

`Invocation.continuation` is the ordinary interception acquisition path.

Every Proceed call starts a fresh ordinary target send with:

- the same exact selector;
- the same fixed `G`;
- replacement arguments checked by the static `Arm::Arguments` type;
- creator/stub authority;
- the dispatch world current at that continuation call.

The target send may select a more-specific arm. ROUTE-MONOTONE guarantees its
result is within `Arm::Result`.

- **INT-PROCEED-REPEATABLE.** Proceed is zero-or-more-call, not one-shot.
- **INT-PROCEED-ESCAPABLE.** It may escape the handler while preserving safe
  captured state.
- **INT-PROCEED-LIVE.** Every activation starts a new live target send.
- **INT-TARGET-RESELECTS.** The target may select a more-specific arm.
- **INT-PROCEED-G.** Proceed never re-infers fixed route generics.

`Invocation.proceed()` is equivalent to calling the continuation with the
original evaluated arguments as viewed at `Arm::Arguments`.

### Explicit forwarding authority

`Invocation.forward(to: _)` is an explicit redirect to a target supplied by the
handler. It starts an ordinary live target send with the retained selector,
fixed `G` and source-arm contract, but it does **not** spend the proxy
creator's hidden-target authority on that arbitrary target.

The forwarding use must have ordinary authority for the supplied target at the
handler call site, or the supplied target must itself be an authority-bearing
capability that grants the operation. The static type `S` proves the contract;
it is not by itself an authority token.

- **INT-FORWARD-EXPLICIT-AUTHORITY.** Explicit forwarding uses authority
  legitimate for the explicit target, not creator authority captured for the
  hidden original target.
- **INT-FORWARD-NO-CONFUSED-DEPUTY.** Invocation cannot be used as a deputy to
  apply creator-private authority to an arbitrary third-party target.
- **INT-FORWARD-LIVE.** A permitted explicit forward is an ordinary fresh live
  target send.

## 4. Intercept

```telos
trait Intercept<S> {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

The trait is parametric over selected Arm.

An implementation cannot produce an arbitrary unchecked `Arm::Result`.
It must obtain/construct one through ordinary typed language operations,
including:

- `invocation.proceed()`;
- `invocation.forward(to: _)`;
- typed construction after selector/arm refinement;
- decode/type-test operations that prove the resulting type;
- any other ordinary expression whose checked type is `Arm::Result`.

- **INT-PARAMETRIC.** The generic Arm result prevents unchecked fabrication.
- **INT-NO-ERASURE.** Handler delivery carries typed Site/Arm evidence and never
  constructs an untyped dispatch Message as its invocation mechanism.
- **INT-RETURN-ARM.** Plain interceptors return the source Arm result contract.

## 5. Live proven handler delivery

Creating an intercepting proxy proves:

```text
I |= Intercept<S>
```

The resulting proxy retains semantic evidence identifying that conformance
application and its `intercept(around: _)` requirement.

That evidence is not a frozen method body.

Each intercepted send performs a **live proven send** of that exact trait
requirement to the interceptor in the current handler-dispatch world.

This gives:

- conformance identity is never rediscovered by selector text;
- generic impl applications remain distinguishable;
- legitimate subclass/behavior updates are observed by live dispatch;
- a same-named ordinary method cannot impersonate the requirement.

- **PROXY-HANDLER-PROVEN.** Proxy creation must possess valid
  `Intercept<S>` conformance evidence.
- **PROXY-HANDLER-LIVE.** Handler activation is a live proven send in the
  current world.
- **PROXY-HANDLER-REQUIREMENT.** Retained evidence names the conformance
  application and trait requirement, not a frozen executable body.
- **PROXY-NO-TEXT-FALLBACK.** Handler delivery never falls back to searching for
  a method whose selector text happens to match `intercept(around)`.
- **PROXY-HANDLER-GROUND.** Handler generic parameters Site/Arm are bound to the
  VM-created ground evidence for that call.

## Cross-authority obligations

- Proceed authority for the hidden original target is defined by
  [authority.md](authority.md).
- Every live handler/target send obeys [worlds.md](worlds.md).
- Proven versus checked caller-result safety is consolidated in
  [soundness.md](soundness.md).

The rules above are semantic capability rules and do not require heap allocation;
representation is owned by [representation.md](representation.md).
