# Transforming proxies

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

This document owns uniform argument/result mapping, MapPack, Transformation,
LowerArguments, TransformSend, deterministic source/map inference and live
transformer delivery. Canonical type-map identity is specified by
[type-map-recipes.md](type-map-recipes.md); generated proxy shape/type identity
by [proxies.md](proxies.md).

## 1. Uniform transforming proxies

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

## 2. MapPack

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

## 3. Transformation capability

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

## 4. Typed argument-lowering helper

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
- **XFORM-LOWER-SLOT-ONLY.** `LowerArguments<FA>` receives only the mapped
  value and original slot type `T`. It is deliberately unaware of selector,
  label, position, Site or Arm identity.
- **XFORM-LOWER-PACK-SHAPE.** `Transformation.lowered(using:)` owns traversal
  of the complete pack and preserves labels/order/rest-lane shape; the mapper
  does not reconstruct pack metadata.
- **XFORM-LOWER-NO-LOWERPACK.** Core dispatch defines no generalized
  selector/label-aware `LowerPack` protocol. A future richer adapter is a
  separate capability and does not change this helper.

An analogous user/library generic lift operation may be used for `FR`; the
core does not require it because a handler can construct any ordinary typed
`ExposedArm::Result` value.

## 5. TransformSend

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

## 6. Transforming proxy construction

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
          X |= TransformSend<S, FA, FR>,
          TransformedSurface<S, FA, FR> |= Protocol
}
```

The last premise is the admission obligation of XFORM-ADMISSION-*. It is an
ordinary `where` obligation: discharged by the step-5 computation when ground,
by an in-scope premise when symbolic, or by XFORM-ADMISSION-TRIVIAL.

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

### Admission of symbolic transformed surfaces

Step 5 of elaboration is a ground computation over concrete route sets. It
cannot be performed when `S`, `FA` or `FR` is still a type parameter at the
construction site, so a generic construction needs an explicit premise.

`TransformedSurface<S, FA, FR> |= Protocol` holds exactly when every mapped
route set of the transformed surface passes ordinary admission
(XFORM-ADMITTED). It is never assumed from `S |= Protocol` alone.

```telos
fn wrap<S, X>(_ target: S, via transformer: X)
  -> TransformedSurface<S, Same, Attempted>
  where S |= Protocol,
        X |= TransformSend<S, Same, Attempted>,
        TransformedSurface<S, Same, Attempted> |= Protocol
{
  Proxy.transforming<S, S, Same, Attempted, X>(of: target, via: transformer)
}
```

- **XFORM-ADMISSION-GROUND.** When every input of the transformed surface is
  ground at the construction site, step 5 is computed there.
- **XFORM-ADMISSION-PREMISE.** When any input is symbolic, construction is
  accepted only if `TransformedSurface<S, FA, FR> |= Protocol` is in scope as a
  `where` premise (or follows from XFORM-ADMISSION-TRIVIAL). Each ground
  instantiation discharges the premise by the step-5 computation; failure is a
  compile error at the instantiating site, or a load failure before world
  publication for instantiations first formed at artifact admission. Runtime
  synthesis never admits a mapped surface that elaboration did not prove.
- **XFORM-ADMISSION-TRIVIAL.** If `FA` is an identity recipe (TMAP-IDENTITY) and
  `FR` is a ground recipe that is covariant by TMAP-VARIANCE, the transformed
  surface is admitted for every admitted `S`: argument domains, overlaps,
  meets, rest lanes and testability are unchanged; covariance of `FR`
  preserves ROUTE-MONOTONE and keeps every meet-arm result below the meet of
  the mapped results (`FR<Rm> <: FR<R1> & FR<R2>` when `Rm <: R1 & R2`).
  Result reification at checked sites needs `FR`'s captures reifiable, which
  TMAP-GROUND-CAPTURES already requires at construction. No premise is
  required in that case. A symbolic `FR` never qualifies.
- **XFORM-COND-PRESERVED.** A conditional source arm (COND-ENTRY) maps to a
  conditional exposed arm with the same guard and target; `FA` and `FR`
  rewrite only its pack and result. The exposed arm is present exactly when
  the source arm is (COND-DYNAMIC), and step 5 admits the mapped route set as
  route-sets.md requires for conditional arms. Mapping never turns a
  conditional arm into an unconditional one.
- **XFORM-FORMATION.** A ground `TransformedSurface` whose mapped route sets fail
  admission is an ill-formed type wherever it is written. A symbolic occurrence
  is well-formed, but sends whose receiver surface is that symbolic transformed
  surface require the admission premise.

Argument maps are where admission most often fails. A covariant argument map
such as `Lazy<T> = () -> T` turns two arms over disjoint classes into arms
whose applied domains overlap at `() -> Never`; ROUTE-APPLIED-MEET then requires
a meet arm that the source surface does not contain, so the mapped set is
rejected. The `LazyAsync` conformance below is valid for every `S`, but a
transforming proxy built from it is admitted only for surfaces whose
same-selector arms stay coherent under `Lazy`.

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

## 7. Live transformer delivery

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

## 8. Reification and generated identity

Ground `FA`/`FR` and mapped applications use the canonical intensional
recipes of [type-map-recipes.md](type-map-recipes.md). Mapping provenance
retains `MappedArmOf` source correspondence even when the exposed Protocol is
structurally equal to another independently derived row.

Transforming generated type identity is specified by [proxies.md](proxies.md);
source/map provenance is part of the semantic synthesis recipe.

## 9. Authority, worlds and soundness

Proceed and explicit redirect authority are governed by
[authority.md](authority.md). Live transformer/target sends obey
[worlds.md](worlds.md). The cross-layer transformation proof is consolidated in
[soundness.md](soundness.md).
