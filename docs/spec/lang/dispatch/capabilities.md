# Attenuated capabilities

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

This document owns runtime capability attenuation and the closed generated
surface it exposes. General generated proxy rules are in [proxies.md](proxies.md)
and authority provenance in [authority.md](authority.md).

## 1. Capability attenuation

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

Creation is typed; a target whose static type is `Dynamic` is rejected
(PROXY-TARGET-NOT-DYNAMIC). Attenuation surface inference is deterministic:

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
- **CAP-NO-RECOVER.** No language operation recovers the hidden target or a
  view wider than `S::Closed`. `cap is C`, a checked downcast `cap as C`, a
  type pattern and a structural membership test all evaluate against the
  generated capability type: they succeed for no target class and no target
  conformance that `S::Closed` does not itself carry (PROXY-NOT-TARGET-NOMINAL),
  and a `Dynamic` or `Message` send is confined by CAP-DYNAMIC-CONFINED.
  Reflection cannot unwrap the target (PROXY-REFLECT-NO-UNWRAP,
  CAP-REFLECTION-CONFINED).
- **CAP-FINAL-NO-HOLE.** Final target members do not bypass attenuation because
  an omitted selector has no stub at all.

Static narrowing such as a readonly protocol view is API typing.
`Capability.attenuate` is runtime authority confinement.

## 2. Authority and world obligations

Attenuation is explicit runtime authority confinement. The generated capability
may use captured creator authority only for hidden target operations represented
by its closed stub surface. Possession cannot expand that authority, and
reflection cannot unwrap it.

Each direct hidden-target send is live and therefore obeys
`WORLD-PROOF-STABLE` from [worlds.md](worlds.md). Existing capability shape
never expands after creation.
