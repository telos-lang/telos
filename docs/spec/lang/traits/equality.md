# Equality

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the `Eq` capability and the distinction among ordinary
equality, identity/egal, and key equivalence.

## Universal equality

`Any` supplies the ordinary equality selector:

```telos
==(_ other: Any) -> Bool
```

Every value may therefore be compared with `==`. The existence of that route
does not imply that the receiver's equality is a mathematical equivalence
relation suitable for generic algorithms.

## `Eq`

```telos
trait Eq {
  ==(_ other: Any) -> Bool
}
```

`T |= Eq` asserts that the effective `==` for values of `T` is reflexive,
symmetric, and transitive over its semantic domain.

Telos does not define a separate `PartialEq` capability. Values may still have
ordinary `==` without conforming to `Eq`.

**EQ-LAW.** `Eq` adds a law to an existing equality route; it does not create
the route.

## Egal is separate

`===` is the compiler-owned total egal/identity operation specified by the
[class tower](../objects/class-tower.md). It is not the witness of `Eq`, and
`Eq` does not redefine `===`.

Likewise, keyed-collection equivalence is distinct from public `==`; see
[Hashing and key equivalence](hashing.md).

## Derivation

`Eq` is never implied by declaration shape. Data and identity-bearing
classes obtain it only by an explicit `deriving Eq` request, specified by
[Derived conformance](derivation.md); a derived witness must still satisfy
the law above, so for example a component of type `Float` (whose `==` is not
reflexive for NaN) leaves the request unsatisfied.
