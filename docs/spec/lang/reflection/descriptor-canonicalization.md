# Descriptor canonicalization

Status: **authoritative for Telos NEXT**, promoted 2026-11-29 from ratified buildwork and reconciled with the canonical semantic-type/artifact implementation.

This document owns representation-level canonicalization of reified semantic type descriptors. It does not define a second type algebra: semantic equivalence, subtype relations, union/intersection laws, and type formation remain owned by the Telos type system.

## 1. Canonical semantic identity

Runtime and artifact type metadata use canonical semantic nodes plus stable structural fingerprints.

- **DESC-EQUIVALENCE-SEMANTIC.** Semantic type equivalence is defined by the canonical type relation, not pointer identity or descriptor allocation identity.
- **DESC-INTERN-REPRESENTATION.** Process-local intern handles identify canonical representations within their owning arena.
- **DESC-INTERN-NOT-PORTABLE.** A process-local numeric type handle is not a durable semantic identity.
- **DESC-DESCRIPTOR-VALUE.** Materialized `TypeDescriptor` data denotes semantic type structure; recreating the wrapper does not create another type.

## 2. Canonical construction

Composite descriptor values are formed through the canonical type/descriptor formation path rather than by ad-hoc subsystem-specific normalization.

The same canonical structure must be used by:

- checker type formation;
- runtime reification;
- reflection materialization;
- artifact import/export;
- generic instantiation;
- static-value/type metadata.

Unsupported or non-canonical runtime forms fail closed rather than fabricating approximate descriptors.

## 3. Unions and intersections

Canonical union/intersection formation applies the type system's identities and deterministic ordering.

For intersections, representative reductions include:

```text
A & Any   = A
A & Never = Never
A & A     = A
A & B     = A      when A <: B
```

Nested same-kind nodes are flattened; redundant members are removed; zero/one-member results are represented by the corresponding identity/member rather than a degenerate multi-member node.

Member ordering is deterministic and semantic. It must not depend on source order, display text, memory address, process-local intern IDs, or binder spelling.

Canonicalization is not required to perform pathological distributive expansion merely to force every semantically equivalent type into one syntactic normal form. Semantic equivalence remains the authority.

## 4. Generic binders

Generic binder identity is semantic:

```text
declaration parameter  -> owner declaration + parameter index
callable binder        -> binder depth + canonical parameter index
```

Source names are metadata only.

Therefore alpha-equivalent callable contracts such as:

```telos
f<T>(_ x: T) -> T
f<U>(_ x: U) -> U
```

have the same canonical callable type structure.

Bounds in canonical descriptors are normalized independently of source spelling/order where the semantic bound set is equivalent.

## 5. Structural fingerprints

Durable artifacts use stable structural fingerprints, not process-local IDs.

A structural fingerprint is:

- deterministic for the same canonical semantic structure;
- based on stable child fingerprints/identities;
- independent of process-local allocation/intern order;
- versioned by artifact/schema compatibility where representation changes affect durability.

Fingerprints accelerate equality/change detection but do not replace semantic validation when a relation requires more than structural equality.

## 6. Singleton descriptors

`TypeDescriptor::Singleton(value)` is valid only for static values admitted by the canonical static-value representation.

Singleton descriptor identity uses canonical static-value identity/content semantics. Arbitrary live Object identity is not smuggled into portable type descriptors.

## 7. Caching and lifetime

Interners and relation caches are implementation resources, not language-global immortal tables.

- canonical nodes may be shared;
- descriptor wrappers may be weakly cached/recreated;
- relation caches may be bounded and evictable;
- world-sensitive relation results must be world-scoped/guarded;
- viewer-sensitive projections must include viewer authority in their cache key/guard.

No cache policy may change semantic equality, reflection authority, or descriptor meaning.

## Invariants

| ID | Rule |
|---|---|
| DESC-EQUIVALENCE-SEMANTIC | semantic relation, not pointer identity, defines type equivalence |
| DESC-INTERN-REPRESENTATION | intern handles identify canonical representations within an owner |
| DESC-INTERN-NOT-PORTABLE | process-local type IDs are not durable identities |
| DESC-CANONICAL-CONSTRUCTION | all descriptor producers use the canonical formation path |
| DESC-BINDER-SEMANTIC | binder identity is scope/position, not source name |
| DESC-ALPHA | alpha-renaming does not change canonical callable type identity |
| DESC-FINGERPRINT-STABLE | durable fingerprints are deterministic and process-order independent |
| DESC-SINGLETON-STATIC | singleton descriptors contain only canonically representable static values |
| DESC-CACHE-NOT-SEMANTICS | cache/interner lifetime policy does not alter semantics |
