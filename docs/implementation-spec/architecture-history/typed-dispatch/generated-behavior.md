# Generated behavior architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative typed-dispatch architecture for Telos NEXT**, established 2026-11-16.

This document specifies the implementation architecture shared by generated
proxies, attenuation, typed interception, transforming mediation and
compile-time forwarding. Public construction, mapping, authority and
representation semantics remain owned by the focused dispatch specifications.

Related owners:

- `../../lang/dispatch/proxies.md`
- `../../lang/dispatch/interception.md`
- `../../lang/dispatch/transformers.md`
- `../../lang/dispatch/capabilities.md`
- `../../lang/dispatch/forwarding.md`
- `../../lang/dispatch/representation.md`
- `../../lang/dispatch/authority.md`
- `behavior-kernel.md`
- `execution.md`
- `worlds-authority.md`

## 1. Generated behavior is ordinary admitted behavior

Generated proxy/capability behavior is not a privileged side channel around
dispatch.

The generator produces semantic declarations/logical arms that enter the same
surface, route admission, reflection and execution kernels as authored
behavior.

```text
typed synthesis recipe
    ↓
generated semantic type identity
    ↓
generated logical entry/arm declarations
    ↓
ordinary route admission
    ↓
physical trampoline lowering
    ↓
proxy/capability instance with hidden captures
```

- **ARCH-GEN-ORDINARY-BEHAVIOR.** Generated logical arms participate in the
  ordinary admitted route relation.
- **ARCH-GEN-NO-PRIVATE-DISPATCH-SYSTEM.** Proxy/interception/forwarding
  machinery does not define an independent selector, overload or subtype
  algorithm.
- **ARCH-GEN-ADMIT-BEFORE-CONSTRUCT.** A generated executable shape is
  semantically admitted before instances exposing that shape become
  observable.

## 2. Generated semantic type identity

A runtime-generated proxy/capability class has a canonical semantic type
identity derived from its **synthesis recipe**.

For proxy-like generated types, recipe identity includes the semantic
distinctions owned by `proxies.md`, such as:

```text
generation mode
normalized exposed protocol/stub surface
source protocol when distinct
canonical FA/FR map recipes for transforming proxies
symbolic rest topology
generated-stub semantic ABI/version
```

The key excludes:

```text
target object allocation identity
interceptor/transformer allocation identity
creator authority token
viewer token
current DispatchWorld identity
physical trampoline address
cache identity
```

Per-instance authority and captures therefore remain instance state.

- **ARCH-GEN-TYPE-RECIPE.** Shared generated type identity is canonical
  synthesis-recipe identity.
- **ARCH-GEN-TYPE-NO-INSTANCE.** Hidden object/capability allocation identity is
  excluded from generated type identity.
- **ARCH-GEN-TYPE-NO-WORLD.** Process-local world generation/ID is a cache or
  compatibility guard, never generated semantic identity.
- **ARCH-GEN-TYPE-NO-AUTHORITY.** Two instances with different legitimate
  authority provenance may share one generated semantic type when their
  synthesis recipes are otherwise identical.

## 3. Generated-type registry and cache

An implementation may maintain a generated-type registry:

```text
GeneratedRecipeKey
    -> GeneratedTypeIdentity
    -> canonical generated semantic type node
    -> generated logical declarations
```

The registry may weakly cache physical class/trampoline products.

Cache eviction may require physical regeneration, but it must recover the same
semantic generated identity for an equivalent recipe under the owning identity
rules.

If identity is explicitly session-local in the accepted implementation, the
session owner is part of the identity domain; raw allocation addresses are
still excluded.

- **ARCH-GEN-REGISTRY-SEMANTIC.** Registry lookup is keyed by normalized
  synthesis semantics, not object pointer identity.
- **ARCH-GEN-CACHE-NONSEMANTIC.** Physical generated-code/class caches alter
  construction cost only.
- **ARCH-GEN-REBUILD-EQUIVALENT.** Rebuilding physical generated behavior does
  not change its logical route contracts or reflection identity.

## 4. Construction pipeline

Ordinary intercepting proxy construction follows the semantic order owned by
`proxies.md`:

```text
fix S deterministically
    ↓
prove target T <: S under creator viewer
    ↓
prove handler I |= Intercept<S>
    ↓
derive exact generated stub shape from S
    ↓
form logical generated arms
    ↓
route-admit generated sets
    ↓
obtain/reuse generated semantic type
    ↓
allocate instance with target + handler + authority provenance
```

