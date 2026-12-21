# Planned Telosdoc — runtime type reflection

These comments complete the developer model established by `TypeForm`, `Type`, `Any.class`, and semantic membership. Reflection must make clear **what is being described** and must not blur runtime class identity with semantic type identity.

## `TypeDescriptor`

````telos
/// A canonical reflective description of a Telos semantic type.
///
/// `TypeDescriptor` exposes the structure needed to inspect a type at runtime:
/// nominal applications, variants, structural products, callables, unions,
/// intersections, meta-types, and other semantic type forms.
///
/// A descriptor describes a type; it is not the represented type value itself
/// and it is not the runtime class of a value.
///
/// ## Runtime class versus semantic type
///
/// `value.class` returns the value's exact runtime class object. A
/// `TypeDescriptor` can retain semantic information that runtime class
/// identity alone does not express, such as applied generic arguments or
/// structural type shape.
///
/// ## When to use
///
/// Use `TypeDescriptor` for runtime type reflection, declaration metadata,
/// diagnostics, and APIs that need to inspect semantic type structure.
/// Use [`Type`] or [`TypeForm`] when the type itself must participate as a
/// type-level value.
export intrinsic data TypeDescriptor { ... }
````

High-value members:

````telos
/// Returns the exact reified semantic type of `value` as a descriptor.
native Self(of value: Any) -> TypeDescriptor

/// Returns the descriptor of type `T` in the current generic scope.
native Self.reflect<T>() -> TypeDescriptor

/// Tests the semantic subtype relation as visible from `viewer`.
native isSubtype(of other: TypeDescriptor, viewedFrom viewer: Module) -> Bool

/// Returns the callable/member surface of this type visible from `viewer`.
native surface(viewedFrom viewer: Module) -> SurfaceDescriptor
````

## `TypeShape`

````telos
/// A one-level structural view of a closed reified type form.
///
/// `TypeShape` lets reflective code inspect the outer form of a type without
/// treating compiler representation as public API.
///
/// For example, the shape can distinguish a nominal type from an applied
/// constructor, union, intersection, exact singleton type, structural product,
/// or callable type.
///
/// Nested types remain represented by public type values, allowing callers to
/// inspect additional layers deliberately rather than receiving one enormous
/// recursively expanded representation.
///
/// Obtain this view from [`TypeForm.shape`].
export const intrinsic data TypeShape {
  /// The top proper type.
  Top

  /// The bottom proper type.
  Bottom

  /// A nominal declaration.
  Nominal(_ declaration: DeclarationRef)

  /// A constructor application and its arguments.
  Applied(_ origin: AnyForm, _ arguments: PositionalPack<Argument>)

  /// A normalized union.
  Union(_ members: PositionalPack<Type>)

  /// A normalized intersection.
  Intersection(_ members: PositionalPack<Type>)

  /// The exact type of one canonical static value.
  Exact(_ value: Any)

  /// A structural product type.
  Product(_ shape: ProductShape)

  /// A callable type with parameter and result shape.
  Callable(_ signature: CallableShape)
}
````

## `DeclarationRef`

````telos
/// Canonically identifies one nominal declaration.
///
/// A declaration reference combines declaration ownership with its source
/// name, so reflective identity does not depend on an unqualified spelling
/// alone.
///
/// Values are produced by reflection; source code does not manufacture
/// declaration identity from arbitrary text.
export const intrinsic data DeclarationRef internal(...)
````

## `TypeDescriptor` versus `TypeShape`

```text
Type / TypeForm
  the reified type-level value itself

TypeShape
  one public structural layer of a TypeForm

TypeDescriptor
  canonical runtime reflection descriptor for semantic type structure

value.class
  exact runtime class object used by the object model
```

The documentation should repeat this distinction anywhere a developer could otherwise substitute one mechanism for another.

## Editorial rules for type reflection

- Never describe a runtime class as if it were the complete semantic type.
- Never describe `TypeDescriptor` as if it were the represented `Type` value itself.
- `TypeShape` should promise a public one-level view, not compiler AST/IR layout.
- Descriptor variants may be documented individually when their payload semantics are non-obvious, but the parent comment should remain a navigation/mental-model entry point.
- Viewer-sensitive reflection should say that visibility is relative to the supplied viewer; internal authority machinery does not belong in the public comment.
- Do not expose interning tables, descriptor pool indices, runtime recipes, or canonicalization algorithms.