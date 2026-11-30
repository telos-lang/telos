# Data product model

Status: **authoritative for Telos NEXT**, ratified 2026-11-29; amended 2026-11-30.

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
- **concrete-leaf** — a concrete data declaration cannot serve as a superclass;
- **representation-closed** — behavior and `impl` cannot add instance state;
- **behavior-extensible** — authorized inherent behavior may be declared without
  changing representation.

A product `data` may name a state-free abstract Data-stratum base as its nominal
superclass under the restrictions in [Class tower](../objects/class-tower.md). Such
a superclass contributes behavior and nominal subtype identity only; it contributes
no structural coordinates or storage.

Transparency does not imply that every component is publicly projectable.
Projection authority is specified separately.

## 5. Nominal abstract Data bases

Reusable nominal value behavior may be factored into a state-free abstract base:

```telos
abstract base class EntityValue is Data {
  abstract id -> EntityId

  displayId -> String = id.toString()
}

data Customer is EntityValue {
  id: EntityId
  name: String
}
```

`EntityValue` contributes no component, slot, constructor input, or storage.
`Customer` owns its complete structural state. Its synthesized final `id` getter
may satisfy the inherited abstract getter requirement under ordinary member
compatibility rules.

A concrete product `data` remains a nominal leaf: it may inherit from a permitted
abstract Data base but may not itself be subclassed or marked `base`.

Structural reuse is not performed through the superclass chain. Reusable fields and
tuple/record shapes use [product shape composition](composition.md) with
`*`, `**`, and `***`.

Sum roots do not select these bases; they remain under `SumData` with their
compiler-owned closed variant hierarchy.

## 6. Exactness, equality, and hashing

For product `data`, `===` compares:

1. exact applied data type identity; then
2. every corresponding structural component recursively by `===`.

Slot-only and non-public components participate exactly like public components.

Structural `==` and derived `Eq`/`Hash`, where available, likewise operate on
complete structural state unless explicitly replaced by separately permitted
behavior. Unordered correspondence is by `FieldKey`, never source position.

No equality or hashing operation may distinguish semantically equal values merely
because their physical representations differ.

## 7. Generic and nullary data

Every generic argument participates in exact applied type identity, including
phantom arguments.

A nullary exact applied data type has exactly one semantic value. This singleton
law does not require one heap allocation.

## 8. Product/sum classification

Braced `data D { ... }` uses whole-body semantic classification.

The parser may encounter component-shaped declarations such as `name: T` before it
knows whether the complete body contains a variant. Those declarations are therefore
formed initially as neutral component-shaped body entries.

After the body is parsed:

- if no variant declaration exists, component-shaped entries are concrete
  unordered-product components;
- if at least one variant exists, the declaration is a closed sum and
  component-shaped entries before the first variant are root structural
  requirements, not product state;
- a component-shaped root entry after the first variant is invalid;
- an empty braced declaration remains a nullary unordered product.

Concrete unordered-product components and variants therefore never coexist
semantically. The same component-shaped source grammar is interpreted according to
the declaration's whole-body product/sum classification.

Exact variant payloads are products and obey the product laws applicable to their
payload topology. Sum-root structural requirements are contracts over those
case-owned products and do not make the sum root a Product.

Detailed classification, phase ordering, and root structural requirements are
specified in [sums-and-variants.md](sums-and-variants.md).

## 9. Representation freedom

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
| `DATA-CONCRETE-LEAF` | A concrete data declaration cannot be subclassed. |
| `DATA-BASE-NO-STATE` | A permitted abstract Data-stratum superclass contributes no structural state. |
| `DATA-EXACT-COMPLETE` | Exactness uses exact type plus complete structural state. |
| `DATA-REPRESENTATION-FREE` | Physical representation is not language-level identity. |
