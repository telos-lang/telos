# Product and data semantics

Status: **authoritative for Telos NEXT**, ratified 2026-11-29; amended 2026-11-30.

This directory owns the language semantics of product-shaped `data`, the product
payloads of exact variants, recognized product families, and `const data`.
It supersedes the former authoritative `docs/spec/lang/objects/data-objects.md`
chapter and the ratified buildwork drafts for the same subjects.

The specifications are split by semantic responsibility:

- [model.md](model.md) — value law, structural identity, product topology, exactness,
  generic/nullary identity, and the product/sum boundary.
- [components.md](components.md) — structural components, immutable logical backing
  slots, synthesized final getters, slot-only hidden state, visibility, and `via`.
- [composition.md](composition.md) — structural product type aliases, `*`/`**`/`***`
  shape expansion, data/class reuse, and constructor-shape forwarding.
- [construction.md](construction.md) — primary constructors, constructor authority,
  ordered and record input schemas, defaults, and explicit default selection.
- [initialization.md](initialization.md) — explicit-first evaluation, definite
  initialization, partial `self`, declaration-order defaults, and publication.
- [decomposition-and-reflection.md](decomposition-and-reflection.md) — product
  projection, patterns, authority, reflection, diagnostics, equality/hash, and
  rendering.
- [behavior.md](behavior.md) — inline behavior, inherent `impl`, direct slot access,
  getter coherence, and state/behavior separation.
- [recognized-products.md](recognized-products.md) — `Tuple` and `Record` (proper `Pack` retired per TDR-0111).
- [const-data.md](const-data.md) — the same data model participating in both static
  and runtime execution.
- [sums-and-variants.md](sums-and-variants.md) — whole-body product/sum classification,
  root structural contracts, sum-body phases, inline root/case behavior, and the
  exact-variant product relationship.

## Core laws

1. A `data` value has no nonstructural instance state. Its complete semantic
   instance state is exactly its structural components.
2. Every structural component has exactly one immutable logical backing slot.
3. Getter synthesis, constructor participation, visibility, decomposition, and
   physical layout are projections of structural state; none defines component
   identity.
4. Ordered products use ordinal coordinates. Unordered products use `FieldKey`
   coordinates. There are no mixed products.
5. Constructor authority is independent from component projection authority.
6. Construction initializes every structural slot exactly once and publishes no
   completed value before initialization finishes.
7. Slot-only state is structural but has no getter and no decomposition projection.
8. `const data` is not a second object model: it adds static-domain participation
   to the same data/value semantics.
9. Structural product reuse uses the existing `*`, `**`, and `***` lane-expansion
   operators; product type aliases carry shape, not declaration policy.
10. Concrete product `data` remains a leaf, but may inherit nominal behavior and
    abstract requirements from a state-free abstract Data-stratum base.

General callable parameter grammar, visibility identities, object/class semantics,
and structural descriptor vocabulary remain owned by their respective language
specifications.
