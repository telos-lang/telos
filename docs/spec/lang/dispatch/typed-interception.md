# Typed interception — compatibility index

Status: **compatibility index only; non-normative**.

The former monolithic typed-interception specification has been decomposed.
Normative rules now live in the focused authorities below. This file remains
only so older links fail gracefully; it must not be cited as the owner of a
dispatch rule.

| Topic | Normative owner |
|---|---|
| Invocation, Proceed, Intercept, live handler delivery | [interception.md](interception.md) |
| ordinary Proxy construction, stub shape, misses, stacking, generated type identity | [proxies.md](proxies.md) |
| MapPack, Transformation, LowerArguments, TransformSend, transforming proxy inference | [transformers.md](transformers.md) |
| Capability.attenuate and closed runtime authority confinement | [capabilities.md](capabilities.md) |
| source-level `forward T to member` | [forwarding.md](forwarding.md) |
| mediation allocation, argument views, escape promotion | [representation.md](representation.md) |
| capability acquisition/delegation/redirect authority | [authority.md](authority.md) |
| DispatchWorld lifetime and persistent proof stability | [worlds.md](worlds.md) |
| checked Dynamic/erased/native transitions | [checked-boundaries.md](checked-boundaries.md) |
| MethodDescriptor/MethodTable/exact Method acquisition | [callable-reflection.md](callable-reflection.md) |
| canonical FA/FR recipe identity | [type-map-recipes.md](type-map-recipes.md) |
| cross-layer proof obligations | [soundness.md](soundness.md) |

## Historical section migration

The old sections map as follows:

- §§1–5 → [interception.md](interception.md)
- §§6–11 → [proxies.md](proxies.md)
- §§12–18 → [transformers.md](transformers.md)
- §19 → [capabilities.md](capabilities.md)
- §20 → [authority.md](authority.md)
- §21 → [proxies.md](proxies.md), [callable-reflection.md](callable-reflection.md),
  and [type-map-recipes.md](type-map-recipes.md)
- §22 → [worlds.md](worlds.md)
- §23 → [forwarding.md](forwarding.md)
- §24 → [representation.md](representation.md)
- §25 → [soundness.md](soundness.md)

No normative rule is intentionally duplicated here.
