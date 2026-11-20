# `Arbitrary` and derived default strategies

Status: **candidate library/language integration specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Purpose

`Arbitrary` supplies a type's **default** Hypothesis strategy.

It does not replace `Strategy<T>` and does not own generic shrinking.

## 2. Telos-valid trait shape

Using the current Telos associated-type and trait-constraint model:

```telos
trait Arbitrary
  where Self::Strategy |= Strategy<Self>
{
  type Strategy

  Self.strategy -> Self::Strategy
}
```

This follows the same language pattern as constraints such as
`Self::Cursor |= Iter` in `Iterate`.

A conformance binds the associated strategy type:

```telos
impl Arbitrary for User {
  type Strategy = UserStrategy

  Self.strategy -> UserStrategy {
    UserStrategy()
  }
}
```

## 3. Standard conformances

Hypothesis may provide ordinary conformances for:

```text
Bool
Int
Byte
String
Option<T> where T |= Arbitrary
List<T> where T |= Arbitrary
```

The exact default distributions belong to library policy.

## 4. `deriving(Arbitrary)` for products

```telos
data User(
  id: Int,
  name: String,
  enabled: Bool,
)
  deriving(Arbitrary)
```

The derivation constructs a concrete product-strategy type and binds:

```text
Arbitrary::Strategy = generated/product strategy type
Self.strategy = value of that strategy type
```

Generation itself remains ordinary Hypothesis code.

## 5. Sum derivation

```telos
data Command {
  Create(_ User),
  Delete(_ UserId),
  Rename(_ UserId, _ String),
}
  deriving(Arbitrary)
```

The derived strategy chooses an admissible variant and then generates its
payload.

## 6. Component metadata

Representative static derivation metadata:

```text
@range(IntRange(...))
@size(SizeRange(...))
@weight(GenerationWeight...)
@strategy(...)
@alphabet(...)
@exclude(...)
@shrinkTowards(...)
```

These attributes do not create components, variants, methods, or conformances.

The compiler-authorized `deriving(Arbitrary)` operation owns the generated
conformance; metadata only configures it.

## 7. Recursive derivation

A recursive type must have a derivable finite generation plan.

**HYP-ARBITRARY-RECURSION.** `deriving(Arbitrary)` must reject recursion with no
base/decreasing path under the size budget.

## 8. Missing default diagnostic

For:

```telos
@property
roundTrip(_ value: User) -> Unit { ... }
```

when `User !|= Arbitrary` and no explicit parameter strategy exists, the
compiler should report an actionable property-generation diagnostic suggesting:

```text
derive Arbitrary
implement Arbitrary
or provide an explicit strategy
```

## 9. Why `Arbitrary` does not define `shrink`

A `shrink(value)` method loses the decision structure that produced `value`.

The Telos design keeps:

```text
strategy
  -> choice trace
  -> structural spans
  -> replay
  -> generic structural shrink
```

so derived values do not need bespoke inverse generation logic.
