# Type-form implementation notes

Status: **non-normative implementation notes**, revised 2026-11-29 after promotion of the former ratified type-form buildwork.

The authoritative public vocabulary and implemented source surface are owned by
[Type forms and reified type values](type-values.md). This page records only
remaining implementation caveats; it is not a second semantic authority.

## Implemented surface

Universe currently declares:

```telos
intrinsic type TypeForm<K: Kind>
intrinsic type AnyForm
type Type = TypeForm<Kind::Type>
intrinsic type SubtypeOf<B: Type>
intrinsic type TestOf<B: Type>
trait Narrow<B> { ... }
intrinsic type Meta<C: Type>
intrinsic type Any
intrinsic type Never
```

and implements the public `TypeForm` operations plus
`SubtypeOf.asTest` and `TestOf.admits/narrow`.

The historical names `Testable` and `TypeTest` are retired.

## Narrow witness caveat

The Universe source intentionally does not currently contain a blanket source
implementation:

```telos
impl<B> Narrow<B> for TestOf<B>
```

because the checker does not yet synthesize that witness. This does not change
the canonical runtime membership relation used by `TestOf.admits`,
`TestOf.narrow`, `is`, or type-pattern matching.

Generic APIs may use `Narrow<B>` where an actual conformance witness exists;
the absence of the blanket witness must not be papered over by assuming one.

## Any source representation

The implementation contains both the root runtime `Any` class declaration and
the intrinsic type-form declaration used by the type-level subsystem. The
authoritative class-tower and type-value specifications define their semantic
roles. Source/module representation details must not be used to infer two
unrelated top semantic types.

## Never

`Never` is the proper bottom type and has no runtime inhabitants. Bottom
subtyping must not be interpreted as runtime member construction.

Any stronger compiler-derived vacuous trait-conformance algorithm remains a
solver implementation question and must be specified only when its witness
conditions are verified.

## Reification

Type-form values and runtime type descriptors share the canonical semantic type
relation. Runtime descriptor construction and fail-closed behavior are owned by
[Runtime typing reflection](../reflection/runtime-typing.md); canonical
representation is owned by
[Descriptor canonicalization](../reflection/descriptor-canonicalization.md).

No legacy buildwork file is required as normative or gap-tracking authority.
