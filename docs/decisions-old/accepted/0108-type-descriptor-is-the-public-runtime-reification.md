# TDR-0108 — Source-owned `TypeDescriptor` is the public runtime reification model

- Ratified: 2026-11-13
- Status: Accepted
- Supersedes: none
- Amends: [TDR-0101](./0101-classifiers-are-proper-types.md) §5 (the `shape` protocol member) and §7 (runtime `TypeShape` reflection)
- Depends on: [TDR-0080](./0080-data-is-a-nominal-transparent-immutable-value-product.md), [TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md), [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md), [TDR-0101](./0101-classifiers-are-proper-types.md)
- Related specifications: [Type Values](../../spec/lang/typing/type-values.md), [Runtime Typing Reflection](../../spec/lang/reflection/runtime-typing.md), [Type-Level and Static Domains](../../spec/lang/typing/type-level-domains.md), [`type.type-value`](../../spec/lang/typing/type/type.type-value.md)

## Context

The type-value model gives `Type` and `TypeForm<K>` their static classifiers,
type-level operations, and semantic identity. TDR-0101 also describes a public runtime
reflection bridge based on `TypeShape`, `Argument`, and `CallableShape`. Runtime Typing
Reflection now defines source-owned intrinsic-data `TypeDescriptor` values for reified
types and their generic metadata.

Keeping both public structures would give the same semantic type two runtime reflection
models. Consumers could observe incomplete or differently filtered generic metadata
depending on which model they used. Runtime descriptors need to preserve the exact
specialization, including phantom generic arguments, and must remain subject to the
reflection context's authority rules.

## Decision

`Type` and `TypeForm<K>` retain their existing static and classifier semantics. This
decision does not change the type-value lattice, class-object denotation, type-value
identity or hashing, type tests, or static type operations.

The public runtime descriptor for a reified semantic type is the source-owned
`intrinsic data TypeDescriptor` in `universe.reflect`. It preserves canonical declaration
identity and every exact generic argument in declaration order, including phantom
arguments. Its generic metadata records canonical parameter identity, kind, variance, and
normalized bounds. Descriptor and metadata observation follows the capability and
authority rules in [Runtime Typing Reflection](../../spec/lang/reflection/runtime-typing.md).

`TypeShape`, `Argument`, and `CallableShape` are not public runtime reification forms. The
type-value protocol has no `shape` member. Static evaluation may continue to use internal
canonical type terms and substitutions; those terms do not form a second public runtime
reflection hierarchy. A descriptor is metadata about a canonical semantic type, not a new
type classifier or an independent relation solver.

## Consequences

- The language keeps `Type` and `TypeForm<K>` for first-class type values and static typing.
- Public runtime type structure and exact generic metadata use source-owned `TypeDescriptor` data.
- Reflection still filters authority-sensitive metadata through the caller's context.
- Generic applications do not acquire separate runtime classes, and runtime classes do not supply erased generic arguments.

## Rejected alternatives

### Keep both `TypeShape` and `TypeDescriptor`

Rejected. Parallel public structures duplicate canonical type projection and authority
filtering, while allowing generic metadata to diverge between views.

### Replace `Type` and `TypeForm<K>` with `TypeDescriptor`

Rejected. `Type` and `TypeForm<K>` remain part of the static classifier model and first-class
type-value semantics. A descriptor supplies public runtime reflection data without
replacing those language types.
