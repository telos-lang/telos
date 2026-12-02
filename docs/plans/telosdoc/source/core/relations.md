# Planned Telosdoc — core relation traits

## `Eq`

````telos
/// Describes values with an equivalence relation.
///
/// Implementations must make `==` reflexive, symmetric, and transitive.
/// Generic algorithms and collections may rely on those laws.
///
/// Equality represents semantic equivalence, not necessarily object identity.
/// Two distinct [`Object`] instances may compare equal while remaining
/// distinct under `===`.
///
/// Implement `Eq` only when the type's `==` operation satisfies the full
/// equivalence laws for every value of the type.
export trait Eq {
  /// Tests whether this value is semantically equivalent to `other`.
  ==(_ other: Any) -> Bool
}
````

## `Hash`

````telos
/// Provides canonical key semantics for hash-based collections.
///
/// A `Hash` conformance carries two obligations: a key-equivalence relation
/// for the type's key domain and a hash function that gives equal hashes to
/// key-equivalent values.
///
/// Key equivalence is distinct from both ordinary `==` and exact sameness
/// `===`. A type may therefore be a lawful hash key even when its public `==`
/// is not an [`Eq`] equivalence relation.
///
/// The hash must remain stable while the value is stored as a key. Unequal
/// key classes may still collide.
export trait Hash {
  /// Returns this value's hash code under its canonical key semantics.
  hash -> Int
}
````

## `KeyEq`

````telos
/// Supplies explicit key equivalence when a `Hash` conformance cannot use a
/// lawful [`Eq`] relation.
///
/// `KeyEq` affects keyed collection membership and duplicate detection; it
/// does not redefine the type's ordinary `==` operation.
export trait KeyEq {
  /// Tests whether `other` belongs to the same canonical key class.
  keyEquivalent(_ other: Any) -> Bool
}
````

## `PartialOrd`

````telos
/// Describes values with a possibly unordered three-way comparison.
///
/// `PartialOrd` provides the primitive `<=>` comparison used to derive the
/// relational operators `<`, `<=`, `>`, and `>=`. A comparison may produce
/// `Ordering::Unordered` when the operands do not participate in one total
/// order.
///
/// Use `PartialOrd` when ordering is meaningful but some pairs may be
/// unordered. Use [`Ord`] when every pair has a total ordering.
export trait PartialOrd {
  /// Compares this value with `other`.
  ///
  /// @returns `Less`, `Equal`, `Greater`, or `Unordered` according to the
  /// comparison.
  <=>(_ other: Self) -> Ordering
  ...
}
````

## `Ord`

````telos
/// Describes a total ordering consistent with semantic equality.
///
/// Every pair of values must compare as less, equal, or greater; `<=>` must
/// never produce `Ordering::Unordered`. An `Equal` result must agree with the
/// type's [`Eq`] relation.
///
/// Generic sorting, ordered collections, range operations, and min/max
/// algorithms may rely on this contract.
export trait Ord
  where Self |= Eq + PartialOrd
{
  ...
}
````

## Editorial notes

- Trait comments should document laws because the laws are the actual contract generic consumers depend on.
- Avoid implementation-centric language such as “witness” or “dictionary”; those mechanisms are irrelevant to implementers of ordinary Telos types.
- `Hash` should teach that a conformance carries canonical key equivalence as well as a hash function; public `==`, `===`, and keyed equivalence are distinct relations.
- `KeyEq` needs a short companion comment because it exists specifically for types whose lawful key relation is not their public `Eq` relation.
- `PartialOrd` versus `Ord` should be explained as a choice, not just an inheritance relation.