Context or handler conformances cannot retroactively change an already-fixed
promised surface except where the owning construction specification explicitly
uses context in its deterministic inference order.

- **ARCH-GEN-CONSTRUCTION-ORDER.** Construction separates type/surface
  inference, proof, admission, type synthesis and instance allocation in the
  accepted order.
- **ARCH-GEN-HANDLER-NOT-SHAPE-AUTHORITY.** Handler implementation tables do
  not determine ordinary proxy shape.
- **ARCH-GEN-TARGET-DICT-NOT-SHAPE.** Hidden target dictionaries are never
  copied wholesale to synthesize proxy authority.

## 5. Fixed shape, live behavior

Generated proxy shape is frozen at creation:

```text
reserved root base
+ required routable exact extension entries
+ required symbolic rest entries
```

Optional/open-tail/hidden target entries not synthesized at creation do not
appear later merely because a target/new world has them.

The implementation selected by a generated stub can still be live where the
owning semantics say so: handler delivery and Proceed/target sends capture
their own latest compatible worlds.

- **ARCH-GEN-SHAPE-FROZEN.** World publication never mutates an existing
  generated instance's exposed selector/rest shape.
- **ARCH-GEN-LIVE-INTERNAL-SENDS.** Handler/target sends that are semantically
  live capture fresh worlds at their own activation boundaries.
- **ARCH-GEN-NO-SHAPE-EXPANSION.** Open tails or target growth never grant
  existing generated instances additional hidden operations.

## 6. Physical trampolines and logical arms

One routable exact generated entry may use one physical entry trampoline for a
whole route set.

A rest declaration may use one symbolic rest trampoline.

Semantically, every exposed arm remains a distinct logical generated arm with:

```text
generated declaration identity
exact/rest declaration provenance
generic binder
declared parameter/result contract
implementation classification
source/mapping provenance where applicable
```

Reflection and selected-arm evidence attach to logical arms, not trampoline
addresses.

- **ARCH-GEN-TRAMPOLINE-PER-ENTRY.** Physical lowering may share one
  trampoline across all arms of one generated entry.
- **ARCH-GEN-ARM-PER-ARM.** Each exposed route arm has one logical generated
  arm regardless of code sharing.
- **ARCH-GEN-TRAMPOLINE-HIDDEN.** Trampoline/head identity is not Method,
  MethodDescriptor or artifact semantic identity.
- **ARCH-GEN-REST-SYMBOLIC.** Generated rest support remains symbolic and does
  not expand an unbounded selector universe.

## 7. Root locality

Reserved root operations and compiler-owned no-entry operations remain on the
generated receiver.

The generator never emits target stubs for the closed reserved root set.
`is`, `===` and `understands` use their compiler-owned semantics.

Consequently:

```text
proxy.class             → generated proxy class
proxy === proxy         → proxy identity
proxy methodFor(...)    → generated logical arm metadata
missing generated sel   → miss on proxy, not target fallback
```

- **ARCH-GEN-ROOT-LOCAL.** Root behavior observes the generated receiver and
  never unwraps the hidden target.
- **ARCH-GEN-ROOT-NO-STUB.** Reserved root selectors receive no hidden-target
  delegation/interception stubs.
- **ARCH-GEN-MISS-CONFINED.** Absence from generated shape is a miss on the
  generated receiver, not permission to probe the hidden target.

## 8. Finality is not mediation bypass

Finality constrains behavioral replacement in the accepted route model. It
does not create a generated-stub bypass.

A non-reserved final route is still mediated/forwarded when it is in the
generated promised surface.

Generated route admission and world compatibility therefore have no special
"target final → skip handler" branch.

- **ARCH-GEN-FINAL-MEDIATED.** Non-reserved final behavior follows the same
  generated mediation path as non-final behavior.
- **ARCH-GEN-NO-FINAL-BYPASS.** Generated execution contains no finality-based
  hidden-target bypass.
- **ARCH-GEN-FINAL-NOT-SHAPE.** Finality metadata does not add/remove generated
  surface entries.

## 9. Plain interception event

A plain intercepting trampoline first performs ordinary exposed-source route
selection.

Only after a logical generated arm is selected does it establish:

```text
Site  = initiating caller contract
Arm   = actual selected Intercepted<S> arm evidence
```

It then delivers a live proven `Intercept<S>.intercept` requirement send to the
handler.

The handler delivery identifies the retained trait/conformance requirement, not
a method found by text search.

