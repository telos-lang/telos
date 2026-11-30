# Product decomposition, observation, and reflection

Status: **authoritative for Telos NEXT**, ratified 2026-11-29.

## 1. Structural identity versus projection

Complete structural state and externally projectable state are distinct.

A component may participate in complete structural identity without supplying any
public projection. Slot-only components are the canonical example.

Product observation therefore operates on a **projection surface**, not by exposing
all storage merely because it is structural.

## 2. Projection surface

A component with a synthesized getter is projectable to viewers admitted by that
getter's visibility.

A slot-only component has no getter and is not part of the decomposition projection
surface at any authority. Owner code obtains it directly through its logical slot,
not through product projection.

For ordered products, monotonic projection visibility guarantees that every viewer
observes a prefix of the projected coordinate sequence.

For unordered products, each viewer observes an authority-filtered subset of
`FieldKey` coordinates.

Projection authority never changes exact type identity or complete structural state.

## 3. Decomposition

A product pattern may bind only components in the viewer's projection surface.

A slot-only component cannot be recovered through destructuring.

For ordered products, pattern bindings follow the visible ordered prefix. For
unordered products, pattern bindings select visible keys.

A rest-free pattern claims complete coverage of the viewer's **projectable surface**,
not of hidden structural state. Hidden state therefore does not force a caller to
acknowledge hidden arity or hidden keys with a rest marker.

A product rest marker, where the pattern grammar permits it, accepts and discards
unmatched projectable components. It does not expose, bind, count, or materialize
slot-only or otherwise inaccessible structure.

This rule prevents privacy from leaking hidden component count or position.

## 4. Reflection classification

Whether a type is a product and whether it is ordered or unordered are global
semantic facts.

Structural descriptor vocabulary is owned by
[Structural reflection](../reflection/structural.md).

Authority-sensitive projection of data shape must agree with component projection
rules:

```text
ordered viewer projection   = visible projected prefix
unordered viewer projection = visible projected key subset
```

Cached metadata is never authority.

Reflection may describe complete declaration metadata to an authority specifically
entitled to that metadata, but reflection must not create a value-extraction path
for a slot-only component. No reflective operation may synthesize the missing getter
or bypass the absence of a decomposition projection.

## 5. Diagnostics

A diagnostic emitted to a weaker viewer must not disclose inaccessible structural
metadata, including hidden component names, types, exact positions, or counts.

A diagnostic may describe the visible projection contract and suggest syntax valid
for that contract.

## 6. Complete-state operations

Projection visibility does not affect complete-state operations.

`===`, structural equality, and derived hashing include every structural component,
including slot-only and non-public components.

Ordered correspondence uses ordinal coordinate. Unordered correspondence uses
`FieldKey`; unordered structural equality and hashing do not depend on source
declaration order. Explicit user-defined equality and hashing remain governed
by the [trait laws](../traits/README.md).

## 7. Generated rendering

Compiler-provided structural rendering must not reveal data unavailable through the
applicable projection authority.

A user-authored public `toString` or other method is ordinary behavior and may
intentionally reveal information chosen by the author.

For unordered products, deterministic structural traversal may use canonical
`FieldKey` order; source declaration order remains initialization metadata rather
than keyed identity.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-PROJECTION-NOT-STATE` | Projection surface is not complete structural identity. |
| `DATA-DECOMP-PROJECTED` | Patterns bind only viewer-projectable components. |
| `DATA-DECOMP-NO-SLOT-ONLY` | Slot-only components cannot be destructured. |
| `DATA-DECOMP-VIEW-EXACT` | Rest-free exactness is relative to the viewer's projectable surface. |
| `DATA-REFLECTION-CLASS-GLOBAL` | Product kind/classification is global. |
| `DATA-REFLECTION-AUTH` | Shape projection follows the same component authority model. |
| `DATA-REFLECTION-NO-BYPASS` | Reflection cannot manufacture a projection for slot-only state. |
| `DATA-DIAG-NO-LEAK` | Diagnostics do not reveal inaccessible shape metadata. |
| `DATA-COMPLETE-OPS` | Equality/hash use complete state regardless of projection. |
