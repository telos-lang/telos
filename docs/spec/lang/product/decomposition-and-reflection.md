# Product decomposition, observation, and reflection

Status: **authoritative for Telos NEXT**, ratified 2026-11-29; amended 2026-12-01.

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
slot-only or otherwise inaccessible structure. For complete `Tuple`, `Record`,
and nominal product rest rules (with `Pack` retired per `TDR-0111`), see
[lang/matching/products-sums-and-collections.md](../matching/products-sums-and-collections.md).

This rule prevents privacy from leaking hidden component count or position.

### 3.1 Contextual and nominal patterns

Both contextual and explicitly qualified nominal product decomposition are admitted.

```telos
data Point(_ x: Int, _ y: Int)
data Artifact(_ name: String, _ version: Int, _ _checksum: Int)

let (x, y) = point
let (name, version) = artifact

match value {
  Point(x, y) => x + y
  Artifact(name, version) => version
  _ => 0
}
```

Ordered products use parenthesized patterns. Unordered products use braced
patterns, with the existing field-pattern syntax:

```telos
data Account {
  id: Int
  name: String
  _credential: String
}

let {id, name} = account

match value {
  Account {id, name} => id
  _ => 0
}
```

A contextual pattern resolves against the established subject type and its
canonical structural classification; it does not structurally coerce one nominal
owner into another. An explicitly qualified pattern additionally establishes
membership in the named product type. Applied nominal targets are admitted:

```telos
match value {
  Pair<Int>(first, second) => first + second
  Pair<String>(first, second) => first + second
  _ => ...
}
```

Omitted generic arguments are resolved from the subject and established type
evidence. Do not guess a specialization or erase arguments to a top type.
A pattern may be used in a declaration only when statically irrefutable under
that site's existing binding rules. Other sites retain their own failure policy.

The parser recognizes source forms, not semantic owners. The checker classifies
the target by canonical name/type resolution into a nominal Product or exact
Variant, including existing contextual variant resolution. Ambiguous targets
are diagnosed; capitalization, constructor arity, and payload shape are not
name-resolution authority. A sum root is not a product.

These forms are compiler-owned structural observations, not constructor calls,
initializer invocations, user extractors, or getter dispatch. Constructor
defaults, visibility, overload admission and required arguments do not define
pattern admission.

### 3.2 Coordinates and completeness

Ordered observation preserves the positional and labeled lanes of the canonical
projected shape. A positional entry selects the next positional coordinate;
a labeled entry selects its structural projection label. Neither backing-slot
spelling nor a getter spelling may act as an alternative coordinate. Where
projection and constructor labels coincide, this is a consequence of the
declaration's structural schema, not constructor invocation. Unordered entries
select visible FieldKeys. Duplicate coordinate selection is invalid.

Rest-free nominal decomposition covers exactly the viewer's projectable surface.
Existing rest syntax, where otherwise admitted, discards unmatched observable
coordinates only; this amendment does not introduce a new rest-capture form or
ratify the separate open Record/Map/sequence rest contracts.

An all-hidden product admits an empty qualified pattern, such as `State()`
for ordered data or `State {}` for unordered data. It establishes membership
and observes no fields. This does not admit the same spelling as a construction
expression. Singleton variants, explicit empty constructors and all-hidden
payload constructors retain their distinct canonical identities.

### 3.3 Semantic and executable agreement

One canonical structural projection authority supplies observable coordinates,
component identities and specialized type evidence to matching, reflection,
static evaluation, coverage presentation and executable lowering. Product
observations retain DataComponentId; exact-variant observations retain
VariantFieldId and VariantId. A common structural reference may wrap these
identities without conflating them.

Physical storage offsets and getter selectors are not structural identities.
Static and runtime observations must agree, including expanded and generic
products and optimized/immediate representations. Unavailable required
component evidence blocks a checked observation; it must not silently remove
a child constraint or substitute a type.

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

Internal coverage and inhabitation proofs may retain complete structural domains,
canonical case identities and inaccessible component evidence. They are not
public witness descriptors. Diagnostics, IDE completion, missing-case edits and
generated match skeletons must consume an authority-filtered observable witness
or equivalent safe presentation. This includes nested witnesses, selector
spellings and counts: no hidden labels, types, arity or inaccessible cases may
leak through fallback formatting.

When several reachable exact cases have the same observable pattern, presentation
may coalesce them only where the resulting pattern is valid for the viewer and
its coverage is sound. Otherwise use an admitted family pattern or wildcard
when sound, or omit the suggestion. A generated edit must round-trip through
parsing and semantic resolution; it must not add a redundant or invalid arm.
Complete-state coverage proofs must not be weakened to achieve privacy.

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
| `DATA-DECOMP-NOMINAL` | Contextual and qualified nominal patterns observe the canonical projected shape, not constructors. |
| `DATA-DECOMP-LANES` | Ordered positional and labeled lanes remain distinct; unordered coordinates are FieldKeys. |
| `DATA-DECOMP-EMPTY` | An empty projected surface admits empty qualified decomposition independent of construction arity. |
| `DATA-OBSERVATION-CANONICAL` | Structural consumers share canonical component identities, authority and specialization evidence. |
| `DATA-WITNESS-PROJECTED` | Public witness presentation is authority-filtered independently of complete internal proofs. |
