# Telos NEXT — `data` Product Model

**Status:** Proposed specification section  
**Scope:** Ordered and unordered product-shaped `data`, recognized products, complete structural state, and the product/sum boundary.  
**Out of scope:** Mixed products, sum-root inline behavior, variant-local bodies, functional update, transient/nonsemantic fields.

## 1. Core law

A `data` value is an immutable `Value` whose declared structural components are its complete semantic state.

Behavior declared for the type is not structural state and does not participate in product identity.

A product `data` MUST NOT contain independent hidden instance state outside its declared structural components.

## 2. Product kinds

A product has exactly one structural coordinate topology.

Telos defines two product kinds:

1. **Ordered product** — components are identified by ordinal position.
2. **Unordered product** — components are identified by `FieldKey`.

There are no mixed products.

## 3. Ordered products

An ordinary parenthesized product declaration is ordered:

```telos
data Point(_ x: Float, _ y: Float)
```

Its semantic coordinates are:

```text
0: x : Float
1: y : Float
```

The following are ordered products under this specification:

- ordinary `data D(...)`;
- `Tuple`;
- `Pack`;
- nullary parenthesized products;
- ordered exact-variant payloads under the existing sum model.

A component name or tuple label does not make an ordered product unordered.

## 4. Unordered products

An ordinary braced product declaration is unordered:

```telos
data Point {
  x: Float
  y: Float
}
```

Its semantic coordinates are the component `FieldKey`s:

```text
#x -> Float
#y -> Float
```

Source order is declaration metadata and initialization order. It is not structural coordinate identity.

Canonical `FieldKey` order MAY be used for deterministic reflection, rendering, iteration, hashing traversal, or storage. Canonical order MUST NOT create positional product semantics.

The recognized `Record` is also an unordered product:

```telos
intrinsic data Record<**Fs> { **Fs }
```

Nominal unordered products and `Record` share keyed coordinate semantics but remain distinct types according to ordinary nominal/recognized-product identity rules.

## 5. Braced `data`: unordered product or sum

A declaration of the form:

```telos
data Name {
  ...
}
```

is not intrinsically a sum.

Its structural declarations determine its category.

### Unordered product

A body containing unordered component declarations defines a product:

```telos
data User {
  name: String
  age: Int
}
```

### Sum

A body containing variant declarations defines a sum under the existing sum specification:

```telos
data Option<T> {
  Some(_ value: T)
  None
}
```

A declaration MUST NOT mix unordered product components and sum variants.

This specification does not add ordinary behavioral members to sum bodies.

A braced declaration containing no variants is interpreted as an unordered product; zero-variant sums are not introduced by this specification.

## 6. Structure and behavior are distinct

Both product kinds may carry inherent behavior.

Ordered:

```telos
data Rectangle(_ width: Float, _ height: Float) {
  area -> Float = width * height
}
```

Unordered:

```telos
data Rectangle {
  width: Float
  height: Float

  area -> Float = width * height
}
```

In both declarations, `area` is behavior and is not a structural component.

Adding, removing, or moving an inherent behavioral member MUST NOT change:

- product kind;
- component coordinates;
- exact structural identity;
- construction shape;
- decomposition shape;
- structural reflection;
- structural equality or hashing inputs.

## 7. Complete-state consequences

Every semantic component participates in complete-state operations regardless of visibility.

Component visibility does not remove a component from:

- `===`;
- structural `==`;
- derived `Eq` or `Hash` obligations;
- structural hashing;
- exact product shape;
- exact decomposition completeness.

Privacy is an authority rule over construction, observation, decomposition, and reflection. It does not remove private state from the value.

## 8. Component identity

Ordered components are identified by ordinal coordinate.

Unordered components are identified by `FieldKey`.

Component identity is independent of:

- synthesized getter selectors;
- source layout;
- physical storage slot;
- behavioral member declarations.

For unordered products, source order, canonical key order, and physical storage order are distinct.

## 9. Product classification and authority

Whether a type conforms to `Product` and which product kind it has are global semantic facts.

Authority MAY restrict which component metadata a caller can observe.

Authority MUST NOT change:

- exact type identity;
- `Product` conformance;
- product kind;
- semantic component coordinates.

## 10. Sum declarations

Existing sum declarations remain sums:

```telos
data Result<T, E> {
  Ok(_ value: T)
  Err(_ error: E)
}
```

This specification does not introduce:

- sum-root behavioral members inside the sum body;
- variant-local bodies;
- mixed variant/component bodies.

Exact variants continue to follow the existing sum specification and its `Product` classification rules.

## 11. Normative invariants

| ID | Requirement |
|---|---|
| `DATA-STATE-COMPLETE` | Declared structural components are the complete semantic state. |
| `DATA-NO-HIDDEN-STATE` | Product `data` has no independent instance state outside structural components. |
| `DATA-PRODUCT-ONE-KIND` | Every product has exactly one coordinate topology. |
| `DATA-PRODUCT-NO-MIXED` | Ordered and unordered coordinates cannot coexist in one product. |
| `DATA-ORDERED-COORD` | Ordered components are identified by ordinal coordinate. |
| `DATA-ROW-COORD` | Unordered components are identified by `FieldKey`. |
| `DATA-ROW-NO-POSITION` | Source/canonical order does not create row positional identity. |
| `DATA-BRACED-CLASSIFY` | A braced `data` is classified by its structural declarations, not by braces alone. |
| `DATA-NO-VARIANT-FIELD-MIX` | A declaration cannot mix sum variants with unordered product components. |
| `DATA-BEHAVIOR-NOT-STATE` | Inherent members do not become structural components. |
| `DATA-AUTH-IDENTITY` | Authority does not alter type identity, product kind, or component identity. |
| `DATA-COMPLETE-EQUALITY` | Complete-state equality and hashing include every semantic component. |
