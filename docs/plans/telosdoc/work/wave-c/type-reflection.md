# WIP — runtime semantic-type reflection

**Targets:**

- `packages/universe/src/reflect/type_descriptor.telos`
- `packages/universe/src/type/shape.telos`
- `packages/universe/src/type/identity.telos`

**Status:** first production-shaped draft with one missing-source-surface blocker

## Core reflection model

The public documentation should establish four separate concepts before listing descriptor variants:

```text
Type / TypeForm
  the reified type-level value itself

TypeShape
  one public structural layer of a TypeForm

TypeDescriptor
  canonical runtime description of semantic type structure

value.class
  the exact runtime behavior object used by the class/dispatch model
```

No one of these is a synonym for another.

---

## `TypeDescriptor`

### Module comment

````telos
//! Runtime reflection of semantic type structure.
//!
//! [`TypeDescriptor`] describes reified semantic types for reflection without
//! reducing them to runtime class identity. Descriptor operations preserve
//! generic, structural, callable, union/intersection, and other type structure.
````

### Declaration comment

````telos
/// A canonical reflective description of a Telos semantic type.
///
/// `TypeDescriptor` exposes runtime-inspectable type structure including
/// nominal applications, variants, structural products, callables, unions,
/// intersections, metatypes, singleton types, and generated types.
///
/// A descriptor **describes** a semantic type. It is not the represented
/// [`Type`] value itself and it is not a value's runtime class.
///
/// ## Runtime class versus semantic type
///
/// `value.class` returns the exact runtime behavior object used for dispatch.
/// `TypeDescriptor.of(value)` describes the value's semantic runtime type and
/// may retain information that runtime class identity alone does not express,
/// such as applied generic arguments, exact variants, or structural shape.
///
/// ## When to use
///
/// Use `TypeDescriptor` for runtime type reflection, diagnostics, declaration
/// metadata, and APIs that need to inspect semantic type structure.
///
/// Use [`Type`] or [`TypeForm`] when the type itself must participate as a
/// type-level value rather than be inspected through reflection data.
intrinsic data TypeDescriptor {
  ...
}
````

### Variant comments

The variants should remain concise. The parent comment owns the conceptual model.

````telos
/// A nominal declaration applied to canonical type arguments.
Applied(_ head: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)

/// One exact variant of a sum type.
Variant(_ sum: TypeDescriptor, _ selector: Selector)

/// An existential trait type with canonical type arguments.
Existential(_ traitConstructor: TypeConstructor, _ arguments: PositionalPack<TypeDescriptor>)

/// A structural tuple type.
Tuple(_ elements: PositionalPack<TypeDescriptor>)

/// A structural argument-pack type.
Pack(_ shape: PackShapeDescriptor)

/// A structural record type.
Record(_ row: RecordRowDescriptor)

/// A callable type with one canonical signature.
Callable(_ signature: CallableSignature)

/// A multi-route callable type.
Routes(_ arms: PositionalPack<CallableSignature>)

/// A normalized intersection type.
Intersection(_ members: PositionalPack<TypeDescriptor>)

/// A structural callable surface.
Surface(_ surface: SurfaceDescriptor)

/// A source-less generated type with its exposed callable surface.
Generated(_ identity: GeneratedTypeIdentity, _ surface: SurfaceDescriptor)

/// A normalized union type.
Union(_ members: PositionalPack<TypeDescriptor>)

/// The exact singleton type of one admitted value.
Singleton(_ value: Any)

/// The type of class objects whose represented instance type is `instance`.
Meta(_ instance: TypeDescriptor)

/// A type parameter identified by declaration or binder position.
Parameter(_ parameter: ParameterIdentity)

/// The top proper type, `Any`.
Top

/// The bottom proper type, `Never`.
Bottom
````

Do not expose canonical interning handles or internal node IDs in these variant descriptions.

### `of`

````telos
/// Returns the exact reified semantic type of `value` as a descriptor.
///
/// Generic arguments and other semantic specialization are taken from retained
/// semantic type information rather than reconstructed from an erased runtime
/// class name.
native Self(of value: Any) -> TypeDescriptor
````

