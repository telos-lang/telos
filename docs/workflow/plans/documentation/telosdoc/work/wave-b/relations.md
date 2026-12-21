# WIP — equality, hashing, and ordering contracts

**Targets:**

- `packages/universe/src/traits.telos`
- `packages/universe/src/ordering.telos`

**Status:** first production-shaped draft

## `Eq`

````telos
/// Describes values whose `==` operation is an equivalence relation.
///
/// Implementations must make `==` reflexive, symmetric, and transitive.
/// Generic algorithms and collections may rely on those laws.
///
/// Equality represents semantic equivalence, not necessarily object identity.
/// Two distinct [`Object`] values may compare equal while remaining distinct
/// under `===`.
///
/// Implement `Eq` only when `==` satisfies the full equivalence laws for every
/// value of the type.
export trait Eq {
  /// Tests whether this value is semantically equivalent to `other`.
  ==(_ other: Any) -> Bool
}
````

## `Hash`

````telos
/// Provides canonical key semantics for hash-based collections.
///
/// A `Hash` conformance carries two linked obligations:
///
/// - a canonical key-equivalence relation for the type's key domain;
/// - a hash function that gives equal hashes to key-equivalent values.
///
/// Key equivalence is distinct from ordinary `==` and exact sameness `===`.
/// A type can therefore be a lawful hash key even when its public `==` is not
/// an [`Eq`] equivalence relation.
///
/// The hash must remain stable while the value is stored as a key. Different
/// key-equivalence classes may still produce the same hash.
export trait Hash {
  /// Returns this value's hash code under its canonical key semantics.
  hash -> Int
}
````

### Important wording rule

Do not simplify this to “equal values hash equally.” The accepted hashing model deliberately separates:

```text
public ==        ordinary semantic equality
===              exact sameness
key equivalence  membership/duplicate relation used by hash collections
```

`Hash` is not a subtrait of `Eq`.

## `KeyEq`

````telos
/// Supplies explicit key equivalence when a `Hash` conformance cannot use a
/// lawful [`Eq`] relation.
///
/// `KeyEq` affects membership and duplicate detection in hash-keyed
/// collections. It does not redefine the type's ordinary `==` operation.
export trait KeyEq {
  /// Tests whether `other` belongs to the same canonical key-equivalence
  /// class.
  keyEquivalent(_ other: Any) -> Bool
}
````

## `Ordering`

### Module comment

````telos
//! Outcomes of three-way comparison.
//!
//! [`Ordering`] distinguishes less, equal, greater, and unordered pairs.
````

### Declaration comment

````telos
/// The outcome of a three-way comparison.
///
/// `Less`, `Equal`, and `Greater` describe an ordered pair. `Unordered`
/// represents a pair for which no ordering relation is defined.
///
/// [`PartialOrd`] may produce any of the four cases. [`Ord`] requires that
/// comparisons never produce `Unordered`.
export const native data Ordering {
  /// The left operand is strictly less than the right.
  Less

  /// The operands compare equal.
  Equal

  /// The left operand is strictly greater than the right.
  Greater

  /// The operands have no defined ordering relation.
  Unordered
}
````

### `reverse`

````telos
/// Reverses this comparison outcome.
///
/// `Less` becomes `Greater` and `Greater` becomes `Less`. `Equal` and
/// `Unordered` are unchanged.
reverse -> Ordering
````

## `PartialOrd`

````telos
/// Describes values with a possibly unordered three-way comparison.
///
/// `<=>` returns [`Ordering::Unordered`] when a pair does not participate in
/// one total order. The relational operators `<`, `<=`, `>`, and `>=` are
/// derived from the ordered outcomes.
///
/// Use `PartialOrd` when comparison is meaningful but some pairs may be
/// unordered. Use [`Ord`] only when every pair has a total ordering.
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
/// never produce `Ordering::Unordered`. An `Equal` comparison must agree with
/// the type's [`Eq`] relation.
///
/// Sorting, ordered collections, range operations, and min/max algorithms may
/// rely on this total-order contract.
export trait Ord
  where Self |= Eq + PartialOrd
{
  /// Returns the lesser of this value and `other`.
  min(_ other: Self) -> Self

  /// Returns the greater of this value and `other`.
  max(_ other: Self) -> Self

  /// Restricts this value to the inclusive range from `low` to `high`.
  clamp(_ low: Self, _ high: Self) -> Self
}
````

## `Bounded`

`Bounded` is useful but not part of the core equality/order law explanation. Keep it compact:

````telos
/// Provides the lowest and highest values of a bounded value domain.
export trait Bounded {
  /// The domain's lowest value.
  Self.min -> Self

  /// The domain's highest value.
  Self.max -> Self
}
````

## Review flags

- `CHECK-HASH-SURFACE`: current concrete types sometimes expose `hash` without an obvious `impl Hash`; production migration must distinguish an inherent runtime hash member from actual `Hash` evidence.
- `CHECK-ORD-LAWS`: confirm the final accepted ordering spec requires only totality + `Eq` agreement here, or whether additional law language (transitivity/antisymmetry) should be stated explicitly.
- `CHECK-FLOAT`: a short `Unordered` example using NaN is useful only if float comparison behavior remains exactly ratified; no example is required for the type comment.
- `NO-HASH-QUALITY-PROMISE`: do not make distribution-quality claims stronger than the public contract.
- `NO-WITNESS-JARGON`: the docs can say a conformance supplies key semantics; they do not need compiler/runtime witness terminology.