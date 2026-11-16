# Ordering

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: `Ordering`, `PartialOrd`, `Ord`, and the `<=>`
comparison selector.

## Ordering value

```telos
data Ordering {
  Less
  Equal
  Greater
  Unordered
}
```

`Ordering.reverse` swaps Less/Greater and preserves Equal/Unordered.

## Partial ordering

```telos
trait PartialOrd {
  <=>(_ other: Self) -> Ordering
  <(_ other: Self) -> Bool
  <=(_ other: Self) -> Bool
  >(_ other: Self) -> Bool
  >=(_ other: Self) -> Bool
}
```

The relational members may be provided from `<=>`. `PartialOrd` permits
`Ordering::Unordered`.

## Total ordering

```telos
trait Ord
  where Self |= Eq + PartialOrd
{
  min(_ other: Self) -> Self
  max(_ other: Self) -> Self
  clamp(_ low: Self, _ high: Self) -> Self
}
```

For an `Ord` type, comparison is total by law: `<=>` does not produce
`Unordered` for values in the `Self` domain, and Equal agrees with the
type's `Eq` relation.

## Selector and bilateral dispatch

The canonical three-way selector is `<=>(_)`. It is an ordinary overridable
bilateral operator send. Its reflected candidate is `<=>(from:)`.

There is no `compare(_)` alias in the operator protocol. A method named
`compare` is an unrelated ordinary member.

Bilateral candidate ordering and reflected-site result preservation are owned
by [Bilateral operator orchestration](../dispatch/bilateral-operators.md).
General route admission and checked-call behavior remain with
[Route sets](../dispatch/route-sets.md) and
[Typed dispatch](../dispatch/typed-dispatch.md).

## Surface law

Relational operators are not universal `Any` members. A type exposes them
through its actual surface/capabilities.

**ORD-TOTAL-LAW.** `Ord` excludes `Unordered` over its domain.

**ORD-SELECTOR.** `<=>` is the canonical three-way comparison selector.

**ORD-REFLECTED-FROM.** The reflected selector is `<=>(from:)`; its result is
already the ordering of the whole source expression and is not reversed by the
VM afterward.
