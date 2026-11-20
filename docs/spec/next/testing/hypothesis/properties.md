# Property declarations, registration, examples, and strategy overrides

Status: **candidate library/language integration specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Primary registration marker

`@property` is nullary and exists solely to register the callable as a
Hypothesis property:

```telos
data property()
impl Attribute for property {}
```

Conceptually, it implements `RegistrationDerive` for an admissible
property-callable target and publishes a typed property registration record.

## 2. Property shape

Baseline source properties:

- return `Unit`;
- have at least one generated parameter;
- use ordinary labels/parameter types;
- may use common testing assertions.

A nullary function should ordinarily use `@test` because repeating it under a
property generator has no input search space.

**HYP-PROPERTY-SHAPE.** `@property` rejects a nullary or non-`Unit` baseline
source property unless a future explicitly specified adapter form owns that
shape.

## 3. Parameter generation obligations

For each parameter `Pi`:

```text
explicit strategy exists
    OR
Pi |= Arbitrary
```

must hold.

The compiler property adapter preserves parameter order/labels.

## 4. Options contribution

`@propertyOptions(...)` is separate from the primary registration marker.

It publishes one property-policy contribution for the same declaration.

Multiple `@propertyOptions` applications are an error unless a future spec
defines compositional fields.

## 5. Explicit examples

Each `@example` application publishes a typed explicit-example contribution.

```telos
@property
@example((0, 1))
@example((100, 7))
divisionIdentity(_ x: Int, _ y: Int) -> Unit { ... }
```

The complete example value is statically checked against the property's
argument shape.

## 6. Fixed-example semantics

Explicit examples are user-authored regression cases.

If an explicit example fails:

- report that exact example;
- preserve its source/order identity;
- do not shrink it automatically;
- allow the user to convert it to a generated/persisted reproducer explicitly
  if desired.

This avoids surprising mutation of intentionally named boundary cases.

## 7. Parameter strategy metadata

A parameter-level `@strategy(strategyValue)` overrides `Arbitrary` for that
parameter.

The attribute application must be statically admissible under the attribute
specification if it affects the frozen property generation plan.

For highly dynamic/dependent generation, use programmatic strategy APIs rather
than smuggling runtime closures through static attribute configuration.

## 8. Registration conflicts

`@property` and `@test` are distinct primary test kinds and cannot both own the
same callable.

Common policy attributes such as `@tag`, `@timeout`, and `@isolate` compose
with either primary kind.
