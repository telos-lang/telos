# Typed interception, transforming proxies and capability attenuation

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

Interception is fully typed. A proxy stub preserves the exact operation,
already-fixed route generics, initiating call-site contract and exact selected
source arm. No typed interception path erases the call to Dynamic or routes
through `doesNotUnderstand`.

This document owns:

- `Invocation` and repeatable `Proceed`;
- `Intercept<S>`;
- full uniform argument/result transformation;
- `Transformation` and `TransformSend`;
- runtime Proxy synthesis;
- `Capability.attenuate`;
- compile-time `forward`;
- mediation authority, reflection and allocation rules.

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

  const selector -> Selector { Site::Sel }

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

`Invocation.forward(to:)` is an explicit redirect to a target supplied by the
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
- `invocation.forward(to:)`;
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
application and its `intercept(around)` requirement.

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

## 6. Proxy construction

The canonical semantic constructor is:

```telos
native class Proxy {
  native Self<S, T, I>(
    of target: T,
    via interceptor: I,
  ) -> S
    where S |= Protocol,
          T <: S,
          I |= Intercept<S>
}
```

Ordinary proxy source-surface inference is deterministic:

1. an explicit `S` wins;
2. otherwise an expected result protocol may supply `S`;
3. otherwise `S` defaults to the target's viewer-relative surface at the
   creating call site.

The interceptor's `Intercept<S>` conformances never choose `S`; after `S`
is fixed they are only checked as requirements. This avoids a handler with
several conformances silently deciding the capability shape.

- **PROXY-TARGET-PROOF.** Creation proves `T <: S` under the creator's viewer.
- **PROXY-S-INFERENCE-ORDER.** Ordinary proxy inference is
  explicit S > contextual result S > target viewer-relative surface.
- **PROXY-S-NOT-FROM-HANDLER.** Interceptor conformances validate the chosen
  surface but never infer it.
- **PROXY-S-INFERENCE-VIEWER.** Inferred/default `S` is computed at the
  creating call site.
- **PROXY-RESULT-SURFACE.** The result is structural `S`, never nominal
  target `T`.
- **PROXY-NOT-TARGET-NOMINAL.** The proxy is not an instance of `T` and gains
  none of `T`'s nominal trait conformances solely because the target has them.

## 7. Stub shape

The semantic source of proxy shape is `S`, not the target's method
dictionary.

A generated proxy contains:

- one stub for each required routable exact extension entry of `S`;
- one symbolic rest-capable stub for each required routable rest entry of
  `S`;
- its own reserved root operations;
- no optional extension entry merely because the target happens to have it;
- no arbitrary selectors admitted only by an open tail.

- **PROXY-SHAPE-FROM-S.** Stub synthesis reads the promised surface `S`.
- **PROXY-STUB-PER-ENTRY.** One exact stub represents the whole route set for
  one exact selector.
- **PROXY-REST-SYMBOLIC.** One symbolic rest stub represents one rest
  declaration; it is never expanded infinitely.
- **PROXY-OPTIONAL-ABSENT.** Optional entries may be absent from the exact
  generated proxy type.
- **PROXY-OPEN-NO-EXTRA-AUTHORITY.** An open tail does not cause the generated
  proxy to copy unrelated target methods.
- **PROXY-ROOT-LOCAL.** Reserved root selectors are never stubbed.
- **PROXY-EXACT-GENERATED.** The runtime proxy type is exact/closed with respect
  to the methods actually generated.

A generated stub performs the route entry/generic/arm work defined by
[route-sets.md](route-sets.md), then constructs Site/Arm evidence and invokes
the handler.

## 8. Finality does not bypass mediation

Finality limits inheritance/replacement only.

A non-reserved final route on the target is intercepted exactly like a
non-final route.

There is no runtime branch:

```text
if target entry final:
    bypass handler
```

and no transforming-proxy construction rule that requires final routes to
remain unmapped.

- **FINAL-INHERITANCE-ONLY.** Finality has no mediation semantics.
- **PROXY-FINAL-MEDIATED.** Non-reserved final calls reach interceptors and
  transformers.
- **PROXY-NO-FINAL-WORLD-CHECK.** Existing proxies impose no special
  finality-preservation obligation on later world publication.
