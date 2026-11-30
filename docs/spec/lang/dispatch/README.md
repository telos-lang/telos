# Dispatch and callable semantics

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

This directory is the single normative specification suite for typed dispatch,
route sets, callable capabilities, interception, proxies and capability
attenuation. Earlier buildwork, future-proposal and breadcrumb documents are
historical design material only. When an older document conflicts with this
suite, this suite wins.

The suite deliberately separates five questions that previous drafts mixed:

1. what operation a selector denotes;
2. what behavior a surface promises;
3. how one admitted route set selects an implementation;
4. what evidence a typed or checked call carries;
5. how first-class callable and mediation capabilities preserve that evidence.

The [current typed-dispatch implementation architecture](../../arch/typed-dispatch/README.md)
describes implemented slices and source evidence. It does not replace or
override the semantic ownership defined here.

## Documents

| Document | Owns |
|---|---|
| [selectors.md](selectors.md) | exact selector identity, selector patterns and symbolic rest declaration routes |
| [surfaces.md](surfaces.md) | structural protocol rows, viewer-relative behavioral surfaces, the reserved root base and row subtyping |
| [route-sets.md](route-sets.md) | route-set formation, inheritance, coherence, generic instantiation, static coverage and runtime least-arm selection |
| [bilateral-operators.md](bilateral-operators.md) | operator-expression candidate orchestration, orientation priority and site result preservation |
| [typed-dispatch.md](typed-dispatch.md) | call-site evidence, proven sends, Message and fixed generic state |
| [checked-boundaries.md](checked-boundaries.md) | closed catalogue of Dynamic/erased/native transitions and their runtime checks |
| [typed-callables.md](typed-callables.md) | executable callable capability typing: Method, Family, DynamicFamily, UnboundFrozenFamily/FrozenFamily, DynamicMethod, standard-library Any* erasure wrappers and static acquisition refinement |
| [associated-family.md](associated-family.md) | AssociatedFamily typing, associated-surface acquisition/activation, Getter/constructor behavior, module distinction and world semantics |
| [callable-reflection.md](callable-reflection.md) | MethodDescriptor, MethodTable, DynamicRoute/Behavior reflection and exact Method acquisition |
| [authority.md](authority.md) | contract-vs-authority, operation/snapshot/implementation authority and capability provenance |
| [worlds.md](worlds.md) | DispatchWorld publication, live/frozen capability lifetime and persistent-proof stability |
| [type-map-recipes.md](type-map-recipes.md) | canonical intensional identity/reification for dispatch type maps |
| [interception.md](interception.md) | Invocation, Proceed, Intercept and live handler delivery |
| [proxies.md](proxies.md) | ordinary Proxy construction, generated shape/misses/stacking and generated runtime type identity |
| [transformers.md](transformers.md) | MapPack, Transformation, LowerArguments, TransformSend and transforming-proxy inference |
| [capabilities.md](capabilities.md) | Capability.attenuate and closed runtime authority confinement |
| [forwarding.md](forwarding.md) | source-level compile-time forwarding |
| [representation.md](representation.md) | mediation argument views, allocation, escape promotion and GC lifetime |
| [soundness.md](soundness.md) | cross-document proof obligations and closure theorems |
| [formal-core.md](formal-core.md) | informative finite-region calculus, proof scope and implementation limits |

[typed-interception.md](typed-interception.md) is retained only as a
**non-normative compatibility index** for historical links.

## Rule ownership

Every normative invariant/rule ID in this directory has exactly one owning
document. Other documents may cite an owning ID in prose but must not redefine
that ID. The compatibility index defines no rules.

The thematic prefixes are descriptive rather than a second dispatch layer:
`SEL-*`, `SURF-*/PROT-*/ROOT-*`, `ROUTE-*`, `DSP-/SITE-/CALL-/MSG-/DNU-*`,
`BOUNDARY-*`, callable/reflection families, `AUTH-*`, `WORLD-*`,
`TMAP-*`, mediation-specific prefixes, and `SOUND-*` remain governed by the
document table above.

