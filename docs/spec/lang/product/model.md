# Data product model

Status: **authoritative for Telos NEXT**, ratified 2026-11-29.

## 1. Core value law

A product-shaped `data` declaration introduces a nominal, transparent,
shallowly immutable `Value`.

Its complete semantic instance state consists exactly of its declared structural
components. A `data` value has no independent field, cache, hidden object slot,
or other nonstructural instance state.

Runtime metadata used for dispatch, GC, reification, or optimization is not
semantic instance state.

A data value is semantically determined by:

1. its exact applied data type; and
2. the complete values of its structural components.

Physical allocation, storage offsets, boxing, scalar replacement, sharing, or
rematerialization do not participate in language-level identity.

## 2. Product topology

A product has exactly one coordinate topology:

- **ordered product** — components are identified by ordinal coordinate;
- **unordered product** — components are identified by `FieldKey`.

There are no mixed products.

Parenthesized `data D(...)` is ordered. Braced product `data D { ... }` is
unordered.

For:

```telos
data Point(_ x: Float, _ y: Float)
```

the coordinates are `0` and `1`.

For:

```telos
data Person {
  name: String
  age: Int
}
```

the coordinates are `#name` and `#age`. Source order remains declaration and
initialization metadata; it is not unordered coordinate identity.

## 3. Complete structural state

Component identity is independent of:

- whether a getter is synthesized;
- getter visibility;
- constructor label or position;
- whether a constructor default exists;
- logical backing-slot spelling;
- physical storage;
- declaration-body behavior.

A slot-only component is therefore just as structural as a publicly projected
component.

For an ordered product, structural components declared in the parenthesized header
come first. Any intrinsic structural components declared in its body follow them in
body declaration order. The complete ordinal sequence contains both.

For an unordered product, every component declaration in the braced product body is
a keyed structural coordinate.

## 4. Data properties

Product `data` is:

- **nominal** — declaration identity is part of exact type identity;
- **transparent** — the language knows the complete structural state;
- **shallowly immutable** — structural bindings cannot be replaced after
  construction;
- **allocation-identity-free** — allocation is not observable identity;
- **non-inheritable** — a data type cannot serve as a superclass;
- **representation-closed** — behavior and `impl` cannot add instance state;
- **behavior-extensible** — authorized inherent behavior may be declared without
  changing representation.

Transparency does not imply that every component is publicly projectable.
Projection authority is specified separately.

## 5. Exactness, equality, and hashing

For product `data`, `===` compares:

1. exact applied data type identity; then
2. every corresponding structural component recursively by `===`.

Slot-only and non-public components participate exactly like public components.

Structural `==` and derived `Eq`/`Hash`, where available, likewise operate on
complete structural state unless explicitly replaced by separately permitted
behavior. Unordered correspondence is by `FieldKey`, never source position.

No equality or hashing operation may distinguish semantically equal values merely
because their physical representations differ.

## 6. Generic and nullary data

Every generic argument participates in exact applied type identity, including
phantom arguments.

A nullary exact applied data type has exactly one semantic value. This singleton
law does not require one heap allocation.

## 7. Product/sum classification

A braced `data` declaration is classified by its structural declarations:

- component declarations form an unordered product;
- variant declarations form a closed sum.

A declaration cannot mix unordered product components and sum variants.

Exact variant payloads are products and obey the product laws applicable to their
payload topology. Sum-root semantics are specified in
[sums-and-variants.md](sums-and-variants.md).

## 8. Representation freedom

A conforming implementation may flatten, box, scalar-replace, intern, share,
rematerialize, or otherwise optimize data representation provided all language
semantics remain unchanged, including construction evaluation order, exact type,
component values, behavior, reflection boundaries, and equality.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-STATE-COMPLETE` | Structural components are the complete semantic instance state. |
| `DATA-NO-NONSTRUCTURAL-STATE` | Data has no independent nonstructural instance state. |
| `DATA-ONE-TOPOLOGY` | Every product is exactly ordered or unordered. |
| `DATA-ORDERED-COORD` | Ordered identity uses ordinal coordinates. |
| `DATA-ROW-COORD` | Unordered identity uses `FieldKey`. |
| `DATA-COMPONENT-INDEPENDENT` | Getter/constructor/storage choices do not define component identity. |
| `DATA-SHALLOW-IMMUTABLE` | Structural bindings cannot be replaced after publication. |
| `DATA-EXACT-COMPLETE` | Exactness uses exact type plus complete structural state. |
| `DATA-REPRESENTATION-FREE` | Physical representation is not language-level identity. |
