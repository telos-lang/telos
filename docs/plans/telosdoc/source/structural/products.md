# Planned Telosdoc — structural products

Structural products are central to Telos signatures, argument packs, destructuring, records, and reflective call shapes. Their documentation should teach **shape**, **ordering**, and **type precision** without exposing storage layout.

## `Tuple<***Es>`

````telos
/// An immutable fixed-shape product of positional and labeled elements.
///
/// A tuple's type records its complete element shape: the number and types of
/// positional elements together with the labels and types of labeled
/// elements.
///
/// ```telos
/// let point = (10, 20)
/// let user = (id: 42, name: "Ada")
/// ```
///
/// Tuple shape is part of the type. Two tuples with different arity, labels,
/// or element types therefore have different tuple types even when their
/// runtime values happen to resemble each other.
///
/// ## When to use
///
/// Use a tuple for a small fixed group of values whose positional or local
/// labeled structure is sufficient. Use [`Record`] when named fields are the
/// primary structural interface and key-based record operations are useful.
export intrinsic data Tuple<***Es>(***Es)
````

High-value members:

````telos
/// Returns the number of elements in this tuple.
size -> Int

/// Returns the positional portion of this tuple, preserving its exact
/// positional element types.
positionals -> Tuple<*Tuple<***Es>::Positionals>

/// Returns the labeled portion of this tuple, preserving labels and types.
labeled -> Tuple<**Tuple<***Es>::Labeled>
````

## Tuple type projections

````telos
/// The positional element-type pack of this tuple.
intrinsic type Positionals: TypePack

/// The labeled element-type pack of this tuple.
intrinsic type Labeled: LabeledTypePack

/// The complete positional-and-labeled element-type pack.
intrinsic type Entries: CompleteTypePack

/// The element type at compile-time index `I`.
intrinsic type At<I: Int>: Type
````

These comments should stay compact. The `Tuple` comment already establishes that the shape is part of the type; projection members merely name pieces of that shape.

## `Record<**Fs>`

````telos
/// An immutable structural product whose fields are identified by keys.
///
/// A record's type records its field keys and field types. Field order is
/// preserved for presentation and traversal, while field lookup is performed
/// by key.
///
/// ```telos
/// let user = { id: 42, name: "Ada" }
/// ```
///
/// Records compare structurally by their field keys and corresponding values;
/// they do not acquire identity from a particular allocation.
///
/// ## When to use
///
/// Use a record when named structural fields are part of the value's public
/// shape. Use [`Tuple`] for primarily positional fixed products, and use a
/// nominal `data` declaration when the shape should also carry a named
/// domain type and associated behavior.
export intrinsic data Record<**Fs> where Fs: RecordFields {
  **Fs
}
````

High-value members:

````telos
/// Returns the number of fields in this record.
size -> Int

/// Returns the value associated with `key`, or `None` when the key is absent.
get(_ key: FieldKey) -> Option<Record<**Fs>::Value>

/// Returns the key at insertion-ordered field position `index`.
keyAt(_ index: Int) -> FieldKey
````

## `Pack<***Es>`

````telos
/// A first-class heterogeneous pack of positional and labeled values.
///
/// Packs model complete argument lists and other structural sequences where
/// positional and labeled components must remain available as one value.
/// Their type retains the corresponding element shape.
///
/// `PositionalPack<T>`, `LabeledPack<T>`, and `CompletePack<T>` provide
/// homogeneous aliases for common pack constraints.
///
/// ## Relationship to `Tuple`
///
/// A tuple is a general immutable product value. A pack specifically models
/// packed positional/labeled lanes used by calls, generic abstractions, and
/// structural decomposition. Do not use `Pack` merely as a general-purpose
/// growable sequence.
export intrinsic data Pack<***Es>(***Es)
````

## `TypePack`, `LabeledTypePack`, and `CompleteTypePack`

````telos
/// A positional pack of type-level element classifiers.
export intrinsic type data TypePack

/// A labeled pack of type-level element classifiers.
export intrinsic type data LabeledTypePack

/// A complete positional-and-labeled pack of type-level element classifiers.
///
/// This form is used when an API must preserve the full type-level shape of
/// an argument or product pack.
export intrinsic type data CompleteTypePack
````

## Structural-product editorial rules

- Never describe physical field offsets, tuple flattening, boxing, or runtime product storage in public type comments.
- Make **shape is part of the type** explicit for `Tuple`, `Record`, and `Pack`.
- Distinguish the three product choices by developer intent: tuple = compact fixed product; record = key-addressed structural fields; data = nominal declared-state value.
- Keep insertion/presentation order distinct from semantic identity where the implementation does so.
- Do not document internal `raw*` accessors as if they were public product semantics.
- Type-pack projections deserve concise definitions, not tutorials; the parent structural declaration owns the mental model.