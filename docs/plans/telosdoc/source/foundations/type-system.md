# Planned Telosdoc — type system foundations

The blocks below are intended source comments for the canonical type-form and kind declarations. They intentionally explain the developer model without specification IDs or compiler implementation terminology.

## `TypeForm<K>`

````telos
/// The type of reified type-level forms whose kind is `K`.
///
/// A type-level form is a type, type constructor, row, or other entity that
/// participates in Telos's type-level language. Its kind describes what sort
/// of form it is.
///
/// Proper types such as `Int` and `List<Int>` have kind `Kind::Type`.
/// An unapplied constructor such as `List` has an arrow kind because it
/// accepts a type and produces another type.
///
/// ## When to use
///
/// Most application code should use [`Type`] when it specifically needs a
/// proper type. Use `TypeForm<K>` when a generic or reflective API needs to
/// preserve or constrain the kind of a type-level form.
///
/// Use [`AnyForm`] when the kind is intentionally unknown or erased.
///
/// @typeparam K — Kind of the represented type-level form.
intrinsic type TypeForm<K: Kind>
````

Editorial intent: define *form* and *kind* before discussing any low-level representation. The declaration should teach why `K` exists, not how forms are stored.

## `AnyForm`

````telos
/// The common type of all reified type-level forms, regardless of kind.
///
/// `AnyForm` can hold proper types, type constructors, and other type-level
/// forms when their specific kind is unknown or intentionally erased.
///
/// For example:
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
/// Use `AnyForm` for heterogeneous type-level reflection or APIs that
/// intentionally accept forms of different kinds.
///
/// Prefer [`Type`] when an API requires a proper type, and [`TypeForm`] when
/// the kind should remain statically visible.
///
/// Reified forms are themselves Telos values and therefore also belong to
/// [`Any`]. `AnyForm` is the more specific type to use when the value is
/// known to be a type-level form.
intrinsic type AnyForm
````

## `Type`

````telos
/// The type of reified proper types.
///
/// A proper type classifies Telos values. Examples include nominal
/// classes, data types, applied generic types, structural types, unions,
/// intersections, `Any`, and `Never`.
///
/// `Type` is the `Kind::Type` specialization of [`TypeForm`]:
///
/// ```telos
/// type Type = TypeForm<Kind::Type>
/// ```
///
/// An unapplied type constructor is not necessarily a `Type`. For example,
/// `List` has an arrow kind, while `List<Int>` is a proper type.
///
/// ## When to use
///
/// Use `Type` for APIs that accept or return types as values. Use
/// [`AnyForm`] only when non-type forms such as unapplied constructors must
/// also be accepted.
type Type = TypeForm<Kind::Type>
````

## `SubtypeOf<B>`

````telos
/// The type of reified proper types known to be subtypes of `B`.
///
/// `SubtypeOf<B>` preserves a subtype bound while a type itself is passed as
/// a value. A value of this type may represent `B` or any more specific
/// proper type.
///
/// ## When to use
///
/// Use `SubtypeOf<B>` when an API accepts type values but must retain the
/// guarantee that every accepted type is usable where `B` is expected.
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
/// ## When to use
///
/// Use `TestOf<B>` when the type being tested is selected at runtime:
///
/// ```telos
/// fn accepts<B>(value: Any, type: TestOf<B>) -> Bool {
///   type.admits(value)
/// }
/// ```
///
/// Use [`SubtypeOf`] when only a static subtype bound is needed. Not every
/// subtype-bounded type value is necessarily available as a runtime test.
///
/// @typeparam B — Static upper bound of values produced by successful
/// narrowing.
intrinsic type TestOf<B: Type>
````

## `Narrow<B>`

````telos
/// Provides runtime membership testing and narrowing to `B`.
///
/// `Narrow<B>` is the reusable capability behind runtime-selected type
/// tests. It does not define a separate notion of type membership: successful
/// narrowing means that the value satisfies Telos's ordinary semantic
/// membership relation for the represented type.
///
/// `admits(value)` is true exactly when `narrow(value)` succeeds.
///
/// ## When to use
///
/// Implement or accept `Narrow<B>` when an abstraction needs membership
/// behavior without requiring a specific type-value representation.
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

## `Meta<C>`

````telos
/// The type of class objects whose instance types are subtypes of `C`.
///
/// `Meta<C>` represents a class itself while preserving a static bound on
/// the instances denoted by that class object.
///
/// ```telos
/// class Animal {}
/// class Dog is Animal {}
///
/// let animalClass: Meta<Animal> = Animal
/// let dogClass: Meta<Animal> = Dog
/// ```
///
/// `Dog` is accepted as `Meta<Animal>` because `Dog` is a subtype of
/// `Animal`.
///
/// ## When to use
///
/// Use `Meta<C>` when an API receives a class object rather than an instance
/// and still needs to preserve the represented instance type. Typical uses
/// include factories, registries, class-based reflection, and operations over
/// a family of subclasses.
///
/// Use [`Class`] when the represented instance type is intentionally erased.
///
/// ## Relationship to `Metaclass`
///
/// `Meta<C>` classifies **class objects**. It is not the runtime metaclass of
/// a class.
///
/// ```telos
/// Dog        // class object
/// Dog.class  // Dog's metaclass
/// ```
///
/// `Dog` may inhabit `Meta<Animal>`; `Dog.class` is instead a
/// [`Metaclass`] that participates in class-side inheritance.
///
/// @typeparam C — Upper bound of the instance types represented by accepted
/// class objects.
intrinsic type Meta<C: Type>
````

