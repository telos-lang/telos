# Numeric Capabilities

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

`universe.operators` owns the canonical operator traits. `universe.numeric`
re-exports the arithmetic subset used by numeric code. A conformance supplies
only the operation named by its trait; no capability implies another.

| Operator capability | Required operation |
| --- | --- |
| `Add<R, Output = O>` | `+` with a right operand of type `R`, returning `O` |
| `Sub<R, Output = O>` | binary `-` with a right operand of type `R`, returning `O` |
| `Mul<R, Output = O>` | `*` with a right operand of type `R`, returning `O` |
| `Neg` | unary `-` with same-type result |
| `Pow<R, Output = O>` | `**` with an exponent of type `R`, returning `O` |
| `Zero` | class-side `zero` producing the additive identity |
| `One` | class-side `one` producing the multiplicative identity |

Same-type additive and multiplicative capabilities specialize these traits with
`R = Self` and `O = Self`. The same-type integer-power capability specializes
`Pow<Int, Output = Self>`; other power conformances may return a different type.

The separate reflected traits (`RAdd<L>`, `RSub<L>`, and their operator-family
counterparts) describe the reflected selector only. Direct conformance does
not imply reflected conformance, or vice versa.

The trait names express available operations, not unproved algebraic laws.
Implementations must preserve the conforming type's documented arithmetic,
exactness, rounding, overflow, and error behavior. For example, `Float` addition
is rounded binary64 arithmetic, while `Rational` addition is exact.

`Int` and `Float` provide addition, subtraction, multiplication, negation, zero,
and one. Their power result types follow [`numeric-types.md`](numeric-types.md):
`Int ** Int` may return `Number`, while `Float ** Int` returns `Float`.
`Rational` provides those operations and same-type integer power. `Complex<T>`
and `Quaternion<T>` acquire operations according to their component
capabilities; see [`complex-numbers.md`](complex-numbers.md) and
[`quaternions.md`](quaternions.md).

The generic capability model does not add an automatic conversion lattice or
common numeric supertype. A concrete type may define an explicit conversion or
a separately specified mixed-type operation.