- **PROXY-FINAL-METADATA.** Reflection may still report that the underlying
  proxy stub or target declaration is final where ordinary reflection is
  authorized.

This makes auditing, tracing, revocation and policy interceptors complete over
the promised non-reserved surface.

## 9. Root-reserved operations

The closed reserved set is defined in [surfaces.md](surfaces.md).

Those operations act on the proxy itself.

Consequences include:

- `proxy.class` reports the generated proxy class;
- proxy equality/string/query semantics are the root proxy semantics;
- `proxy understands selector-or-pattern` observes the generated proxy
  surface through the compiler-owned predicate;
- `methodFor` returns a logical generated proxy MethodDescriptor only when the
  selector identifies one arm; multi-arm entries require argument-aware
  descriptor resolution;
- root reflection never substitutes hidden target methods.

`is` and `===` are compiler-owned operations with no surface entry and also
operate on the proxy value itself.

- **ROOT-PROXY-LOCAL.** Reserved routed operations are never forwarded.
- **PROXY-IDENTITY.** Identity tests observe the proxy, not the target.
- **PROXY-MISS-SELF.** Terminal misses report the proxy as receiver.

## 10. Misses

If an exact/rest stub exists but no route arm admits runtime arguments, route
selection raises `TypeError` before handler invocation.

If the generated proxy has no exact or rest stub for the selector, the send is
a terminal selector miss on the proxy and follows the proxy's ordinary dNU.

- **PROXY-ARM-MISS-TYPEERROR.** Route mismatch is not dNU.
- **PROXY-SELECTOR-MISS-DNU.** Missing selector is ordinary proxy dNU.
- **PROXY-NO-TARGET-MISS-FALLTHROUGH.** A missing proxy selector never attempts
  an arbitrary send to the hidden target.

## 11. Stacking

Nested proxies compose as ordinary receivers.

```telos
let inner = Proxy<Renderer>(of: renderer, via: audit)
let outer = Proxy<Renderer>(of: inner, via: timing)
```

A send flows:

```text
outer timing handler
  -> outer proceed
  -> inner audit handler
  -> inner proceed
  -> renderer
```

Each layer's proceed is a fresh live send to its own target.

- **PROXY-STACK-ORDER.** Mediation order is outermost to innermost.
- **PROXY-STACK-SURFACE.** Each layer is shaped from its own promised surface.
- **PROXY-STACK-SITE.** An inner proxy sees the call contract of the live send
  that reached it; it does not inherit hidden caller evidence from an outer
  continuation.

## 12. Uniform transforming proxies

A transforming proxy maps both argument and result types by uniform type
functions.

Let:

```text
FA: Type -> Type
FR: Type -> Type
```

For each non-reserved source arm:

```text
(P1, P2, ..., Pn) -> R
```

the exposed arm is defined as:

```text
(FA<P1>, FA<P2>, ..., FA<Pn>) -> FR<R>
```

Labels, exact selector, generic binder, generic bounds, rest topology and
setter assigned-value position are preserved.

The exposed surface is the explicit protocol-form alias from
[surfaces.md](surfaces.md):

```telos
type TransformedSurface<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> = S::MapArguments<FA>::MapResults<FR>
```

Here `S` is already a `Protocol`; it is not a behavior-bearing type whose
surface is implicitly projected. There is no arbitrary unrelated `U` and no
`Rekey`.

- **XFORM-UNIFORM.** Every routable non-reserved source arm is mapped by the
  same `FA` and `FR`.
- **XFORM-CORRESPONDENCE.** Source-to-exposed arm correspondence exists by
  construction and is retained as compiler-owned `MappedArmOf` derivation
  evidence.
- **XFORM-CORRESPONDENCE-NONSTRUCTURAL.** Source provenance is not inferred from
  structural equality of the exposed protocol. The transforming proxy retains
  the specific mapping derivation that formed its logical generated arms.
- **XFORM-NO-REKEY.** No type-level or runtime Rekey lookup exists.
- **XFORM-ROOT-STABLE.** Reserved root operations remain unchanged and local to
  the generated proxy.
- **XFORM-ADMITTED.** The mapped route sets must independently pass ordinary
  route-set formation/coherence/monotonicity/testability. A type map that
  collapses domains into ambiguity is rejected for that source surface.
