# Core traits and capabilities

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the law-bearing core capability traits used by generic code,
their naming and role, and the relationship between trait evidence and ordinary
Telos dispatch.

A core trait constrains generic code and states semantic laws. It does **not**
manufacture a dispatch path. Operators and ordinary members remain ordinary
message sends; trait evidence proves that the required surface exists and obeys
the trait contract.

## Canonical specifications

| Domain | Owner |
|---|---|
| Equality law | [Equality](equality.md) |
| Hash/key evidence | [Hashing and key equivalence](hashing.md) |
| Three-way and relational ordering | [Ordering](ordering.md) |
| Direct/reflected operator capabilities | [Operator capabilities](operators.md) |
| Stateful traversal and iterable values | [Iteration](iteration.md) |
| Discrete value domains | [Enumeration](enumeration.md) |
| General value capabilities | [Value capabilities](value-capabilities.md) |
| Collection construction/bounds | [Collection capabilities](collection-capabilities.md) |
| Compiler-derived conformance | [Derived conformance](derivation.md) |
| Remaining implementation/design residue | [Migration status](migration-status.md) |

## Capability naming

Core capabilities use short verbs or established nouns rather than capability
suffixes such as `-able`/`-ible`.

Current canonical names include `Eq`, `Hash`, `Add`, `Sub`, `Mul`,
`Pow`, `Iter`, `Iterate`, `Enum`, `Collect`, `Size`, `Index`,
`Zero`, `One`, `Default`, and `Clone`.

Names do not claim stronger algebraic laws than the capability actually
requires. For example, Telos uses `Num`-style capability vocabulary rather
than claiming ring structure for every numerical type.

Historical names such as `Addable`, `Iterable`, `Iterator`,
`Testable<B>`, and `TypeTest<B>` are not current core-trait names.

## Core law

**CORE-BOUND-ONLY.** Trait conformance is evidence for generic typing and laws.
It never adds an operator candidate, selector route, forwarding edge, or other
runtime dispatch path.

This rule composes with the authoritative
[typed-dispatch](../dispatch/typed-dispatch.md) and
[route-set](../dispatch/route-sets.md) specifications.
