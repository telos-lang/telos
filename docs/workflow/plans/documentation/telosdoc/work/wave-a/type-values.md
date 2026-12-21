# WIP — reified type values

**Target:** `packages/universe/src/type/type.telos`
**Status:** first production-shaped draft

## Required production structural change

Before applying these comments, the production migration removes:

```telos
intrinsic type Any
```

and removes `Any` from the export list. The canonical top proper type is the root `primitive abstract base class Any` in `universe.any`; its class object is the runtime value denoting that type.

The accepted `Any` decision supersedes stale inventories that still list a second intrinsic declaration.

## Module comment

````telos
//! Reified type-level forms and runtime type-membership capabilities.
//!
//! This module distinguishes arbitrary type-level forms, proper type values,
//! subtype-bounded type values, runtime-testable type values, and class-object
//! metatypes.
````

## `TypeForm<K>`

````telos
/// The type of reified type-level forms whose kind is `K`.
///
/// A type-level form is a type, type constructor, row, or other entity that
/// participates in Telos's type-level language. Its [`Kind`] describes what
/// sort of form it is.
///
/// Proper types such as `Int` and `List<Int>` have kind `Kind::Type`.
/// An unapplied constructor such as `List` has an arrow kind because it
/// accepts a type and produces another type.
///
/// ## When to use
///
/// Most APIs that specifically require a proper type should use [`Type`]. Use
/// `TypeForm<K>` when generic or reflective code needs to preserve or
/// constrain the kind of a type-level form.
///
/// Use [`AnyForm`] when the kind is intentionally unknown or erased.
///
/// @typeparam K — Kind of the represented type-level form.
intrinsic type TypeForm<K: Kind>
````

## `AnyForm`

````telos
/// The common type of all reified type-level forms, regardless of kind.
///
/// `AnyForm` can hold proper types, type constructors, rows, and other
/// type-level forms when their specific kind is unknown or intentionally
/// erased.
///
/// ```text
/// Int       : Type
/// List      : TypeForm<(Type) -> Type>
/// List<Int> : Type
/// ```
///
/// All three are type-level forms and can therefore be viewed as `AnyForm`.
///
/// ## When to use
///
/// Use `AnyForm` for heterogeneous type-level reflection or APIs that accept
/// forms of different kinds. Prefer [`Type`] when the API requires a proper
/// type, and [`TypeForm`] when the kind should remain statically visible.
///
/// Reified forms are themselves Telos values and therefore also belong to
/// [`Any`]. `AnyForm` is the more specific type when the value is known to be
/// a type-level form.
intrinsic type AnyForm
````

## `Type`

````telos
/// The type of reified proper types.
///
/// A proper type classifies Telos values. Proper types include nominal
/// classes and data types, applied generic types, structural types, callable
/// types, unions, intersections, exact types, `Any`, and `Never`.
///
/// `Type` is the `Kind::Type` specialization of [`TypeForm`]:
///
/// ```telos
/// type Type = TypeForm<Kind::Type>
/// ```
///
/// An unapplied type constructor is not necessarily a `Type`. For example,
/// `List` has an arrow kind while `List<Int>` is a proper type.
///
/// ## When to use
///
/// Use `Type` for APIs that accept or return proper types as values. Use
/// [`AnyForm`] only when non-type forms such as unapplied constructors must
/// also be accepted.
type Type = TypeForm<Kind::Type>
````

## `SubtypeOf<B>`

````telos
/// The type of reified proper types known to be subtypes of `B`.
///
/// `SubtypeOf<B>` preserves a subtype bound while the type itself is passed
/// as a value. A value of this type may represent `B` or any more specific
/// proper type.
///
/// A subtype bound does not by itself guarantee that arbitrary runtime values
/// can be tested against the represented type. Use [`TestOf`] when runtime
/// membership testing is required.
///
/// @typeparam B — Upper bound of the represented proper type.
intrinsic type SubtypeOf<B: Type>
````

## `TestOf<B>`

````telos
/// The type of runtime-testable proper types bounded by `B`.
///
/// A `TestOf<B>` is a reified type value that can decide whether an arbitrary
/// value belongs to the represented type and, on success, narrow that value
/// to `B`.
///
/// `TestOf<B>` uses Telos's ordinary semantic type-membership relation; it
/// does not define a separate runtime notion of type identity.
///
/// ## When to use
///
/// Use `TestOf<B>` when the type being tested is selected at runtime. Use
/// [`SubtypeOf`] when only a static subtype bound is needed.
///
/// @typeparam B — Static upper bound of a successfully narrowed value.
intrinsic type TestOf<B: Type>
````

## `Narrow<B>`

````telos
/// Provides runtime membership testing and narrowing to `B`.
///
/// `Narrow<B>` is the reusable capability behind runtime-selected type tests.
/// Successful narrowing means that the value satisfies Telos's ordinary
/// semantic membership relation for the represented type.
///
/// `admits(value)` is true exactly when `narrow(value)` succeeds.
///
/// @typeparam B — Static upper bound of a successfully narrowed value.
trait Narrow<B> {
  /// Tests whether `value` belongs to the represented type.
  admits(_ value: Any) -> Bool = self.narrow(value).isSome