### `reflect<T>()`

````telos
/// Returns the descriptor of type `T` in the current generic scope.
///
/// Active generic parameters remain represented as parameter descriptors rather
/// than being approximated as unrelated concrete types.
native Self.reflect<T>() -> TypeDescriptor
````

### `isSubtype`

````telos
/// Tests whether this descriptor denotes a subtype of `other` as visible from
/// `viewer`.
///
/// Viewer-relative visibility affects the observable type surface; the
/// descriptor's semantic identity itself does not depend on the viewer.
native isSubtype(of other: TypeDescriptor, viewedFrom viewer: Module) -> Bool
````

### `surface`

````telos
/// Returns the callable/member surface of this type visible from `viewer`.
///
/// Private or otherwise inaccessible entries may be omitted according to the
/// viewer's reflection authority without changing the represented type's
/// semantic identity.
native surface(viewedFrom viewer: Module) -> SurfaceDescriptor
````

### `structuralHash` / `hash`

````telos
/// Returns a structural hash consistent with descriptor equality.
native structuralHash -> Int

/// Returns this descriptor's canonical hash value.
hash -> Int
````

Do not promise portability, process-independence, or version stability of descriptor hashes unless a separate stable-fingerprint API guarantees it.

### `isGenerated`

````telos
/// Returns whether this descriptor represents a source-less generated type.
isGenerated -> Bool
````

### `structural(viewedFrom:)`

Current Universe source now exposes the canonical structural projection:

````telos
/// Returns the viewer-scoped structural product/sum observation for this type.
///
/// The projection reveals structural shape without changing this descriptor's
/// semantic identity or granting stronger declaration metadata authority.
native structural(viewedFrom viewer: Module) -> StructuralObservation
````

This closes the earlier implementation migration gap recorded by the runtime-typing specification.

---

## `TypeConstructor`

`TypeConstructor` is a richer reflection identity than the lightweight `DeclarationRef` used by `TypeShape::Nominal`.

### Declaration comment

````telos
/// Canonically identifies one reflected nominal type declaration.
///
/// A `TypeConstructor` retains the declaration's owning module, declaration
/// form, and source-order type parameters. Applying it inside a
/// [`TypeDescriptor::Applied`] value supplies the semantic type arguments.
///
/// This is reflection data for a declaration, not a class object and not an
/// arbitrary type-level constructor value.
intrinsic data TypeConstructor internal(...)
````

### `declarationMetadata`

````telos
/// Returns declaration metadata visible from `viewer`.
///
/// Visibility is evaluated for the supplied viewer; possession of the
/// constructor descriptor does not by itself expose inaccessible metadata.
native declarationMetadata(viewedFrom viewer: Module) -> DeclarationMetadata
````

## `DeclarationForm`

````telos
/// Identifies the reflected source declaration category of a nominal type.
intrinsic data DeclarationForm {
  /// A class declaration and whether it permits subclassing.
  Class(inheritable: Bool)

  /// An algebraic data declaration.
  Data

  /// A trait declaration together with its elaborated supertraits.
  Trait(supertraits: PositionalPack<TypeDescriptor>)
}
````

---

## Callable descriptor support

`CallableSignature`, `ParameterDescriptor`, and the generic/rest descriptor types should be documented as the canonical reflected call contract, but their individual comments can remain compact.

````telos
/// A canonical reflected callable contract.
///
/// The signature retains generic binders, parameters in declaration order,
/// result type, and whether the callable is declared `const`.
intrinsic data CallableSignature(
  generics: PositionalPack<GenericParameterDescriptor>,
  parameters: PositionalPack<ParameterDescriptor>,
  result: TypeDescriptor,
  isConst: Bool,
)

/// One parameter of a reflected callable contract.
intrinsic data ParameterDescriptor {
  Positional(_ descriptor: TypeDescriptor)
  Labeled(_ label: Symbol, _ descriptor: TypeDescriptor)
  Rest(_ kind: RestKind, _ contract: RestContractDescriptor)
  Assigned(_ descriptor: TypeDescriptor)
}
````