- **ARCH-GEN-INTERCEPT-AFTER-SELECT.** Invocation is constructed/projected only
  after ordinary route selection establishes selected-arm evidence.
- **ARCH-GEN-SITE-ARM-SEPARATE.** Site and selected Arm remain distinct
  semantic facts.
- **ARCH-GEN-HANDLER-REQUIREMENT.** Handler delivery uses retained
  conformance/requirement identity and never selector-text fallback.
- **ARCH-GEN-HANDLER-LIVE.** Each handler delivery is a new live proven send.

## 10. Invocation/Proceed representation

`Invocation` and `Proceed` have logical identity/capability semantics, but the
implementation may virtualize them when nonescaping.

The mediation frame must retain enough state for later materialization:

```text
generated instance / hidden target root
caller Site
selected/source Arm evidence
fixed G
evaluated argument window or owned copy
handler/continuation state
bounded authority provenance
```

When escape/storage/observable identity requires persistence, stack/window
views are promoted to traced storage without leaving dangling stack pointers.

`Proceed` remains repeatable after promotion.

- **ARCH-GEN-NONESCAPE-VIRTUAL.** Nonescaping mediation capabilities may stay
  frame-local/virtual.
- **ARCH-GEN-ESCAPE-PROMOTE.** Escape or identity observation promotes all
  required live state to safe traced storage.
- **ARCH-GEN-NO-DEAD-STACK-REF.** Escaped mediation state never retains raw
  references to expired argument frames.
- **ARCH-GEN-PROCEED-REPEATABLE.** Representation optimization cannot consume a
  Proceed after one call.

## 11. Lazy argument and Message views

Already-evaluated call arguments may be exposed as a typed view over the active
call window for `Invocation.arguments`/`Transformation.arguments`.

`Invocation.message`/`Transformation.message` materializes caller-typed
`Message` data only when observed.

Selector and fixed type arguments can be read from call/mediation state without
materializing Message.

- **ARCH-GEN-ARGUMENT-VIEW.** Typed selected-arm arguments may be non-owning
  safe views while the mediation frame proves lifetime.
- **ARCH-GEN-MESSAGE-LAZY.** Message allocation is demand-driven.
- **ARCH-GEN-NOOP-NO-HEAP-REQUIRED.** A nonescaping no-op interception path is
  architecturally capable of zero Pack/Message/Invocation/Proceed heap
  allocations.

## 12. Proceed is live target reselection

A Proceed does not retain "the target arm to invoke next".

It retains the source declared-arm operation contract, fixed `G`, hidden target
and bounded authority. Each call enters a fresh ordinary live target send.

The new target send may select a more-specific admitted target arm in its
current compatible world.

- **ARCH-GEN-PROCEED-CONTRACT-NOT-VERDICT.** Continuation state stores the
  source arm contract rather than a future selected-arm verdict.
- **ARCH-GEN-PROCEED-LIVE.** Every Proceed activation starts ordinary live
  target dispatch.
- **ARCH-GEN-PROCEED-G-STABLE.** Proceed retains exact fixed route generics.
- **ARCH-GEN-PROCEED-AUTH-BOUNDED.** Proceed spends only hidden-target
  authority captured for its represented operation.

## 13. Transforming mediation

Transforming proxy synthesis derives its exposed surface from source `S` and
canonical maps `FA`/`FR`.

Generation retains explicit compiler-owned source-to-exposed arm correspondence.

At runtime:

```text
mapped caller values
    ↓
select ExposedArm in admitted transformed route set
    ↓
obtain Source = mapped derivation's source ArmOf<S>
    ↓
Transformation<..., Site, ExposedArm>
    ↓
handler lowers/reconstructs source arguments if proceeding
    ↓
Proceed<S, Source> performs live source-target send
```

The runtime never tries to route-select the source surface using mapped caller
values.

- **ARCH-GEN-XFORM-EXPOSED-FIRST.** Transforming proxies select the mapped
  exposed arm first.
- **ARCH-GEN-XFORM-SOURCE-PROVENANCE.** Source arm comes from retained mapping
  derivation, not reverse structural lookup.
- **ARCH-GEN-XFORM-NO-IMPLICIT-LOWER.** Core runtime does not dynamically coerce
  mapped arguments into source arguments.
- **ARCH-GEN-XFORM-MAPS-IN-TYPE-RECIPE.** Canonical map recipes participate in
  transforming generated type identity.

## 14. Attenuation

Attenuation is generated behavior with direct hidden-target forwarding instead
of an interceptor.