## Dependency order

The semantic dependency is:

```text
Selector / DispatchRoute
        ↓
Surface / Protocol
        ↓
Route set admission and selection
        ↓
CallSite / Call / Message
        ↓
checked boundaries
        ↓
Callable reflection ── authority
        ↓                 │
Typed callable capabilities
        ↓                 │
interception → proxies → transformers / capabilities / forwarding
        ↑                 │
type-map recipes ─────────┘
        ↓
representation
        ↓
soundness closure
        └────────── worlds / proof lifetime
```

Reflection observes these same semantic objects. It never defines a parallel
dispatch or subtype relation.

## Ratified decisions

The following decisions are closed in this specification revision.

### Reserved and sealed root operations

The routed universal operations declared by `Any` form one closed
selector-reserved base. A proxy answers them on the proxy value itself and
never synthesizes target-forwarding stubs for them. `Object#name` is not in
that base and is not reserved.

Reservedness controls proxy/forward synthesis. A smaller **ROOT-SEALED** subset
has stronger compiler-defined semantics that user declarations cannot replace:
`class`, typed `send(_, with)` and `methodFor(_)`.

`understands` is instead compiler-owned syntax, not a routed `Any` member:

```telos
x understands render(_)
x understands render(...)
```

Its RHS may be an exact selector or selector pattern, and selector designators
omit `#` in this grammar position. Exact RHS uses exact-then-rest resolution;
pattern RHS tests for a required matching fragment. Runtime observation uses
SurfaceDescriptor queries rather than an overridable root method.

The root base is specified in [surfaces.md](surfaces.md). `is`, `===` and
`understands` are compiler-owned operations with no ordinary surface entry and
therefore are not members of the routed reserved set.

### No `overload` marker

Same-selector declarations form route arms according to the route-set rules.
Inheritance decides shadowing and coexistence from parameter-domain relations.
There is no `overload` keyword and no semantic intent marker. Tooling may
lint surprising coexistence, but a lint is not part of route formation.

### `final` limits replacement, not mediation; `const` is metadata

`final` prevents inheritance or conformance replacement according to the
ordinary member rules. It does not bypass an interceptor, transformer,
forwarder or capability proxy. A compiler may directly bind a final method
only when the receiver representation proves that the nominal implementation
is the receiver; structural and proxy receivers do not acquire an interception
escape hatch from finality.

Finality may be reflected as declaration metadata. It is not part of protocol
row identity, does not change `Intercepted<S>`, and is not a surface-mapping
exception.

`const` is likewise arm implementation/static-evaluation metadata rather than
a behavioral surface obligation. It does not participate in route/surface
subtyping, coverage or mapping. A static-evaluation site proves const
eligibility separately for the implementation path it executes.

### Explicit promised surface

Proxy and attenuation APIs are parameterized by an explicit protocol surface
`S`. The same `S` is:

- the static result promise;
- the target-subtyping proof;
- the generated stub shape;
- the surface in call-site and selected-arm evidence;
- the authority grant exposed by the resulting capability.

A Universe declaration never spells `T::Surface` to determine this promise.
If `S` is inferred, inference happens at the creating call site under that
call site's viewer.

### Explicit surface terminology

Surface operators distinguish already-formed protocol rows from
behavior-bearing types. `...Surface` aliases consume a `Protocol`
directly, while `...Of` aliases first project `T::Surface`. In particular
transforming proxies expose `TransformedSurface<S,FA,FR>`; `S` is already
the promised protocol and is never implicitly re-projected.

### Declared, selected and mapped arms

`ArmOf<S>` is canonical compiler-derived evidence for one instantiated
declared arm contract. `Intercepted<S>` refines it with the fact that the
runtime route kernel actually selected that arm. Uniform surface mapping
retains compiler-owned source-arm provenance; mapped provenance is derivation
evidence and is not reconstructed from transparent structural equality.

