# WIP — `Tuple`, `Record`, and `Pack`

**Targets:**

- `packages/universe/src/tuple.telos`
- `packages/universe/src/record.telos`
- `packages/universe/src/pack.telos`

**Status:** first production-shaped draft with one Record semantic blocker

## Shared product model

The recognized product types should teach one common rule:

```text
Tuple   ordered product
Record  key-addressed unordered product
Pack    ordered positional + labeled argument lanes
```

All three are `data` values: immutable, allocation-identity-free, and exact in their applied structural shape.

---

## `Tuple<***Es>`

### Module comment

````telos
//! Ordered heterogeneous product values.
//!
//! [`Tuple`] is an immutable fixed-shape product whose positional and labeled
//! element structure is part of its type.
````

### Type-pack classifiers

````telos
/// A positional pack of type-level element classifiers.
export intrinsic type data TypePack

/// A labeled pack of type-level element classifiers.
export intrinsic type data LabeledTypePack

/// A complete positional-and-labeled pack of type-level element classifiers.
export intrinsic type data CompleteTypePack
````

These are type-level shape carriers, not runtime collection types.

### Declaration comment

````telos
/// An immutable fixed-shape product of positional and labeled elements.
///
/// A tuple's type records its complete element shape: positional arity and
/// element types together with any labels and their element types.
///
/// Tuple order is semantic. Positional elements retain position, and labeled
/// elements retain their ordered labeled structure.
///
/// ## When to use
///
/// Use a tuple for a small fixed product whose ordered positional or local
/// labeled structure is sufficient. Use [`Record`] when fields are primarily
/// addressed by key and key order should not define semantic identity.
///
/// Use a nominal `data` declaration when the value's product shape should also
/// carry a domain-specific nominal type and associated behavior.
export intrinsic data Tuple<***Es>(***Es)
````

### Type projections

````telos
/// Positional element-type pack of this tuple.
intrinsic type Positionals: TypePack

/// Labeled element-type pack of this tuple.
intrinsic type Labeled: LabeledTypePack

/// Complete positional-and-labeled element-type pack.
intrinsic type Entries: CompleteTypePack

/// Union/type domain of values observable through runtime indexing.
intrinsic type Element: Type

/// Element type at compile-time index `I`.
intrinsic type At<I: Int>: Type

/// Tuple type formed by mapping type function `F` over this tuple shape.
intrinsic type Map<F: Type -> Type>: Type
````

`Element` needs final semantic verification before production promotion: the WIP uses deliberately conservative wording because heterogeneous element access may elaborate to a union or another computed type.

### Observation members

````telos
/// Returns the number of elements in this tuple.
size -> Int

/// Returns the positional portion of this tuple, preserving its exact
/// positional shape.
positionals -> Tuple<*Tuple<***Es>::Positionals>

/// Returns the labeled portion of this tuple, preserving labels and types.
labeled -> Tuple<**Tuple<***Es>::Labeled>

/// Returns the label at zero-based position `index` among labeled elements.
labelAt(_ index: Int) -> Symbol
````

### Indexed access

````telos
/// Returns the element at `i`, accepting negative indices from the end.
///
/// @returns The element when the normalized index is in range; otherwise
/// `None`.
at(_ i: Int) -> Option<Tuple<***Es>::Element>
````

Subscript syntax should retain its stronger raising behavior:

````telos
/// Retrieves an element by index, label, or range.
///
/// Negative indices count from the end. A range returns the selected tuple
/// slice.
///
/// @raises IndexError — When a positional index is out of range.
/// @raises KeyError — When a requested label is absent.
[_ key: Dynamic] -> Dynamic
````

### Iteration

````telos
/// Returns a fresh iterator over tuple elements in tuple order.
iter -> TupleIter<Tuple<***Es>, Tuple<***Es>::Element>
````

`TupleIter.next` should explicitly keep the sticky-exhaustion rule once Wave B's ownership issue is ratified.

### Equality/hash note

Tuple equality is ordered and label-sensitive. The current inherent `hash` member should not be described as `Hash` conformance until the project resolves the broader conditional/inherent-hash surface issue recorded as BLOCK-B1.

---

## `Record<**Fs>`

### Module comment

````telos
//! Immutable key-addressed structural records.
//!
//! [`Record`] is an unordered product whose field keys and field types form its
//! structural type.
````

### `RecordFields` / `FieldKey`

````telos
/// Type-level field row used to form a `Record` type.
export intrinsic type data RecordFields

/// Key types supported by structural record fields.
export type FieldKey = Symbol | String | Int | Bool
````

### Declaration comment

````telos
/// An immutable structural product whose fields are identified by keys.
///
/// A record's type records its field keys and field types. Record semantic
/// identity is key-based: source or enumeration order does not make two
/// otherwise identical record shapes different types or values.
///
/// An API may expose a deterministic field enumeration order for reflection,
/// rendering, or traversal. That order does not become part of record
/// coordinate identity merely because it is observable.
///
/// ## When to use
///
/// Use `Record` when named/keyed structural fields are the value's primary
/// interface. Use [`Tuple`] for an ordered fixed product, and use a nominal
/// `data` declaration when the same fields should carry a domain-specific
/// nominal identity and behavior.
export intrinsic data Record<**Fs> where Fs: RecordFields {
  **Fs
}
````

### `EmptyRecord`