Detailed rest/binder comments belong on the relevant cases, not in the `TypeDescriptor` root comment.

---

## `TypeShape`

### Module comment

````telos
//! One-level public structure of closed type-level forms.
//!
//! [`TypeShape`] lets reflective type-level code inspect the outer structure of
//! a [`TypeForm`] without depending on compiler representation.
````

### Declaration comment

````telos
/// A one-level structural view of a closed reified type form.
///
/// `TypeShape` reveals the outer form of a type—such as nominal, applied,
/// union, intersection, exact, product, or callable—while retaining nested
/// types as public type values.
///
/// This is intentionally a one-level observation. Callers can inspect nested
/// forms deliberately rather than receiving one recursively expanded compiler
/// representation.
///
/// Obtain this view through [`TypeForm.shape`].
const intrinsic data TypeShape {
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

  /// A callable type's parameter and result structure.
  Callable(_ signature: CallableShape)
}
````

### `Argument`

````telos
/// One argument retained by an applied type shape.
const intrinsic data Argument {
  /// A statically known argument value.
  Static(_ value: Any)

  /// An explicit dynamic-boundary argument whose static value is unavailable.
  Dynamic
}
````

### Callable shape support

````telos
/// The public one-level parameter/result structure of a callable type.
const intrinsic data CallableShape(
  /// Parameters in source order.
  parameters: PositionalPack<CallableParameterShape>,

  /// Callable result type.
  result: Type,
)
````

Keep `CallableRestMode`, `CallableRestContract`, and `CallableParameterShape` concise; their current source comments are already close to the right level.

---

## `DeclarationRef`

### Module comment

````telos
//! Canonical declaration identities used by public type-shape reflection.
````

### Declaration comment

````telos
/// Canonically identifies one nominal declaration by owner and source name.
///
/// A declaration reference combines the owning module identity with the
/// declaration name, so identity does not depend on an unqualified spelling
/// alone.
///
/// Construction is internal: reflection produces declaration references;
/// source code does not manufacture declaration identity from arbitrary text.
const intrinsic data DeclarationRef internal(
  module: ModuleIdentity,
  name: Symbol,
)
````

## `DeclarationRef` versus `TypeConstructor`

These names are easy to conflate and should be cross-linked:

```text
DeclarationRef
  lightweight nominal declaration identity exposed by TypeShape

TypeConstructor
  richer runtime reflection descriptor retaining Module, declaration form,
  and type parameter descriptors
```

Neither is the runtime class object or the reified type-level form itself.

## Deliberate omissions

Public entry-point comments should not mention:

- descriptor-pool indices;
- interning tables;
- runtime type recipes or compact arena handles;
- cache lifetime/eviction;
- canonicalization algorithms;
- world/viewer guard implementation;
- private authority tokens.

Where viewer-relative behavior is observable, document the consequence: a viewer may see a filtered surface or metadata projection without changing semantic type identity.

## Review flags

- `C3-RESOLVED`: current Universe now exposes `TypeDescriptor.structural(viewedFrom:)`; retain the viewer-scoped structural-observation contract above.
- `CHECK-DESCRIPTOR-EXACTNESS`: confirm `TypeDescriptor.of(value)` can always be described as “exact semantic runtime type” for every admitted value category, given the spec's fail-closed rule for unsupported forms.
- `CHECK-TYPECONSTRUCTOR-HASH`: current `TypeConstructor.hash` hashes by declaration name with an equality rationale; verify cross-module same-name declarations cannot violate this or whether hash collisions are merely acceptable.
- `CHECK-DECLARATIONREF`: confirm `(ModuleIdentity, name)` is sufficient canonical identity in all nominal declaration cases exposed by `TypeShape`.
- `CHECK-TYPESHAPE-CLOSED`: document “closed reified type form” consistently with the actual `shape` precondition/failure behavior.
- `CHECK-LINK`: validate cross-links among `Type`, `TypeForm`, `TypeShape`, `TypeDescriptor`, `DeclarationRef`, and `TypeConstructor`.
- `NO-CLASS-INFERENCE`: never suggest generic semantic type arguments are reconstructed from `value.class`.