  /// Returns `value` narrowed to `B` when membership succeeds.
  ///
  /// @returns The narrowed value, or `None` when `value` is not a member.
  narrow(_ value: Any) -> Option<B>
}
````

Do not mention the currently absent synthesized blanket `Narrow<TestOf>` implementation in public Telosdoc. That is compiler/checker implementation status, not the semantic contract.

## `Meta<C>`

````telos
/// The type of class objects whose represented instance types are subtypes of `C`.
///
/// `Meta<C>` represents a class itself while preserving a static bound on the
/// instances denoted by that class object.
///
/// ```text
/// Animal : Meta<Animal>
/// Dog    : Meta<Animal>    when Dog <: Animal
/// ```
///
/// ## When to use
///
/// Use `Meta<C>` when an API receives a class object rather than an instance
/// and still needs to preserve the represented instance type. Typical uses
/// include factories, registries, class-based reflection, and operations over
/// a subclass family.
///
/// Use [`Class`] when the represented instance type is intentionally erased.
///
/// ## Relationship to `Metaclass`
///
/// `Meta<C>` classifies **class objects**. It is not the runtime metaclass of
/// a class.
///
/// ```text
/// Dog        class object; may inhabit Meta<Animal>
/// Dog.class  Dog's metaclass
/// ```
///
/// @typeparam C — Upper bound of the instance types represented by accepted
/// class objects.
intrinsic type Meta<C: Type>
````

Using `text` rather than `telos` for the relationship examples avoids pretending that classification notation is executable source.

## `Never`

````telos
/// The bottom proper type, with no runtime inhabitants.
///
/// `Never` is a subtype of every proper type. It describes expressions,
/// branches, or generic states that cannot produce a value.
///
/// Functions that never return normally may use `Never` as their result type.
intrinsic type Never
````

## `TypeForm<K>` members

````telos
impl<K: Kind> TypeForm<K> {
  /// The kind that classifies this type-level form.
  const native kind -> Kind

  /// Returns a one-level public structural view of this type-level form.
  ///
  /// Use the shape for structural reflection without depending on compiler
  /// representation.
  const native shape -> TypeShape

  /// Returns a human-readable representation of this type-level form.
  ///
  /// Use this for diagnostics and presentation, not for semantic identity.
  const native display -> String

  /// Tests whether this and `other` denote the same type-level form.
  const native ==(_ other: AnyForm) -> Bool

  /// Returns a hash consistent with type-form semantic identity.
  const native hash -> Int

  /// Applies this arrow-kinded form to `arguments`.
  ///
  /// Use `apply` when the constructor itself is selected as a value. Ordinary
  /// source type application should use normal type-application syntax.
  const native apply(***arguments: Any) -> Any
}
````

## Proper-type members

````telos
impl TypeForm<Kind::Type> {
  /// Tests whether this proper type is a subtype of `other`.
  const native isSubtype(of other: Type) -> Bool

  /// Tests whether this and `other` denote the same proper type.
  const native isEquivalent(to other: Type) -> Bool

  /// Returns the normalized union of this type and `other`.
  const native |(_ other: Type) -> Type

  /// Returns the normalized intersection of this type and `other`.
  const native &(_ other: Type) -> Type
}
````

## Refined-type members

````telos
impl<B: Type> SubtypeOf<B> {
  /// Returns a runtime-testable view when complete membership testing is
  /// available for the represented type.
  const native asTest -> Option<TestOf<B>>
}

impl<B: Type> TestOf<B> {
  /// Tests whether `value` belongs to the represented type.
  const native admits(_ value: Any) -> Bool

  /// Returns `value` narrowed to `B` when it belongs to the represented type.
  const native narrow(_ value: Any) -> Option<B>
}

impl<C: Type> Meta<C> {
  /// Returns the declaration-level type form associated with this class object.
  ///
  /// For a generic class, this may be a constructor form rather than a proper
  /// applied type.
  const native constructor -> AnyForm
}
````

## Export shape after `Any` removal

Intended production export list:

```telos
export TypeForm, AnyForm, Type, SubtypeOf, TestOf, Narrow, Meta, Never
```

## Review flags

- `SPEC-RECONCILE-ANY`: authoritative `type-values.md` still lists `intrinsic type Any`; production migration must update that spec inventory to the accepted one-`Any` model.
- `CHECK-CONSTRUCTOR`: verify `Meta<C>.constructor` semantics for generic and non-generic classes before final wording.
- `CHECK-LINK`: validate links to `Kind`, `Any`, `Class`, `Metaclass`, `TypeShape`.
- `CHECK-APPLY`: confirm public `apply` failure/validation behavior before adding any error contract.
- `CHECK-HASH`: do not claim process-independent or cross-version hash stability unless specified.
- `NO-COMPILER-STATUS`: synthesized membership witnesses, type pools, closedness analysis, and canonical kernels remain outside public Telosdoc.