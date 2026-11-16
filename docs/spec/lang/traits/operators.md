# Operator capabilities

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the core direct/reflected operator traits used as generic
bounds. Operator syntax and bilateral runtime selection remain owned by the
dispatch specifications.

## Traits constrain sends

A type may define an operator method without conforming to the matching trait.
The trait is needed when generic code wants to state and project the operator
contract.

Binary direct traits are heterogeneous and carry an associated output:

```telos
trait Add<R> { type Output; +(_ right: R) -> Self::Output }
trait Sub<R> { type Output; -(_ right: R) -> Self::Output }
trait Mul<R> { type Output; *(_ right: R) -> Self::Output }
trait Div<R> { type Output; /(_ right: R) -> Self::Output }
trait FloorDiv<R> { type Output; ~/(_ right: R) -> Self::Output }
trait Mod<R> { type Output; %(_ right: R) -> Self::Output }
trait Pow<R> { type Output; **(_ right: R) -> Self::Output }
```

Bitwise and shift capabilities follow the same model:
`BitAnd`, `BitOr`, `BitXor`, `Shl`, and `Shr`.

Unary capabilities include `Neg` and `BitNot`.

## Reflected capabilities

A direct trait proves only the direct selector. Reflected behavior has a
separate capability:

```telos
RAdd<L>      // +(from:)
RSub<L>      // -(from:)
RMul<L>      // *(from:)
RDiv<L>      // /(from:)
RFloorDiv<L> // ~/(from:)
RMod<L>      // %(from:)
RPow<L>      // **(from:)
RBitAnd<L>
RBitOr<L>
RBitXor<L>
RShl<L>
RShr<L>
```

Direct and reflected conformances are independent.

For example:

```telos
sum<A, B>(_ left: A, _ right: B) -> <A as Add<B>>::Output
  where A |= Add<B>
```

requires only the direct capability on `A`.

## Dispatch agreement

Trait evidence does not add either orientation to bilateral dispatch. The
normal operator evaluator selects among methods that actually exist.

A selected candidate may execute `unsupported()`; its private decline
semantics are specified by
[`unsupported()`](../intrinsics/unsupported.md). Entry-check decline and
reflected-result checking are dispatch rules, not trait operations.

## Floor division

For integer floor division, `~/` and `%` obey:

```text
(a ~/ b) * b + a % b == a
```

for valid nonzero divisors.

## No logical traits

`and`, `or`, and `not` do not have core operator traits. `Behavior#>>`
is method-family acquisition and is unrelated to the `Shr` capability.

## Normative invariants

| ID | Rule |
|---|---|
| OP-HETEROGENEOUS | direct binary traits name the RHS and an associated Output |
| OP-TRAIT-DIRECT | a direct trait constrains only its direct selector |
| OP-TRAIT-REFLECTED | a reflected trait constrains only its reflected selector |
| OP-MIXED-CONCRETE | concrete mixed-type operators need no trait |
| OP-MIXED-GENERIC | generic code selects the capability matching operand orientation |