- **XFORM-GENERICS.** Mapping occurs under the source generic binder; the
  binder and bounds themselves are preserved.

## 13. MapPack

Uniform argument mapping is defined over complete packs:

```telos
intrinsic type MapPack<
  P: CompletePack<Type>,
  F: Type -> Type,
>: CompletePack<Type>
```

`MapPack` applies `F` to each value-bearing positional, labeled and assigned
slot while preserving labels, order and rest-lane structure.

- **XFORM-PACK-SHAPE.** Mapping never changes selector arity/labels.
- **XFORM-PACK-REST.** Rest lanes retain their lane kind and map their element
  type uniformly.
- **XFORM-PACK-ASSIGNED.** Setter assigned-value type is mapped even though it
  is not a selector slot.

## 14. Transformation capability

Argument-transforming mediation cannot use ordinary Invocation because the
caller presents mapped arguments while the source target expects original
arguments.

The VM constructs a capability parameterized by the **selected exposed arm**.
That arm carries `MappedArmOf` evidence whose `Source` projection is the
canonical source `ArmOf<S>` from which it was formed:

```telos
primitive class Transformation<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
  Site,
  ExposedArm,
> is Object
  where Site |= CallSite<TransformedSurface<S, FA, FR>>,
        ExposedArm |= Intercepted<TransformedSurface<S, FA, FR>>,
        ExposedArm |= MappedArmOf<S, FA, FR>
{
  native arguments
    -> ExposedArm::Arguments

  const selector -> Selector { Site::Sel }

  const typeArguments
    -> PositionalPack<TypeDescriptor>
  { reifyTypes(Site::Generics) }

  native message
    -> Message<
         Site::Sel,
         Site::Arguments,
         Site::Result
       >

  native continuation
    -> Proceed<S, ExposedArm::Source>

  native proceed(
    with arguments: ExposedArm::Source::Arguments
  ) -> ExposedArm::Source::Result

  /// Explicit redirect; uses authority legitimate for this explicit target,
  /// not the proxy creator's hidden-target authority.
  native forward(
    to target: S,
    with arguments: ExposedArm::Source::Arguments
  ) -> ExposedArm::Source::Result
}
```

The mapping derivation guarantees:

```text
ExposedArm::Arguments
  == MapPack<ExposedArm::Source::Arguments, FA>

ExposedArm::Result
  == FR<ExposedArm::Source::Result>
```

There is intentionally no unconditional zero-argument `proceed()`: the
exposed caller arguments have type `ExposedArm::Arguments`, not the source
arm's argument pack.

For the identity argument map `Same<T> = T`, the mapped and source packs are
equal, so a handler can simply write:

```telos
transformation.proceed(
  with: transformation.arguments
)
```

- **XFORM-ARGUMENTS-EXPOSED.** `Transformation.arguments` is the selected
  exposed arm's mapped caller pack.
- **XFORM-ARM-EXPOSED.** `ExposedArm` is actual selected-arm evidence from the
  admitted transformed route set.
- **XFORM-SOURCE-ARM.** `ExposedArm::Source` is declared-arm evidence for the
  source arm retained by the mapping derivation; it does not claim that source
  dispatch already selected that arm.
- **XFORM-PROCEED-SOURCE.** Target continuation accepts the source
  `ExposedArm::Source::Arguments` pack.
- **XFORM-NO-SOURCE-PRESELECT.** The runtime never attempts source-arm selection
  using mapped caller values before lowering.
- **XFORM-NO-IMPLICIT-DECODE.** The runtime does not dynamically coerce mapped
  arguments into source arguments.
- **XFORM-SITE-EXPOSED.** Site belongs to the exposed transformed surface.
- **XFORM-SAME-OPERATION.** Site, ExposedArm and ExposedArm::Source share exact
  selector and fixed `G`; exposed/source argument and result contracts differ
  only according to the declared maps.

## 15. Typed argument-lowering helper

A general transformer often needs a uniform value-level operation corresponding
to `FA`.

The standard helper capability is:

```telos
trait LowerArguments<FA: Type -> Type> {
  lower<T>(_ value: FA<T>) -> T
}
```

Transformation supplies an intrinsic typed pack helper:

