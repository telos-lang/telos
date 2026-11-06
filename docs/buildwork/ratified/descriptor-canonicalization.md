# Descriptor canonicalization

Status: ratified within the future proposal on 2026-11-06.

This document defines canonical formation of reified descriptor values. It does
not define a second type algebra. Semantic equivalence, subtyping, and union and
intersection laws remain owned by the canonical Telos type system. Descriptor
construction normalizes through that authority before interning
([reified-types.md](reified-types.md)).

## Canonical representation

- **DESC-INTERN-REPRESENTATION.** A `TypeId` identifies one interned canonical
  descriptor representation.
- **DESC-EQUIVALENCE-SEMANTIC.** Semantic type equivalence is defined by the
  canonical type relation, not by pointer or intern-node equality alone.
- **DESC-CANONICAL-UNIQUE.** Within a fragment whose canonicalizer is complete,
  semantically equivalent values normalize to the same descriptor
  representation and therefore the same `TypeId`.
- **DESC-INTERN-NOT-PROOF.** Outside such fragments, distinct canonical
  representations may still be semantically equivalent. Intern-node identity
  is not a substitute for semantic equivalence unless the relevant fragment
  guarantees canonical completeness.

## Intersections

Every stored `TypeDescriptor::Intersection` is canonical and normalized.

- **DESC-INTERSECTION-NORMAL.** All intersection descriptors use the canonical
  type-algebra normalizer.
- **DESC-INTERSECTION-FLAT.** An intersection never directly contains another
  intersection.
- **DESC-INTERSECTION-IDENTITIES.** Formation applies the existing identities:

  ```text
  A & Any   = A
  A & Never = Never
  A & A     = A
  A & B     = A, when A <: B
  ```

- **DESC-INTERSECTION-CARDINALITY.** After normalization, zero members become
  `Any`/`Top`, one member is represented directly, and two or more members use
  `TypeDescriptor::Intersection`.
- **DESC-INTERSECTION-ORDER.** Members are ordered by deterministic semantic
  descriptor fingerprint, never source order, display text, memory address,
  source binder names, or process-local allocation IDs.
- **DESC-NO-DISTRIBUTIVE-EXPANSION.** Formation does not require distributing
  intersection over union. Semantic equivalence may be broader than one eager
  structural representation where full normalization would be pathological.

For example, when no stronger subtype reduction applies, `A & B`, `B & A`,
`A & A & B`, and `A & Any & B` have one normalized representation.

## Generic binders

- **DESC-BINDER-SEMANTIC.** A generic binder's semantic identity is its scope
  and canonical position. Source names such as `T` and `U` are metadata only.
- **DESC-ALPHA.** `f<T>(_ x: T) -> T` and `f<U>(_ x: U) -> U` have the same
  canonical callable descriptor.
- **DESC-BINDER-SCOPE.** Nested binders and shadowing use an unambiguous
  canonical identity, such as binder depth plus parameter index. Its concrete
  implementation representation is not prescribed here.
- **DESC-BOUND-NORMAL.** Bounds are normalized and canonically ordered wherever
  source order is nonsemantic. Thus `T |= Hash, T <: Value` and `U <: Value,
  U |= Hash` do not differ solely by binder spelling or bound order.
- **DESC-SOURCE-NAME-METADATA.** Source parameter names remain available in
  declaration/reflection metadata. They do not participate in callable type
  identity, route-set equality, protocol equality, or canonical route ordering.

## Semantic fingerprints

`DescriptorFingerprint` is a buildwork concept, not necessarily a Telos-visible
type.

- **DESC-FINGERPRINT-DETERMINISTIC.** The same normalized semantic
  representation has the same fingerprint.
- **DESC-FINGERPRINT-NO-SOURCE-NAME.** A fingerprint excludes generic source
  binder names and source-order accidents.
- **DESC-FINGERPRINT-NO-RUNTIME-ID.** A fingerprint excludes pointer addresses,
  session-local interner numbers, and runtime object allocation identity.
- **DESC-FINGERPRINT-ORDERING.** `ROUTE-CANONICAL` may use the fingerprint as a
  stable tie-breaker for otherwise unordered canonical arm packs
  ([route-sets.md](route-sets.md)). A durable artifact fingerprint uses an
  explicitly portable encoding; it does not persist an in-memory `TypeId`.

## Singleton descriptors

A singleton descriptor may be formed only from a canonical static semantic
value admitted by the static-value subsystem.

- **DESC-SINGLETON-STATIC.** Arbitrary runtime values cannot form singleton
  type descriptors.
- **DESC-SINGLETON-NO-PROMOTION.** `TypeDescriptor.of(v)` does not create a
  singleton descriptor merely because the concrete runtime value is known;
  for example, `TypeDescriptor.of(3) == Int`.
- **DESC-SINGLETON-CANONICAL.** Interning keys singleton payloads by canonical
  static-value identity, not arbitrary runtime `Any` representation. An
  implementation may use `Singleton(StaticValueId)` internally while
  reflective projection materializes a Telos value.
- **DESC-SINGLETON-NO-HEAP-CAPTURE.** A singleton descriptor never retains an
  arbitrary mutable runtime object graph.
- **DESC-SINGLETON-PORTABLE.** Only static values with portable artifact
  encodings may be persisted in portable compiled artifacts. Session-local
  static values, if supported, remain nonportable.

Conceptually, `Singleton(mutableList)`, `Singleton(openFile)`, and
`Singleton(arbitraryClosure)` are invalid. `Singleton(#render(_))` and a
canonical static symbol are valid where the static-value subsystem admits
them.

## Complexity and artifacts

- **DESC-NORMALIZATION-BOUNDED.** Normalization terminates for supported
  descriptor fragments and does not require exponential distributive
  expansion. Subtype-redundancy elimination may use memoized semantic relation
  queries. If a future explicit budget is exhausted, the normalizer must not
  assert an incorrect equivalence.
- Portable artifacts encode descriptor payloads portably. Process-local
  interner IDs and runtime identities are not artifact identities.

## Examples and future tests

Future implementation tests should verify:

- alpha-equivalent callable descriptors and reordered equivalent bounds
  intern identically;
- intersection permutations, duplicates, `Any`, and known redundant
  supertypes normalize as specified without distributive expansion;
- arbitrary runtime heap values are rejected as singleton payloads, while
  admitted static values use canonical identity;
- fingerprints are stable across source binder renaming and do not depend on
  process-local IDs;
- session-local static values cannot enter portable artifacts.