### Uniform transformations; no `Rekey`

A transforming proxy exposes a surface derived from a source surface by two
uniform type maps: one over each argument slot and one over each result.
Corresponding arms exist by construction and the mapping derivation retains
their source provenance. Runtime route selection occurs on the mapped exposed
surface; source declared-arm evidence is then obtained from that retained
correspondence. There is no `Rekey` type operator and no search for a matching
arm in an arbitrary unrelated target surface.

### Generated entry trampolines and logical arms

A generated proxy has one physical entry trampoline per routable entry, but one
logical generated arm per exposed route arm. Method/reflection identity belongs
to those logical arms; the shared physical trampoline has no Method identity.

### One typed reflective send

`Any` has one typed reflective send whose argument pack appears under the
`with` label. Erased sending is performed by `Message#send(to:)`.
The old untyped `send(_: Dynamic, ***args: Dynamic) -> Dynamic` and duplicate
`send(message:)` entry points are not part of the language.

### Message retains fixed route arguments

`Message<TSel, A, R>` carries the route generic arguments already fixed for
the represented operation. An empty generic-argument pack means that no route
generic arguments have yet been fixed for a future send. Once a send fixes
`G`, every Message, proxy, Invocation, Transformation, proceed, forward and
reflective path preserves it exactly.

### Live proven interceptor delivery

Proxy creation proves the applicable interceptor or transformer conformance.
That evidence identifies the trait application and requirement. Each delivery
is nevertheless a live proven send in the current dispatch world. Handler
delivery never falls back to a same-named selector-text lookup and does not
freeze an implementation body merely because the proxy was created earlier.

### Descriptors are not executable Methods

`MethodDescriptor` and `MethodTable` are observational metadata. They do not
carry implementation authority. `DynamicMethod`/`Method` are separately
acquired exact implementation capabilities. Root `methodFor` therefore returns
an optional MethodDescriptor; multi-arm resolution returns descriptor selection
data until an explicit authorized acquisition occurs.

### Runtime Behavior is erased; static Behavior may refine

An arbitrary runtime `Behavior` cannot accept caller-chosen `S` and mint a
typed Method/UnboundFrozenFamily. Runtime reflection returns descriptors, checked
`DynamicMethod` acquisition or erased snapshots. When the compiler statically
knows the represented behavior, the same valid acquisition may refine to a
precise Method/UnboundFrozenFamily type.

### Contract and authority are separate

A protocol/surface/call proof establishes a callable contract, not permission
to invoke non-public behavior. Cross-view delegation of non-public behavior
requires an explicit authority-bearing capability. Callable authority has three
categories: live operation authority, frozen frozen-family authority and exact
implementation authority.

### Proceed authority is not redirect authority

`Proceed` may use creator/stub authority for the hidden original target.
`forward(to:)` targets an explicit handler-supplied object and must use
authority legitimate for that target; it never borrows hidden-target creator
authority.

### Persistent proofs survive compatible publication

A newer DispatchWorld observable by an existing typed capability must preserve
every persistent route/surface/conformance/access proof on which that
capability's contract depends. Incompatible publication is rejected,
versioned, deoptimized/rebuilt or otherwise prevented from degrading a typed
activation into a new miss, route error or access failure.

Runtime `understands` flow evidence is guarded by the world in which the
predicate was evaluated (or an equivalent compatibility certificate) and is
revalidated/deoptimized if that assumption changes.

### Checked boundaries are closed and centralized

All core erased-to-typed dispatch transitions are enumerated in
[checked-boundaries.md](checked-boundaries.md). This includes Dynamic receiver
send, Message resend, DynamicFamily, DynamicMethod narrowing/invocation,
Behavior descriptor acquisition, erased Function activation, native/foreign
returns and native dNU. New core boundaries require an explicit amendment.

`DynamicMethod.invoke` validates **acquired exact selector scope** as well as
declaration-route compatibility before holder/argument checks and invokes only
its captured arm; rest declaration acceptance does not widen that scope.
It never route-selects a same-named replacement.