```telos
impl Transformation<...> {
  native lowered<M>(
    using mapper: M
  ) -> ExposedArm::Source::Arguments
    where M |= LowerArguments<FA>
}
```

`lowered(using:)` applies the generic `lower<T>` to every mapped slot while
preserving pack labels/order. It is a typed pack traversal; it never builds a
Dynamic pack.

Examples include:

```text
FA<T> = () -> T     lower by forcing
FA<T> = Json<T>     lower by typed decode
FA<T> = Box<T>      lower by typed unboxing
```

This helper is optional. A selector-refined transformer may instead construct
`ExposedArm::Source::Arguments` directly.

- **XFORM-LOWER-TYPED.** Generic lowering is parameterized by the original slot
  type `T`.
- **XFORM-LOWER-NO-DYNAMIC.** Slotwise lowering does not cross an erased
  dispatch boundary.
- **XFORM-LOWER-OPTIONAL.** TransformSend does not require a universal lower
  operation if the transformer never proceeds or performs selector-specific
  reconstruction.

An analogous user/library generic lift operation may be used for `FR`; the
core does not require it because a handler can construct any ordinary typed
`ExposedArm::Result` value.

## 16. TransformSend

```telos
trait TransformSend<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> {
  transformSend<Site, ExposedArm>(
    around transformation:
      Transformation<S, FA, FR, Site, ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, FA, FR>>,
          ExposedArm |= Intercepted<TransformedSurface<S, FA, FR>>,
          ExposedArm |= MappedArmOf<S, FA, FR>
}
```

The handler returns the selected **exposed** arm result. The source result
remains available as `ExposedArm::Source::Result`, and mapping provenance
guarantees `ExposedArm::Result == FR<ExposedArm::Source::Result>`.

For a proven exposed Site, mapped route monotonicity/admission guarantees:

```text
ExposedArm::Result <: Site::Result
```

where that relationship follows directly from selection in the admitted
transformed route set, not from a source preselection or Rekey theorem.

For a checked exposed Site, the outer checked boundary validates the returned
value against `Site::Result`.

- **XFORM-PARAMETRIC.** Generic ExposedArm typing plus compiler-derived
  `MappedArmOf` provenance prevents unchecked fabrication of either the mapped
  result contract or its source correspondence.
- **XFORM-PROVEN-RESULT.** Proven caller sites rely on admitted transformed
  route monotonicity.
- **XFORM-CHECKED-RESULT.** Checked caller sites retain the outer result check.
- **XFORM-NO-ERASURE.** Transformation never needs a Dynamic Message or
  untyped pack to relate source and exposed arms.

## 17. Transforming proxy construction

```telos
native class Proxy {
  native Self.transforming<
    S,
    T,
    FA: Type -> Type,
    FR: Type -> Type,
    X,
  >(
    of target: T,
    via transformer: X,
  ) -> TransformedSurface<S, FA, FR>
    where S |= Protocol,
          T <: S,
          X |= TransformSend<S, FA, FR>
}
```

The compiler elaborates construction in a fixed order:

1. fix source surface `S`:
   - explicit `S` if supplied;
   - otherwise the target's viewer-relative surface at the creating call site;
2. prove `T <: S`;
3. fix `FA` and `FR`:
   - explicit map arguments win;
   - otherwise inspect visible applicable `TransformSend<S,FA,FR>`
     conformances of `X`;
   - exactly one `(FA,FR)` pair permits inference;
   - zero is a missing-conformance error;
   - more than one is an ambiguity requiring explicit map arguments;
4. form `TransformedSurface<S,FA,FR>`;
5. independently admit every transformed route set;
6. prove the exact chosen `X |= TransformSend<S,FA,FR>` conformance;
7. if a contextual expected result exists, validate the completed transformed
   surface against it;
8. synthesize one physical entry trampoline per exposed route entry plus
   logical generated arms, retaining compiler-owned `MappedArmOf`
   correspondence to source declared arms.

The expected transformed result does **not** solve for `S`, `FA` or `FR`
through inverse row unification, and runtime transformer behavior never
participates in map inference.

- **XFORM-CONSTRUCTION-TYPED.** Transforming proxies can be created only from
  typed/proven source sites.
