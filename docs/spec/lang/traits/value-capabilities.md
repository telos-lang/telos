# Value capabilities

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: small core traits that describe construction, size,
copying, and indexed access without defining a new dispatch mechanism.

## Identity values

```telos
trait Zero { Self.zero -> Self }
trait One  { Self.one  -> Self }
```

`Zero` and `One` state additive/multiplicative identity capabilities. They
do not imply `Add`, `Mul`, or any stronger algebraic structure.

## Defaults

```telos
trait Default {
  Self.default -> Self
}
```

A default is type-owned construction. It is not a universal zero value.

## Clone

```telos
trait Clone
  where Self <: Object
{
  clone -> Self
}
```

`Clone` is restricted to identity-bearing object values. Value/data copying is
not modeled as a universal clone operation.

## Size

```telos
trait Size {
  size -> Int
  isEmpty -> Bool = self.size == 0
}
```

## Indexing

```telos
trait Index<K> {
  type Output
  [_ key: K] -> Self::Output
}

trait IndexMut<K> |= Index<K> {
  [_ key: K] = (_ value: <Self as Index<K>>::Output) -> Unit
}
```

Indexing traits describe the canonical subscript selectors for generic code.
They do not give a type indexing behavior that its surface does not already
provide.

## Bounds

```telos
trait Bounded {
  Self.min -> Self
  Self.max -> Self
}
```

`Bounded` describes finite/explicit domain endpoints and is independent of
`Ord` and `Enum`.