````telos
/// The record type with no fields.
export intrinsic type EmptyRecord = Record<>
````

### Observation

````telos
/// Returns the number of fields in this record.
size -> Int

/// Returns the field label at enumeration position `index`.
labelAt(_ index: Int) -> Symbol

/// Returns the field key at enumeration position `index`.
keyAt(_ index: Int) -> FieldKey

/// Returns the value associated with `key`, or `None` when the key is absent.
get(_ key: FieldKey) -> Option<Record<**Fs>::Value>
````

Do not call the exposed order “semantic insertion order” in the root comment. If the API intentionally promises insertion-ordered enumeration, document that as an enumeration guarantee only after the implementation is reconciled with unordered record identity.

### Type projections

````telos
/// Complete field row of this record.
intrinsic type Fields: RecordFields

/// Value domain exposed by key-based runtime lookup.
intrinsic type Value: Type

/// Record type formed by mapping type function `F` over field types.
intrinsic type Map<F: Type -> Type>: Type
````

### Record logical order versus presentation order — resolved

Runtime product inspection confirms that Record maintains two distinct orders:

```text
logical_keys
  canonical key-sorted semantic/storage coordinates

presentation_to_logical
  source/presentation index -> canonical logical index
```

`RecordProductShape::from_presentation_keys` canonical-sorts logical keys and retains the source-order permutation separately. Equality/hash primitives use `logical_keys` and `rawLogicalValueAt`, so they operate on canonical logical coordinates rather than presentation order.

The staged unordered/key-based Record documentation is therefore consistent with the runtime implementation. `labelAt`/`keyAt` may still expose presentation order as an observation without making it part of semantic identity.

---

## `Pack<***Es>`

### Module comment

````telos
//! First-class positional and labeled argument packs.
//!
//! [`Pack`] preserves positional and labeled lanes as one heterogeneous value
//! for calls, generic abstractions, and structural decomposition.
````

### Declaration comment

````telos
/// A heterogeneous pack of positional and labeled values.
///
/// A pack models a complete argument shape while preserving its positional and
/// labeled lanes. Its applied type retains the corresponding element shape.
///
/// `PositionalPack<T>`, `LabeledPack<T>`, and `CompletePack<T>` are homogeneous
/// aliases used by APIs that constrain one or both lanes to element type `T`.
///
/// ## Relationship to `Tuple`
///
/// A [`Tuple`] is a general ordered product value. `Pack` specifically models
/// packed argument/decomposition lanes used by calls and type-level
/// abstractions. It is not a general-purpose growable sequence.
export intrinsic data Pack<***Es>(***Es)
````

### Homogeneous aliases

````telos
/// Positional-only pack whose elements are `T`.
export type PositionalPack<T: Type> = Pack<*: T>

/// Labeled-only pack whose values are `T`.
export type LabeledPack<T: Type> = Pack<**: T>

/// Complete positional-and-labeled pack whose values are `T`.
export type CompletePack<T: Type> = Pack<***: T>
````

### Lane views

````telos
/// Recursive view of a homogeneous positional pack.
export data PositionalPackView<T> {
  Empty
  Entry(_ value: T, _ rest: PositionalPack<T>)
}

/// Recursive view of a homogeneous labeled pack.
export data LabeledPackView<T> {
  Empty
  Entry(_ label: Symbol, _ value: T, _ rest: LabeledPack<T>)
}
````

### Core observations

````telos
/// Returns the number of positional values.
positionalSize -> Int

/// Returns the number of labeled values.
labeledSize -> Int

/// Returns the total number of values across both lanes.
size -> Int

/// Returns whether both lanes are empty.
isEmpty -> Bool

/// Returns a recursive view of the positional lane.
positionalView -> PositionalPackView<Dynamic>

/// Returns a recursive view of the labeled lane.
labeledView -> LabeledPackView<Dynamic>
````

## Product documentation rules

- Tuple and Pack are ordered products; Record is unordered/key-addressed.
- A label on Tuple does not turn it into Record semantics.
- Product shape is part of the exact applied type.
- Do not expose raw storage layout, flattening, boxing, native slot offsets, or runtime builder mechanics.
- `Unit = Tuple<>`; `Pack<>` and `Record<>` remain distinct exact types.
- Do not infer `Hash` capability from an inherent `hash` member until the conditional hash surface is reconciled.

## Review flags

- `RECORD-ORDER-RESOLVED`: runtime shapes canonicalize logical keys and keep presentation order as a separate permutation; unordered identity docs are supported.
- `CHECK-TUPLE-ELEMENT`: determine exact `Tuple<***Es>::Element` formation for heterogeneous/labeled tuples before finalizing that projection's wording.
- `CHECK-TUPLE-ORDER`: verify labeled tuple order is semantically part of tuple identity exactly as the recognized-product spec states.
- `CHECK-RECORD-ENUM`: decide whether public `labelAt`/`keyAt` promise insertion order, canonical key order, or another deterministic order.
- `CHECK-RECORD-VALUE`: verify exact meaning of `Record<**Fs>::Value` for heterogeneous rows.
- `CHECK-PACK-VIEWS`: current views erase element types to `Dynamic`; consider whether typed lane views are intended later.
- `NO-RECOGNITION-INTERNALS`: compiler recognition by canonical owner identity is language-spec material, not useful entry-point Telosdoc.