- **XFORM-S-INFERENCE-ORDER.** Transforming source `S` is explicit or defaults
  to the target viewer-relative surface; contextual transformed result types do
  not reverse-infer source S.
- **XFORM-MAP-INFERENCE.** `FA`/`FR` inference is explicit maps first,
  otherwise exactly one visible applicable `TransformSend<S,FA,FR>`
  conformance.
- **XFORM-MAP-AMBIGUOUS.** Multiple applicable map pairs require explicit
  `FA`/`FR`; the expected transformed result never disambiguates them.
- **XFORM-NO-INVERSE-INFERENCE.** No inverse unification of mapped protocol rows
  is part of elaboration.
- **XFORM-SURFACE-DERIVED.** Exposed surface is derived from source + maps, not
  an independently asserted `U`.
- **XFORM-SHAPE-EXPOSED.** Generated caller-facing stubs have the transformed
  callable contracts.
- **XFORM-SOURCE-TARGET.** Proceed/forward target the source surface `S`.

### Examples

Result-only mapping:

```telos
type Same<T> = T
type Attempted<T> = Result<T, AnyError>

data Catching()

impl<S> TransformSend<S, Same, Attempted> for Catching {
  transformSend<Site, ExposedArm>(
    around t: Transformation<S, Same, Attempted, Site, ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Attempted>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Attempted>>,
          ExposedArm |= MappedArmOf<S, Same, Attempted>
  {
    || {
      t.proceed(with: t.arguments)
    }.attempt()
  }
}
```

Argument and result mapping:

```telos
type Lazy<T> = () -> T
type AsyncResult<T> = Task<T>

data LazyAsync()

impl LowerArguments<Lazy> for LazyAsync {
  lower<T>(_ thunk: () -> T) -> T { thunk() }
}

impl<S> TransformSend<S, Lazy, AsyncResult> for LazyAsync {
  transformSend<Site, ExposedArm>(
    around t: Transformation<S, Lazy, AsyncResult, Site, ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Lazy, AsyncResult>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Lazy, AsyncResult>>,
          ExposedArm |= MappedArmOf<S, Lazy, AsyncResult>
  {
    let args = t.lowered(using: self)
    Task.start(|| { t.proceed(with: args) })
  }
}
```

The examples are illustrative source sketches; the semantic contracts are the
rules above.

## 18. Live transformer delivery

Transforming proxy creation proves
`X |= TransformSend<S,FA,FR>`.

Delivery follows the same live proven trait-send rule as ordinary Intercept:

- retain conformance application + requirement identity;
- bind ground Site/ExposedArm and its compiler-owned source provenance;
- dispatch the requirement live in the current handler world;
- never search a same-named selector as fallback.

- **XFORM-HANDLER-PROVEN.** Creation proves the exact TransformSend application.
- **XFORM-HANDLER-LIVE.** Each delivery is a live proven requirement send.
- **XFORM-NO-TEXT-FALLBACK.** No selector-text compatibility path exists.

## 19. Capability attenuation

Attenuation uses the same generated-proxy model with direct forwarding instead
of a handler.

```telos
native class Capability {
  native Self.attenuate<S, T>(
    _ value: T
  ) -> S::Closed
    where S |= Protocol,
          T <: S
}
```

Creation is typed. Attenuation surface inference is deterministic:

1. explicit `S` wins;
2. otherwise an expected result of the directly recoverable form `S::Closed`
   may supply `S`;
3. otherwise `S` defaults to the target's viewer-relative surface at the
   creator and is then closed.

The target is proven to satisfy the chosen `S` under the creator's viewer.

The generated exact proxy exposes:

```text
reserved root base
+
required routable entries of S::Closed
```

Nothing else.

Each extension stub performs a live ordinary target send under captured creator
authority.

- **CAP-SURFACE-EXPLICIT.** Attenuation is parameterized by explicit/inferred
  surface `S`, never by Universe's lexical `T::Surface`.
- **CAP-S-INFERENCE-ORDER.** Attenuation inference is explicit S > directly
  recoverable contextual closed S > target viewer-relative surface.
- **CAP-CLOSED.** The returned extension surface is closed.
- **CAP-FORWARD-ONLY.** Capability stubs have no interceptor.
- **CAP-NO-EXTRA.** Optional/open-tail/hidden target selectors are not copied
  merely because the target provides them.