Its exact generated shape is:

```text
reserved root
+ required routable entries of chosen S::Closed
```

The stubs perform ordinary live proven target sends under captured creator
authority for exactly that closed operation domain.

Missing/optional/open-tail target behavior stays inaccessible.

- **ARCH-GEN-ATTENUATION-CLOSED.** Runtime attenuation fixes an exact closed
  generated extension shape at creation.
- **ARCH-GEN-ATTENUATION-NO-EXTRA.** Hidden target behavior outside that shape
  cannot be reached through Dynamic/miss fallback.
- **ARCH-GEN-ATTENUATION-LIVE-TARGET.** Included extension stubs perform live
  ordinary target sends under bounded captured authority.

## 15. Compile-time forwarding is distinct generation

`forward S to member` generates ordinary class methods during compilation.

Those methods:

- are real declared/generated behavior of the forwarding class;
- are proven sends to the designated member;
- enter normal surface/route formation;
- retain symbolic rest routes symbolically;
- skip reserved root selectors.

They are not runtime Proxy generated types and acquire no proxy hidden-target
authority merely because they are generated.

- **ARCH-GEN-FORWARD-CLASS-BEHAVIOR.** Compile-time forwarding contributes
  ordinary behavior to the forwarding class.
- **ARCH-GEN-FORWARD-PROVEN.** Generated forwarding bodies are statically
  proven sends, not Dynamic reflective sends.
- **ARCH-GEN-FORWARD-NO-PROXY-AUTH.** Source-level forwarding does not inherit
  runtime proxy capability provenance.

## 16. Stacking

Nested generated proxies are ordinary receivers.

Each layer:

1. selects within its own exact generated surface;
2. delivers its own handler/forward path;
3. if proceeding, starts a new live send to its own hidden target.

No layer inherits a hidden original caller Site from an outer layer. The inner
layer observes the contract of the send that actually reaches it.

- **ARCH-GEN-STACK-ORDINARY.** Proxy stacking is ordinary receiver nesting,
  outermost mediation first.
- **ARCH-GEN-STACK-SITE-LOCAL.** Each layer constructs Site from its own
  incoming send.
- **ARCH-GEN-STACK-WORLD-LOCAL.** Each live handler/proceed send captures its
  own world according to ordinary live-send rules.

## 17. Required implementation interfaces

Physical APIs are implementation-defined, but a conforming generated-behavior
layer needs equivalents of:

```text
normalize_generation_recipe(mode, source/exposed surfaces, maps, ABI)
intern_generated_type(recipe) -> generated semantic identity
synthesize_logical_arms(recipe) -> declared generated contributions
admit_generated_behavior(contributions)
lower_generated_entries(admitted logical behavior) -> physical trampolines

construct_proxy_instance(generated type, target, handler, authority, conformance evidence)
begin_interception(instance, Site, selected Arm, evaluated arguments)
materialize_invocation(frame state)
materialize_proceed(frame state)
promote_mediation_state(frame/view state) -> traced state
```

All selection/reification/world/authority work delegates to the canonical
kernels specified by the other architecture slices.

## 18. Certification requirements

This slice is complete only when tests demonstrate at least:

1. equivalent synthesis recipes reuse/equate generated semantic type identity
   without depending on target/interceptor allocation;
2. instances of one generated type may carry different authority provenance
   without type-identity collision;
3. one physical trampoline can serve several reflected logical arms while
   Method/selected-arm identity remains per logical arm;
4. symbolic rest proxy shape is finite and incoming exact selectors are
   preserved;
5. reserved root operations and `is`/`===`/`understands` never unwrap or target
   delegate;
6. final non-reserved routes are mediated, not bypassed;
7. plain interception begins only after selected-arm evidence exists;
8. handler dispatch is a live proven trait-requirement send with no text
   fallback;
9. nonescaping no-op interception can run without Pack/Message/Invocation/
   Proceed heap allocation;
10. escaping Invocation/Proceed promotes safely and remains repeatable without
    dangling stack references;
11. each Proceed reselects against the live target world while retaining fixed
    `G` and source result bound;
12. transforming proxy selection occurs in the exposed mapped set and source
    provenance is retained without reverse search;
13. attenuation cannot reach omitted target selectors through Dynamic or dNU;
14. compile-time `forward` emits proven ordinary class behavior and does not
    acquire runtime proxy authority;
15. stacked proxies mediate outer-to-inner with a fresh Site at each actual
    incoming send.
