# Hashing and key equivalence

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: `Hash`, `KeyEq`, canonical keyed-collection equivalence,
hash/equivalence agreement, and hash-bound collection admission.

## `Hash`

```telos
trait Hash {
  hash -> Int
}
```

`Hash` is not a subtrait of `Eq`. This is intentional: a type may have a
lawful stable key relation even when its public `==` is not an `Eq`
equivalence.

**HASH-NO-EQ-SUPER.** `Hash` has no `Eq` supertrait.

## Canonical key evidence

A `Hash` witness carries two inseparable semantic obligations:

1. a canonical key-equivalence relation for the witness's key domain;
2. a hash function that gives equal hashes to key-equivalent values.

Public `==`, `===`, and key equivalence are therefore separate relations.

When a user-defined `Hash` cannot use a lawful `Eq` witness as its key
relation, it supplies the companion capability:

```telos
trait KeyEq {
  keyEquivalent(_ other: Any) -> Bool
}
```

The runtime/collection implementation consumes the paired evidence; `KeyEq`
is not a supertrait of `Hash`.

**HASH-AGREE.** Key-equivalent values have equal key hashes.

## Numeric keys

Numeric key evidence follows SameValueZero-style keyed semantics: NaN values
occupy one key class and signed zeroes occupy one key class. This keyed
equivalence does not alter ordinary floating-point `==`.

## Hash-keyed collections

The current persistent and mutable hash collections are statically bounded:

```telos
Map<K |= Hash, V>
MutMap<K |= Hash, V>
Set<T |= Hash>
MutSet<T |= Hash>
```

Lookup first asks the witness whether a query belongs to the key domain and
then uses canonical key equivalence. It does not substitute ordinary `==`.

A `Dynamic` value does not itself constitute static `Hash` evidence; code
must cross an explicit checked/narrowed boundary before satisfying a
`Hash`-bounded generic parameter.

## Surface placement

`hash` is not a universal `Any` member in the accepted object model.
Hashability is a capability. Identity-bearing objects use the class-tower
identity-hash mechanism only when their effective equality/hash contract makes
that witness lawful.

Data hashing and class identity hashing are opted into explicitly with
`deriving Hash`, specified by [Derived conformance](derivation.md).
Requesting `Hash` never requests `Eq`.

## Mutable values

Mutable hash collections do not become `Hash` merely because their elements
or entries are hashable. In particular, `MutMap` and `MutSet` are
identity-bearing mutable peers and never use their mutable contents as a stable
hash-key witness.

## Normative invariants

| ID | Rule |
|---|---|
| HASH-NO-EQ-SUPER | Hash does not imply Eq |
| HASH-AGREE | key-equivalent values hash equally |
| KEY-NO-EQ-CONFLATION | public equality, egal, and key equivalence are distinct |
| KEY-HASH-BOUND | canonical hash-keyed collections require Hash evidence |
| KEY-NO-DYNAMIC-EVIDENCE | Dynamic alone does not discharge a Hash bound |
| HASH-NOT-UNIVERSAL | hash is capability-gated rather than an Any member |
