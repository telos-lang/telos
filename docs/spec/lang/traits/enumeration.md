# Enumeration

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the ordinary discrete-value `Enum` capability. Structural
sum reflection is owned separately by
[Structural reflection](../structural/reflection.md).

## Capability

```telos
trait Enum
  where Self <: Value
{
  ordinal -> Int
  Self.fromOrdinal(_ ordinal: Int) -> Option<Self>
  successor -> Option<Self>
  predecessor -> Option<Self>
}
```

`Enum` describes a discrete value domain. It is not the classifier of a
closed algebraic sum.

## Laws

- **ENUM-ROUNDTRIP.** `fromOrdinal(x.ordinal)` returns the same semantic value
  for every `x: Self`.
- **ENUM-CONTIGUOUS.** Valid ordinals form one contiguous interval of `Int`.
- **ENUM-TOTAL.** Crossing a domain boundary returns `None`; it does not raise
  or wrap.
- **ENUM-ADJACENT.** Successor/predecessor agree with adjacent valid ordinals.
- **ENUM-ORTHOGONAL.** `Enum`, `Sum`, `Product`, `Ord`, and `Bounded`
  imply none of the others.
- **ENUM-ORD-AGREE.** If a type conforms to both `Enum` and `Ord`, ordinal
  order agrees with semantic ordering.

Compiler-generated `deriving Enum` remains an implementation/migration item
until its source/compiler contract is separately accepted; see
[Migration status](migration-status.md).