A bilateral operator site preserves its independent caller result type:
when a runtime-only candidate's result relationship is not proven, it checks
the returned value before typed delivery, and a mismatch cannot cause fallback.
Both orientations share the operator-frame world, but use independent route
generic fixing. `UnboundFrozenFamily.methodFor<A,Sel>` identifies one unique least
arm covering the complete static pack A before authorizing exact extraction.

A private viewer-relative structural proof cannot be exported as a bare public
Protocol promise without independent destination-visible evidence; authorized
proxy/callable capability objects may expose their own bounded public behavior.
Pattern `understands` witnesses are existential over required effective
operations, not arbitrary selector/pack call proofs.

### Type maps use canonical intensional recipes

Dispatch never identifies `FA`/`FR` by extensional equality. A reified map is
a canonical closed recipe whose declaration/lambda identity, owner, bound
parameter identity and captured ground type arguments survive source, artifact
and runtime loading. Mapping provenance retains those recipes separately from
transparent Protocol structural equality.

### Transformer map inference is deliberately narrow

For transforming proxy construction, source `S` is fixed before maps.
Explicit `FA`/`FR` win; otherwise exactly one visible applicable
`TransformSend<S,FA,FR>` conformance may infer the pair. Multiple pairs are an
ambiguity. Expected transformed result types validate the completed type but
never inverse-solve `S`, `FA` or `FR`.

### Callable capability variance is explicit

`Family<+P>`, `UnboundFamily<-S,+P>`, `AssociatedFamily<+P>`,
`UnboundFrozenFamily<-S,+P>` and `FrozenFamily<+P>` are the family variance
rules. Exact Method handles are invariant. To preserve that rule,
`UnboundFrozenFamily.methodFor<A,Sel>` acquires `DynamicMethod`; typed exact
`Method<H,Sel,F>` is a separate checked narrowing.

### Generated proxy identity is semantic

Generated proxy types are keyed by semantic synthesis recipe—generation mode,
normalized exposed/source surfaces, canonical transformation recipes and
symbolic rest/stub shape—not target/interceptor allocation, authority token,
creator viewer or process-local world identity.

### Surface inference is deterministic

Ordinary proxy inference is explicit `S` > contextual result protocol >
target viewer-relative surface. Transforming proxies use explicit source `S`
or the target viewer-relative surface, then infer maps only from a unique
TransformSend conformance. Attenuation uses explicit `S` > directly
recoverable contextual closed surface > target viewer-relative surface. Handler
conformances validate a chosen surface; they never choose it.

### Mediation ownership is decomposed

The former monolithic typed-interception authority is retired. Plain
interception, ordinary proxies, transforming proxies, attenuation, compile-time
forwarding and representation now have separate normative documents. Authority,
worlds, checked boundaries, reflection and soundness remain separate
cross-cutting authorities. The compatibility index contains no normative rules.

### LowerArguments stays deliberately slotwise

`LowerArguments<FA>.lower<T>(FA<T>) -> T` receives only the mapped value and
original slot type. Selector/label/position awareness belongs to
`Transformation` or selector-refined handler code; core dispatch does not
define a generalized `LowerPack` capability.

### Delegation diagnostics are policy only

A legitimately acquired capability may be passed/stored/returned and possession
continues to authorize exactly its bounded capability. Escape diagnostics may
be promoted by a project security profile, but warnings/annotations do not
participate in semantic safety.

### methodFor has one staged meaning

Root `methodFor(selector)` is observational and returns
`Option<MethodDescriptor>`; selector-only multi-arm ambiguity returns `None`.
Argument-aware MethodTable/DynamicRoute APIs resolve descriptors.
`UnboundFrozenFamily.methodFor<A,Sel>` is the separate exact-arm acquisition and
returns `DynamicMethod`, followed by optional checked `.typed<H,Sel,F>()`
narrowing.

## Foundational invariants

The following invariants apply across the suite.

