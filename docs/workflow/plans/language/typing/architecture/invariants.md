# Invariants

These are implementation invariants derived from the normative specifications and current architecture.

## I1 — One semantic identity

A type's meaning is independent of:

- source spelling;
- source member order;
- process-local intern ID;
- descriptor allocation identity;
- artifact-local pool index;
- import relocation target.

Any layer that needs identity must either consume canonical semantic identity or use a representation proven equivalent to it.

## I2 — Equality/hash lawfulness

For every supported closed TypeForm:

```text
equal(a, b) == true  =>  hash(a) == hash(b)
```

This includes proper types, arrow-kinded forms, applied forms, unions, intersections, tuples/records/callables where reified, imported forms, and runtime overlays.

## I3 — Equality is not proper-type equivalence

`TypeForm ==` applies across kinds. `isEquivalent(to:)` is a proper-type relation. Do not merge their dispatch, domains, or artifact opcodes.

## I4 — Intersection is a GLB, not a bag of tags

The semantic obligations are T0500–T0515. An explicit intersection node is a representation of that meaning, not the meaning itself.

## I5 — Unknown is not false

Blocked, symbolic, dynamic, cancelled, budget-exhausted, or internal-failure outcomes must not be coerced to semantic disproof.

## I6 — Canonicalization is conservative and terminating

Canonicalization may use proven semantic relations, but it must not:

- infer disjointness from lack of subtype evidence;
- distribute exponentially merely for structural normal form;
- depend on cache warmth;
- depend on source order or process-local IDs.

## I7 — Fundamental variants are representation-wide changes

Adding a variant to `TypeData`, `LocalType`, `TypeNode`, `ScopedTypeData`, or runtime overlay requires a consumer audit covering:

- traversal;
- substitution;
- free-variable/occurrence analysis;
- proofs;
- relation;
- identity/hash;
- display;
- artifacts;
- roots/relocation;
- reflection;
- membership;
- environment materialization.

## I8 — Static execution lanes are explicit

A kinded semantic result and a first-class `TypeForm` value are related but distinct. Every transition is checked and representable in portable static operational semantics.

## I9 — Compiler intrinsics require exact callable authority

No lowering is selected because the source token happens to be `==`, `hash`, `|`, `&`, `isSubtype`, or `isEquivalent`.

## I10 — One membership kernel

Every executable membership surface answers the same semantic question. Surface-specific optimizations may short-circuit or statically discharge work but may not redefine membership.

## I11 — Runtime testability is stronger than subtype knowledge

`T <: B` does not imply that `T` can be tested against arbitrary runtime values. `TestOf<B>` requires complete runtime membership evidence.

## I12 — Runtime type values are closed

Runtime reification cannot contain unresolved generic parameters, unresolved projections, `Self`, or Dynamic.

## I13 — Artifacts preserve meaning across relocation

Serialization/import may change local IDs but not semantic identity, kinds, proof structure, membership meaning, or executable operation authority.

## I14 — Malformed artifacts fail closed

Artifact validation never "repairs" an untrusted malformed graph into a different semantic object unless the wire contract explicitly defines normalization on import.

## I15 — Resource limits are semantic-neutral

Cancellation/budget/size/depth limits may stop a query; they cannot change the answer into a different semantic fact.

## I16 — Generated state follows source/schema state

Generated native surfaces and Universe artifacts are derivative. They must not become the source of truth or mask stale source.
