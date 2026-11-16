# Generated proxies

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

This document owns ordinary Proxy construction, deterministic promised-surface
inference, generated stub shape, root locality, misses, stacking, and generated
runtime type/reflection identity. Interception mechanics are in
[interception.md](interception.md); transformation in
[transformers.md](transformers.md); authority in [authority.md](authority.md);
world compatibility in [worlds.md](worlds.md).

## 1. Proxy construction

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
- **PROXY-TARGET-NOT-DYNAMIC.** A target whose static type is `Dynamic` cannot
  supply that proof, with or without an explicit `S`; ordinary, transforming
  and attenuating creation over it is a compile error. Creation is not a
  checked boundary and is not added to the closed catalogue of
  checked-boundaries.md (BOUNDARY-EXPLICIT): it captures creator authority and
  promises proven `Call<S>` sends to the target, neither of which a runtime
  check at creation can establish. Code that holds a `Dynamic` value first
  narrows it by a construct that yields a static proof, then creates the
  proxy; a forwarder over unproven values is ordinary code using checked
  Dynamic sends.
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
- **PROXY-NOT-CONST.** No generated proxy stub (ordinary, transforming or
  attenuating) is const-eligible, whatever the target's or source arm's const
  metadata (SURF-CONST-NOT-STRUCTURAL, SURF-MAP-CONST). A static-evaluation
  site that needs const execution must prove it against a nominal receiver;
  a proxy-typed or structural `S` receiver never supplies that proof.

## 2. Stub shape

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
  Exact stubs precede rest stubs (SEL-EXACT-FIRST, SURF-REST-ORDER): a
  selector with an exact entry in `S` never reaches a rest stub, even when a
  rest entry of `S` would also accept it.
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

## 3. Finality does not bypass mediation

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

## 4. Root-reserved operations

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

- Reserved routed operations are never forwarded; the owning invariant is
  ROOT-PROXY-LOCAL in [surfaces.md](surfaces.md).
- **PROXY-IDENTITY.** Identity tests observe the proxy, not the target.
- **PROXY-MISS-SELF.** Terminal misses report the proxy as receiver.

## 5. Misses

If an exact/rest stub exists but no route arm admits runtime arguments, route
selection raises `TypeError` before handler invocation.

If the generated proxy has no exact or rest stub for the selector, the send is
a terminal selector miss on the proxy and follows the proxy's ordinary dNU.

- **PROXY-ARM-MISS-TYPEERROR.** Route mismatch is not dNU.
- **PROXY-SELECTOR-MISS-DNU.** Missing selector is ordinary proxy dNU.
- **PROXY-NO-TARGET-MISS-FALLTHROUGH.** A missing proxy selector never attempts
  an arbitrary send to the hidden target.

## 6. Stacking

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
- **PROXY-STACK-MAPPED.** A layer whose target is a transforming proxy sees
  that target only through its exposed mapped surface: the outer `S` must be
  satisfied by `TransformedSurface<S0,FA,FR>`, outer proceed is a live send to
  the exposed stubs, and outer `Arm` values are arms of the outer `S`. No outer
  layer observes the inner source surface or source-arm correspondence
  (TMAP-NO-REKEY, SOUND-XFORM-SOURCE-PROVENANCE).
- **PROXY-STACK-SITE.** An inner proxy sees the call contract of the live send
  that reached it; it does not inherit hidden caller evidence from an outer
  continuation.

## 7. Reflection and generated type identity

A proxy has an exact generated runtime type. `TypeDescriptor.of(proxy)`
reports that generated type, not the hidden target type and not merely static
`S`.

Generated type identity is keyed by the **semantic synthesis recipe**, not
per-instance hidden state. The key includes:

- generation mode;
- normalized exposed protocol/stub surface;
- source protocol when distinct from the exposed surface;
- canonical `FA`/`FR` recipes for transforming proxies;
- symbolic rest topology and semantic generated-stub ABI/version.

It excludes target/interceptor/transformer allocation identity, creator
authority token/viewer identity and process-local DispatchWorld identity.
Authority provenance is per-instance state, never generated-type identity.

Each exposed route arm has one logical generated Method with implementation kind
`ProxyStub` (or the corresponding generated-forward kind). Several logical
arms may share one physical entry trampoline; the trampoline itself has no
Method identity.

- **PROXY-REFLECT-EXACT.** Runtime type reflection observes the generated proxy
  type.
- **PROXY-REFLECT-STUBS.** Reflection observes logical generated arms.
- **PROXY-REFLECT-NO-UNWRAP.** Reflection exposes no hidden target, interceptor,
  transformer, authority token or continuation state.
- **PROXY-GENERATED-SEMANTIC-KEY.** Generated type identity is canonical
  synthesis-recipe identity.
- **PROXY-GENERATED-NO-AUTHORITY-KEY.** Per-instance authority never
  distinguishes generated types.
- **PROXY-GENERATED-XFORM-KEY.** Transforming proxy identity includes canonical
  source surface and map recipes.
- **PROXY-GENERATED-NO-WORLD-ID.** Process-local world IDs are cache guards, not
  portable generated-type identity.

## 8. Authority and world references

Generated stubs may carry creator authority only as specified by
[authority.md](authority.md). Existing proxy shape is frozen, while live
handler/target sends may observe newer worlds only under
`WORLD-PROOF-STABLE` from [worlds.md](worlds.md).