- **DSP-ONE-SELECTOR.** One exact selector identifies one operation. An arm is
  never a selector.
- **DSP-ONE-WORLD.** One send captures one immutable dispatch world for every
  behavior-sensitive step of that send.
- **SUITE-G-PRESERVED.** Once route generic arguments `G` are fixed, no adjacent
  dispatch feature silently re-infers them.
- **DSP-ROUTE-ADMITTED.** Runtime route selection sees only admitted route sets.
- **DSP-ARM-LAYERS.** Declared-arm evidence, selected-arm evidence and mapped
  source provenance are distinct compiler-derived facts and are never forged by
  structural row equality.
- **DSP-GENERATED-ARMS.** Physical generated entry trampolines have no Method
  identity; logical generated arms carry callable/reflection identity.
- **DSP-STATIC-RUNTIME-AGREE.** Static coverage and runtime selection are two
  views of the same admitted route relation.
- **DSP-DYNAMIC-CHECKED.** Every untyped-to-typed transition performs the exact
  entry/result checks named by [typed-dispatch.md](typed-dispatch.md).
- **DSP-NO-REFLECTION-BYPASS.** Reflective handles and descriptors use the same
  call, route, access and world semantics as ordinary dispatch.
- **DSP-CAPABILITY-NO-UNWRAP.** Reflection can observe a proxy or callable
  capability but cannot recover hidden proxy targets, interceptors,
  continuation captures or creator authority tokens.
- **DSP-DESCRIPTOR-NO-AUTHORITY.** Method/surface/call descriptors are
  observation; executable implementation authority is separately acquired.
- **SUITE-CONTRACT-NOT-AUTHORITY.** Structural call contracts do not silently
  delegate non-public authority.
- **DSP-WORLD-PROOF-STABLE.** Newer worlds observable by existing typed
  capabilities preserve their persistent semantic proofs.
- **SUITE-BOUNDARIES-CLOSED.** Core erased-to-typed transitions are explicitly
  catalogued and cannot appear ad hoc.
- **DSP-TYPE-MAP-INTENSIONAL.** Reified dispatch maps use canonical intensional
  recipe identity, never extensional equality.
- **DSP-INFERENCE-DETERMINISTIC.** Proxy surface/map inference follows the
  explicit precedence rules in the mediation specification.
- **DSP-GENERATED-TYPE-SEMANTIC.** Generated proxy type identity depends on
  semantic synthesis inputs, not per-instance authority or allocation state.
- **DSP-MEDIATION-DECOMPOSED.** Focused mediation documents own distinct
  interception/proxy/transform/capability/forwarding/representation semantics.
- **DSP-SOUNDNESS-CONSOLIDATED.** Cross-layer proof obligations are owned by
  soundness.md.
- **DSP-METHODFOR-STAGED.** Root observation, route descriptor resolution,
  exact-arm acquisition and typed exact narrowing remain separate stages.

## Withdrawn concepts

The following names from superseded drafts are intentionally not part of this
authority:

- `ROUTE-OVERLOAD-MARK` and the `overload` keyword;
- sacred-selector policy as an open-ended implementation notion;
- proxy handler bypass for target-effective `final` entries;
- `FIN-NOT-INTERCEPTED`, `FIN-TARGET-EFFECTIVE`,
  `FIN-TRANSFORM-PRESERVES`, `FIN-PROXY-WORLD` and
  `ROUTE-FINAL-STUB`;
- structural row finality as a subtype distinction;
- `Rekey<C, T>`, `ROUTE-REKEY` and `SURF-MAP-REKEY`;
- arbitrary transforming proxies whose exposed surface is unrelated to the
  source by the declared uniform maps;
- an untyped `Any#send` gateway;
- routed root methods `respondsTo(_)` / `understands(_)`; compiler-owned
  `x understands rhs` owns sound behavioral refinement and explicit
  SurfaceDescriptor queries own runtime observation.

Historical files may still contain these terms until migration cleanup is
complete. They have no normative force.