- **CAP-ROOT-LOCAL.** Reserved root operations act on the capability object.
- **CAP-DYNAMIC-CONFINED.** A Dynamic/Message send to an omitted selector
  reaches the capability's terminal miss; it never reaches the hidden target.
- **CAP-REFLECTION-CONFINED.** Reflection observes only the generated capability
  type/stubs and cannot recover omitted target authority.
- **CAP-FINAL-NO-HOLE.** Final target members do not bypass attenuation because
  an omitted selector has no stub at all.

Static narrowing such as a readonly protocol view is API typing.
`Capability.attenuate` is runtime authority confinement.

## 20. Creator authority

Dispatch capability authority is normative in [authority.md](authority.md).

Proxy/attenuation creation captures immutable creator provenance only for hidden
target operations represented by generated stubs. `Proceed` may use that
authority for the hidden original target. Explicit `forward(to:)` redirects
are intentionally different: they use authority legitimate for the supplied
target and never borrow hidden-target creator authority.

- **PROXY-AUTHORITY.** The creating call site's viewer is the authority source
  for hidden target operations represented by the generated capability.
- **PROXY-AUTHORITY-S.** Captured authority is bounded by generated stubs.
- **PROXY-AUTHORITY-NO-EXPAND.** Possession cannot widen that authority.
- **PROXY-AUTHORITY-EXPLICIT-DELEGATION.** Passing an authority-bearing proxy
  intentionally delegates its generated operation capability.
- **PROXY-AUTHORITY-NO-FRAME-CONVENTION.** Authority is explicit semantic
  provenance, never accidental stack depth.
- **PROXY-AUTHORITY-REFLECTION.** Reflection cannot extract the provenance token.
- **PROXY-FORWARD-NO-CREATOR-AUTHORITY.** Explicit redirect does not spend
  creator authority on an arbitrary target.

Capability escape diagnostics are tooling policy; safety comes from controlled
acquisition and immutable provenance.

## 21. Reflection and generated type identity

A proxy has an exact generated runtime type.

`TypeDescriptor.of(proxy)` reports that generated type, not the hidden target
type and not merely static `S`.

Generated type identity is keyed by the **semantic synthesis recipe**, not by
per-instance hidden state.

The synthesis key includes the inputs that change generated callable shape or
source-arm provenance:

- generation mode (intercepting proxy, transforming proxy, attenuation, or
  corresponding generated-forward kind);
- normalized exposed protocol/stub surface;
- source protocol when distinct from the exposed surface;
- canonical `FA`/`FR` recipes for transforming proxies;
- symbolic rest topology and any semantic generated-stub ABI/version required
  to interpret the shape.

It excludes per-instance facts:

- target object identity;
- interceptor/transformer object identity;
- creator authority token or viewer identity;
- bound target allocation;
- dispatch-world identity when the normalized synthesis recipe is portable and
  WORLD-PROOF-STABLE permits reuse;
- target nominal identity when it contributes no semantic difference beyond
  the proven source/exposed surfaces.

Equivalent synthesis recipes may therefore share one generated runtime type
while storing different targets, handlers and authority provenance in separate
instances.

- **PROXY-GENERATED-SEMANTIC-KEY.** Generated type identity is canonical
  synthesis-recipe identity, not allocation identity.
- **PROXY-GENERATED-NO-AUTHORITY-KEY.** Creator authority/provenance is
  per-instance state and never distinguishes generated types.
- **PROXY-GENERATED-XFORM-KEY.** Transforming proxy identity includes canonical
  source surface and `FA`/`FR` recipes so equal-looking exposed rows cannot
  erase different source continuation provenance.
- **PROXY-GENERATED-NO-WORLD-ID.** Process-local DispatchWorld identity is not
  portable generated-type identity; world-sensitive caches remain guarded
  separately.

Each exposed route arm has one logical generated Method with implementation
kind `ProxyStub` (or the corresponding forward-stub kind). Several logical
generated Methods may share one physical entry trampoline; the trampoline
itself has no Method identity. Reflection exposes the logical arms and their
safe callable contracts.

- **PROXY-REFLECT-EXACT.** Runtime type reflection observes the generated proxy
  type.
