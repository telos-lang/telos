# Hypothesis developer API

Status: **candidate developer-facing specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Minimal property

```telos
@property
reverseTwice(_ values: List<Int>) -> Unit {
  expect(values.reversed.reversed == values)
}
```

No generator argument is required when `List<Int> |= Arbitrary`.

## 2. Multiple parameters

```telos
@property
additionCommutative(_ a: Int, _ b: Int) -> Unit {
  expect(a + b == b + a)
}
```

Hypothesis generates the callable's complete parameter pack. The user does not
write a tuple wrapper solely for the property framework.

## 3. Preconditions

```telos
@property
divisionIdentity(_ x: Int, _ y: Int) -> Unit {
  assume(y != 0)
  expect((x ~/ y) * y + x % y == x)
}
```

`assume(false)` discards the current generated attempt.

## 4. Explicit examples

```telos
@property
@example((0, 1))
@example((100, 7))
divisionIdentity(_ x: Int, _ y: Int) -> Unit {
  assume(y != 0)
  expect((x ~/ y) * y + x % y == x)
}
```

Explicit examples are statically type-checked against the property parameters.

They are fixed regression cases. If one fails, Hypothesis reports that exact
example; it does not silently shrink a user-written `@example`.

## 5. Property options

Bare `@property` is the registration marker.

Optional settings use a separate typed contribution:

```telos
@property
@propertyOptions(
  propertySettings(
    maxExamples: 2_000,
    maxDiscards: 10_000,
    maxShrinkEvaluations: 20_000,
  )
)
parserNeverCrashes(_ source: String) -> Unit {
  parse(source)
}
```

The outer `@propertyOptions(...)` receives one positional expression; labels
belong to `propertySettings(...)`.

## 6. Common testing policy composes

```telos
@property
@tag(#slow)
@timeout(Duration.seconds(10))
@propertyOptions(propertySettings(maxExamples: 10_000, maxDiscards: 50_000, maxShrinkEvaluations: 100_000))
roundTrip(_ value: Document) -> Unit {
  expectEqual(decode(encode(value)), value)
}
```

Common test policy is resolved by the parent testing layer.

## 7. Derived domain generation

```telos
data User(
  id: Int,
  name: String,
  enabled: Bool,
)
  deriving(Arbitrary)

@property
userCodecRoundTrips(_ user: User) -> Unit {
  expectEqual(decodeUser(encodeUser(user)), user)
}
```

## 8. Component constraints

```telos
data Account(
  @range(IntRange(min: 1, max: 1_000_000))
  id: Int,

  @size(SizeRange(min: 1, max: 80))
  name: String,

  @weight(GenerationWeight.rare)
  admin: Bool,
)
  deriving(Arbitrary)
```

These are static metadata consumed by the `Arbitrary` derivation.

## 9. Explicit parameter strategy

When parameter attributes are available:

```telos
@property
bounded(
  @strategy(integers(IntRange(min: 0, max: 100)))
  _ value: Int,
) -> Unit {
  expect(value >= 0 and value <= 100)
}
```

This form requires the strategy expression to be statically admissible as
property registration/derivation configuration.

Dynamic/dependent strategies that cannot be represented statically remain
available through the lower-level programmatic strategy APIs.

## 10. Replay

A failure prints a replay command such as:

```sh
archon test --replay <token>
```

The token identifies the property and exact generation decisions.

## 11. Low-level compatibility

The explicit kernel remains available for advanced code:

```text
PropertySpec<T,S>
Property.check(...)
ChoiceProviderFactory<P>
Strategy<T>
```

The source-declared property API is a layer above the kernel, not a replacement
for it.