## `Any` ownership

`Any` is not planned as a separate intrinsic type declaration. The duplicate `intrinsic type Any` should be removed. The canonical top proper type is represented by the root `primitive abstract base class Any`, and its class object is the runtime value of that type.

The production Telosdoc for `Any` therefore lives only in [value-model.md](value-model.md). Type-system documentation should reference that declaration rather than create a second public `Any` entry.

## `Never`

````telos
/// The bottom proper type, with no runtime values.
///
/// `Never` is a subtype of every proper type. It describes computations or
/// branches that cannot produce a value, and can represent impossible states
/// in generic APIs.
///
/// A value can never successfully satisfy a runtime membership test for
/// `Never`.
intrinsic type Never
````

## `Kind`

````telos
/// Describes what kind of type-level form a value represents.
///
/// A kind plays for type-level forms roughly the role that a type plays for
/// ordinary values:
///
/// - a type classifies values;
/// - a kind classifies type-level forms.
///
/// [`Kind::Type`] is the kind of proper types such as `Int`, `String`,
/// `List<Int>`, unions, records, and callable types.
///
/// [`Kind::Arrow`] describes type-level functions and constructors. An
/// unapplied generic constructor such as `List` accepts a type and produces
/// another type:
///
/// ```text
/// Int       : Type
/// List      : TypeForm<(Type) -> Type>
/// List<Int> : Type
/// ```
///
/// ## When kinds matter
///
/// Most application code does not manipulate kinds directly. Kinds matter in
/// generic type-level programming and reflection over forms that are not
/// necessarily proper types.
///
/// Use [`Type`] when an operation specifically requires a proper type. Use
/// [`TypeForm`] when an operation should retain or constrain a form's kind.
///
/// Kinds classify type-level forms; they are not runtime classes.
export const intrinsic data Kind {
  /// The kind of proper types: forms that classify ordinary values.
  Type

  /// A type-level function with the given parameters and result classifier.
  Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)

  /// A row whose fields have the supplied classifier.
  Row(_ field: Type)

  /// A reference to an earlier kind-valued parameter of an enclosing arrow.
  ///
  /// This case primarily appears when reflecting dependent type-level
  /// signatures; ordinary application code rarely constructs it directly.
  Bound(_ level: Int)
}
````

## `Parameter` and `BinderMode`

These are important but should not inflate the top-level `Kind` comment.

````telos
/// Describes one parameter of an arrow kind.
///
/// A parameter records both the classifier of accepted arguments and how the
/// binder collects them.
export const intrinsic data Parameter(
  /// How arguments are collected for this parameter.
  _ mode: BinderMode,

  /// Classifier required for each accepted argument.
  _ element: Type,
)

/// Describes how one type-level parameter collects arguments.
export const intrinsic data BinderMode {
  /// Accepts one argument, as in `T`.
  Single

  /// Collects a positional pack, as in `*Ts`.
  Positional

  /// Collects a labeled pack, as in `**Ls`.
  Labeled

  /// Collects both positional and labeled arguments, as in `***Es`.
  Complete

  /// Collects record fields, as in `**Fs`.
  Fields
}
````

## `BoundType<L>`

````telos
/// Refers to an earlier type-valued parameter of an enclosing arrow kind.
///
/// `BoundType<L>` appears in dependent type-level signatures whose later
/// parameter or result classifier depends on an earlier type parameter.
///
/// Most application code does not name `BoundType` directly.
///
/// @typeparam L — Binder level of the earlier type-valued parameter.
export intrinsic type BoundType<L: Int>
````

## `Dynamic`

````telos
/// Marks a gradual typing boundary.
///
/// `Dynamic` allows a value to cross a boundary where its precise static type
/// is intentionally not tracked. Static guarantees are recovered only when
/// the value crosses back into statically typed code.
///
/// `Dynamic` is not a proper type value and must not be treated as another
/// inhabitant of [`Type`]. Use `Any` when an API is statically known to
/// accept every Telos value; use `Dynamic` only when static type information
/// is intentionally deferred.
export const Dynamic = Boundary::Dynamic
````

## Key `TypeForm` member comments

The type-level container docs establish the model; individual members should remain compact.

````telos
impl<K: Kind> TypeForm<K> {
  /// The kind that classifies this type-level form.
  const native kind -> Kind

  /// Returns a one-level public structural view of this form.
  ///
  /// The result describes the form without exposing compiler representation.
  const native shape -> TypeShape

  /// Returns a human-readable representation of this form.
  ///
  /// Use this for diagnostics and presentation, not for semantic identity.
  const native display -> String

  /// Tests semantic identity with another reified type-level form.
  const native ==(_ other: AnyForm) -> Bool

  /// Returns a hash consistent with semantic type-form identity.
  const native hash -> Int

  /// Applies this arrow-kinded form to `arguments`.
  ///
  /// Use `apply` when the constructor itself is selected as a value. Ordinary
  /// source type application should use normal type-application syntax.
  const native apply(***arguments: Any) -> Any
}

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

## Editorial notes

- Do not use “classifier” alone where “type of reified proper types” is clearer; introduce the formal term only after the developer model is established.
- Do not mention runtime membership kernels, witness synthesis, type pools, or closedness checks.
- Keep `AnyForm` / `Type` / `Any` contrast explicit because those names are adjacent and easy to confuse.
- Keep `SubtypeOf` / `TestOf` contrast explicit because the difference determines whether runtime-selected membership is legal.
- `Meta<C>` must always carry the `Metaclass` distinction.