- **PROXY-REFLECT-STUBS.** Method/family reflection observes generated stubs.
- **PROXY-REFLECT-NO-UNWRAP.** No ordinary reflected field/method exposes hidden
  target, interceptor, transformer, authority token or continuation state.
- **INT-REIFIED.** Ground `S`, Site and Arm inside a handler have total type
  descriptors according to the reified-type specification.
- **XFORM-REIFIED.** Ground `FA`/`FR` applications and mapped packs needed by
  an active Transformation are reifiable through the canonical intensional
  recipes in [type-map-recipes.md](type-map-recipes.md).

## 22. World semantics

A proxy's exposed generated shape is fixed at creation.

Each handler delivery is live.
Each proceed/forward target send is live.
Each direct attenuation forward is live.

Therefore:

```text
proxy shape: frozen
handler implementation: live
target implementation: live
```

subject to [worlds.md](worlds.md), especially `WORLD-PROOF-STABLE`.

- **PROXY-WORLD-SHAPE.** Later worlds cannot add/remove exposed selectors from
  an existing proxy.
- **PROXY-WORLD-HANDLER.** Handler requirement sends capture their current world.
- **PROXY-WORLD-TARGET.** Proceed/forward/direct capability stubs capture the
  target-send world at each send boundary.
- **PROXY-WORLD-PROOF.** Any newer world observed by handler or target sends
  must preserve the persistent target/conformance/surface proofs captured by
  the existing proxy.
- **PROXY-WORLD-CACHE.** Generated-type and dispatch caches include/guard every
  world-sensitive input required by the semantics.
- **PROXY-WORLD-NO-FINALITY-OBLIGATION.** No special publication rule exists for
  target finality because finality does not bypass mediation.

## 23. Compile-time forward

Compile-time delegation:

```telos
class LoggingRenderer {
  private let target: Renderer
  forward Renderer to target
}
```

For `forward S to member`:

1. `member` has a type whose surface is a subtype of `S`;
2. for each required routable extension entry of `S` not declared by the
   forwarding class, the compiler emits a real proven-send method;
3. symbolic rest requirements emit symbolic/generic forwarding stubs rather
   than infinite expansion;
4. optional entries are forwarded only when the member proves them required;
5. reserved root selectors are never generated;
6. direct class declarations win over forwarded entries;
7. conflicting forward sources for one selector are a compile error unless the
   class declares the selector itself.

- **FORWARD-PROVEN.** Generated forwarding bodies are proven sends, never
  Dynamic reflection.
- **FORWARD-ROOT-LOCAL.** Reserved root operations stay on the forwarding object.
- **FORWARD-ROUTE.** Multi-arm forwarding uses ordinary route-set semantics.
- **FORWARD-FINAL.** A forward may target a final implementation; finality does
  not prevent mediation/delegation.
- **FORWARD-SURFACE.** The forwarding class surface includes its declared plus
  successfully forwarded entries.

## 24. Physical representation and allocation

Invocation, Proceed and Transformation have logical Object/Function semantics.
Physical allocation is an optimization concern.

- **INT-ARGUMENT-VIEW.** Already-evaluated arguments may be exposed through a
  non-owning VM view of the active call window when lifetime is proven safe.
- **INT-MESSAGE-LAZY.** `message` materializes Message data only if evaluated.
  Reading `selector` or `typeArguments` does not force Message allocation.
- **INT-NONESCAPE-VIRTUAL.** Proven nonescaping mediation capabilities may
  remain frame-local/virtual.
- **INT-ESCAPE-PROMOTE.** Escape, storage or observable identity promotes the
  required state to GC-traced storage.
- **INT-PROCEED-REPEATABLE-REP.** Representation optimization never turns
  Proceed into a one-shot continuation.
- **INT-GC-REENTRY-ROOT.** Runtime-native state remains rooted across guest
  re-entry until ordinary GC roots own it.
- **INT-NO-DEAD-STACK-REF.** Promoted capabilities never retain invalid raw
  stack pointers/indices.

A no-op nonescaping interceptor may execute without allocating Pack, Message,
Invocation or Proceed objects. This is an optimization, not a semantic
requirement.

## 25. Soundness summary

### Plain interception

