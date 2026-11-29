# Type forms and reified type values

Status: **authoritative for Telos NEXT**, accepted 2026-11-16; buildwork type-form migration completed 2026-11-29.

Semantic ownership: the public type-form classifiers exported by
`universe.type`, the distinction between proper type values and the Dynamic
boundary, and the runtime-membership capability vocabulary.

This specification does not define a second subtype or normalization algebra.
Future proof obligations and known source-level representation questions are
tracked in [Type-form migration status](migration-status.md), which is
**non-normative**.
The canonical type relation remains the language type system; runtime
reflection projects that relation through
[Runtime typing reflection](../reflection/runtime-typing.md).

## 1. Canonical type forms

Universe declares:

```telos
intrinsic type TypeForm<K: Kind>
intrinsic type AnyForm
type Type = TypeForm<Kind::Type>
intrinsic type SubtypeOf<B: Type>
intrinsic type TestOf<B: Type>
trait Narrow<B> {
  admits(_ value: Any) -> Bool = self.narrow(value).isSome
  narrow(_ value: Any) -> Option<B>
}
intrinsic type Meta<C: Type>
intrinsic type Any
intrinsic type Never
```

These names are canonical for Telos NEXT.

The implemented `TypeForm` surface is:

```telos
impl<K: Kind> TypeForm<K> {
  const native kind -> Kind
  const native shape -> TypeShape
  const native display -> String
  const native ==(_ other: AnyForm) -> Bool
  const native hash -> Int
  const native apply(***arguments: Any) -> Any
}

impl<B: Type> SubtypeOf<B> {
  const native asTest -> Option<TestOf<B>>
}

impl<B: Type> TestOf<B> {
  const native admits(_ value: Any) -> Bool
  const native narrow(_ value: Any) -> Option<B>
}
```

`Narrow<B>` remains the reusable trait vocabulary for membership capabilities. The Universe source intentionally does not yet publish a blanket source `impl<B> Narrow<B> for TestOf<B>`; compiler-derived witness support is a separate checker capability.

In particular, the historical names `Testable<B>` and `TypeTest<B>` are
not current public type-form names. The corresponding current concepts are
`TestOf<B>` and the `Narrow<B>` capability.

## 2. Classifiers

- `TypeForm<K>` classifies reified type-level entities of kind `K`.
- `AnyForm` classifies reified type-level entities independent of kind.
- `Type` is `TypeForm<Kind::Type>`.
- `SubtypeOf<B>` classifies proper type values whose denotation is known to
  be a subtype of `B`.
- `TestOf<B>` classifies proper type values for which complete runtime
  membership evidence is available, bounded by `B`.
- `Meta<C>` classifies class objects whose represented instance type is a
  subtype of `C`.
- `Any` is the top proper type.
- `Never` is the bottom proper type and has no runtime inhabitants.

`Narrow<B>` is a trait capability, not another proper type-form family. A
concrete value that conforms to `Narrow<B>` can test and narrow runtime values
to `B`.

The current Universe source intentionally does not declare a blanket
`impl<B> Narrow<B> for TestOf<B>`; synthesis of that witness remains a
checker implementation matter. The absence of a source `impl` does not create
a second membership relation.

## 3. Kinds

Kinds are values of the intrinsic `Kind` data family:

```telos
intrinsic data Kind {
  Type
  Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)
  Row(_ field: Type)
  Bound(_ level: Int)
}
```

`Parameter` and `BinderMode` describe arrow binders. `BoundType<L>`
denotes a type-level reference to an earlier `Type`-classified arrow
parameter.

Kinds classify type-level entities; they are not runtime classes.

## 4. Dynamic is not a type value

The gradual boundary is represented separately:

```telos
intrinsic data Boundary { Dynamic }
const Dynamic = Boundary::Dynamic
```

`Dynamic` is therefore not an inhabitant of `Type` and does not acquire a
`TypeDescriptor` case merely to behave like an ordinary proper type.

**TYPE-DYNAMIC-BOUNDARY.** Dynamic typing is an explicit boundary, not a
proper type value.

## 5. Reification and closedness

Runtime type values and runtime descriptors represent semantic types, not
runtime classes. A generic application retains the generic arguments required
by its semantic identity rather than reconstructing them from a class object.

A runtime value whose semantic type can be reified is described through
`TypeDescriptor`; see
[Runtime typing reflection](../reflection/runtime-typing.md).

Ground runtime reification does not contain unresolved `Self`, unresolved
type-level lambdas, or the Dynamic boundary. Generic declaration reflection may
contain parameter descriptors because it is reflecting a declaration rather
than claiming a ground runtime type.

## 6. Membership

The source `is` operation is compiler-owned and uses the canonical membership
kernel. `Narrow<B>` exposes a reusable capability over that same semantic
relation:

```telos
trait Narrow<B> {
  admits(_ value: Any) -> Bool
  narrow(_ value: Any) -> Option<B>
}
```

A library implementation of `Narrow` may not redefine subtype identity or
invent an incompatible notion of membership.

## 7. Class objects

A class object is both a live dispatch object and a type-level value denoting
its instance family. `Meta<C>` describes the type-value aspect. Runtime class
reflection (`value.class`) and semantic type reification
(`TypeDescriptor.of(value)`) are related but distinct observations.

Generated runtime behaviors, including proxy classes and module-behavior
holders, follow the generated/synthetic reflection rules in
[Runtime typing reflection](../reflection/runtime-typing.md).

## 8. Normative invariants

| ID | Rule |
|---|---|
| TYPE-FORM-CANONICAL | `TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `TestOf`, `Meta`, `Any`, and `Never` are the current type-form vocabulary |
| TYPE-NARROW-CAPABILITY | `Narrow<B>` is a trait capability over canonical membership, not a second type algebra |
| TYPE-DYNAMIC-BOUNDARY | `Dynamic` is `Boundary::Dynamic`, not a proper type value |
| TYPE-NEVER-BOTTOM | `Never` has no runtime inhabitants and is the proper bottom type |
| TYPE-REIFY-NO-CLASS-INFERENCE | semantic generic arguments are never reconstructed from erased runtime-class identity |
| TYPE-ONE-MEMBERSHIP | `is` and `Narrow` must agree with the canonical membership relation |