For a proven Site:

```text
Arm selected under S
Arm::Result <: Site::Result
handler returns Arm::Result
caller receives Site::Result safely
```

For a checked Site:

```text
handler returns Arm::Result
outer boundary checks returned value against Site::Result
```

### Proceed/forward

Replacement arguments have `Arm::Arguments`.
A live target send may choose a more-specific arm whose result is a subtype of
`Arm::Result`.

### Transformation

For source declared arm `A: P -> R`, the mapped exposed arm `E` is formed
with retained provenance `E::Source = A` and contract:

```text
E.Arguments = MapPack<P,FA>
E.Result    = FR<R>
```

The exposed route kernel selects `E`; the runtime does not claim that `A`
was selected using mapped arguments. The handler receives exactly
`E::Arguments`, can proceed only with the proven source
`A::Arguments == P`, and returns exactly `E::Result`. The mapped route set
has independently passed route admission.

### Attenuation

The generated capability simply has no extension stub outside `S::Closed`.
Neither Dynamic sending nor reflection creates a missing stub or exposes the
target.

## Invariants

| ID | Statement |
|---|---|
| PROXY-SURFACE-EXPLICIT | S is the single promised/proved/stubbed surface |
| PROXY-S-INFERENCE-ORDER | ordinary proxy S inference is explicit > contextual > target viewer surface |
| INT-SITE-ARM | Site and selected Arm share exact selector and fixed G |
| INT-PROVEN-SITE-RESULT | proven sites receive Arm::Result <: Site::Result |
| INT-CHECKED-SITE-RESULT | checked sites retain an outer result check |
| INT-MESSAGE-CALLER | Invocation.message preserves caller A/R |
| INT-PROCEED-REPEATABLE | Proceed is a repeatable escapable live-send capability |
| INT-TARGET-RESELECTS | proceed/forward may reselect a more-specific target arm |
| PROXY-HANDLER-LIVE | handler delivery is a live proven trait send |
| PROXY-NO-TEXT-FALLBACK | handler identity is never rediscovered by selector text |
| PROXY-SHAPE-FROM-S | generated stubs are derived from S, not target dictionaries |
| PROXY-ROOT-LOCAL | reserved root selectors act on the proxy |
| PROXY-FINAL-MEDIATED | final non-reserved behavior is mediated normally |
| XFORM-UNIFORM | FA/FR uniformly derive exposed arms |
| XFORM-MAP-INFERENCE | maps infer only from a unique visible TransformSend conformance |
| XFORM-NO-INVERSE-INFERENCE | expected transformed results never inverse-solve S/FA/FR |
| XFORM-ARM-EXPOSED | transformation carries selected exposed-arm evidence |
| XFORM-SOURCE-ARM | mapped provenance retains the corresponding source ArmOf<S> without claiming source selection |
| XFORM-NO-REKEY | no Rekey operator or arm search exists |
| XFORM-ADMITTED | transformed route sets independently pass ordinary admission |
| XFORM-PROCEED-SOURCE | transformation continuation consumes source declared-arm arguments |
| CAP-CLOSED | attenuation exposes only closed S extension authority |
| CAP-DYNAMIC-CONFINED | omitted selectors cannot reach the hidden target |
| PROXY-AUTHORITY | stubs carry creator authority bounded by S for hidden target operations |
| PROXY-FORWARD-NO-CREATOR-AUTHORITY | explicit redirect never borrows hidden-target creator authority |
| PROXY-AUTHORITY-NO-FRAME-CONVENTION | authority is explicit semantic evidence, not stack-depth policy |
| PROXY-REFLECT-NO-UNWRAP | ordinary reflection never reveals hidden mediation state |
| PROXY-GENERATED-SEMANTIC-KEY | generated types are keyed by semantic synthesis recipes |
| PROXY-GENERATED-NO-AUTHORITY-KEY | per-instance authority never affects generated type identity |
| PROXY-WORLD-SHAPE | proxy shape is frozen while handler/target sends remain live |
| PROXY-WORLD-PROOF | newer observed worlds preserve captured persistent proofs |
| INT-MESSAGE-LAZY | Message materialization is lazy |
| INT-ESCAPE-PROMOTE | escaping capabilities promote to safe traced storage |
