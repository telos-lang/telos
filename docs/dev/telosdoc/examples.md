# Canonical examples

These examples establish the target content and tone for semantically dense Universe documentation. They are models for future source edits; signatures should remain synchronized with the declarations themselves.

## `AnyForm`

````telos
/// The common type of all reified type-level forms, regardless of kind.
///
/// `AnyForm` can hold proper types, type constructors, and other type-level
/// forms whose specific kind is unknown or intentionally erased.
///
/// For example, `Int` is a proper type while `List` is a type constructor:
///
/// ```telos
/// Int       // a proper type
/// List      // a type constructor
/// List<Int> // a proper type produced by applying List
/// ```
///
/// All of these are type-level forms and can therefore be viewed as
/// `AnyForm`.
///
/// ## When to use
///
/// Use `AnyForm` for heterogeneous reflection or APIs that intentionally
/// accept type-level forms of arbitrary kinds.
///
/// Prefer [`Type`] when an API specifically requires a proper type, and
/// [`TypeForm`] when the kind is known and should remain statically visible.
///
/// Reified forms are themselves Telos values and therefore also belong to
/// [`Any`]. `AnyForm` is the more specific type to use when a value is known
/// to be a type-level form.
intrinsic type AnyForm
````

Why this is rich: the one-line declaration sits at a category boundary. The developer must understand both what it accepts and how it differs from `Type` and `Any`.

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
/// [`Kind::Arrow`] describes type-level functions and constructors. For
/// example, an unapplied generic constructor such as `List` accepts a type
/// and produces a type:
///
/// ```text
/// Int       : Type
/// List      : TypeForm<(Type) -> Type>
/// List<Int> : Type
/// ```
///
/// ## When kinds matter
///
/// Most application code does not need to manipulate kinds directly. Kinds
/// are primarily useful in generic type-level APIs and reflection over forms
/// that are not necessarily proper types.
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
  Bound(_ level: Int)
}
````

The top-level comment teaches the model. Advanced binder-level details belong on `Bound`, `Parameter`, `BinderMode`, and `BoundType`, not in the opening explanation of kinds.

## `Meta<C>`

````telos
/// The type of class objects whose instance types are subtypes of `C`.
///
/// `Meta<C>` represents a class itself while preserving a static bound on the
/// instances represented by that class object.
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
/// and still needs to preserve the relationship to the represented instance
/// type. Typical uses include factories, registries, class-based reflection,
/// and operations over a family of subclasses.
///
/// Use [`Class`] when that represented instance type is intentionally erased.
///
/// ## Relationship to `Metaclass`
///
/// `Meta<C>` is a type-level classifier for class objects. It is not the
/// runtime metaclass of a class.
///
/// For a class object `Dog`:
///
/// ```telos
/// Dog        // the class object
/// Dog.class  // Dog's metaclass
/// ```
///
/// `Dog` may inhabit `Meta<Animal>`. `Dog.class` is instead a [`Metaclass`]
/// participating in class-side inheritance.
///
/// @typeparam C — Upper bound of the instance types represented by accepted
/// class objects.
intrinsic type Meta<C: Type>
````

The important point is not simply that `Meta<C>` is generic. It preserves a subtype relationship between a first-class class object and the instances it denotes.

## `Class`

````telos
/// The common runtime type of first-class class objects.
///
/// Every Telos class declaration has a corresponding class object. A class
/// object represents that declaration at runtime and participates in the
/// ordinary object model: it can be passed as a value, inspected, receive
/// messages, and itself have a class.
///
/// ```telos
/// class User {}
///
/// let userClass: Class = User
/// ```
///
/// `User` here is the class object, not an instance of `User`.
///
/// Class objects also denote the nominal type of their instances. Given:
///
/// ```telos
/// class Animal {}
/// class Dog is Animal {}
///
/// let dog = Dog()
/// ```
///
/// `dog.class` is `Dog`, the exact runtime class object of `dog`, while the
/// class object `Animal` denotes the nominal instance domain that also
/// includes instances of subclasses such as `Dog`.
///
/// ## When to use
///
/// Use `Class` when working with class objects without preserving their
/// represented instance type.
///
/// Prefer [`Meta`] when an API should statically preserve that relationship.
///
/// ## Metaclasses
///
/// A class object is itself an object and therefore has a runtime class.
/// That class is its [`Metaclass`]. Class-side methods and inheritance follow
/// the metaclass hierarchy.
export primitive base class Class is Behavior {
  /// Allocates a new instance of this class.
  ///
  /// This low-level operation allocates the instance representation; normal
  /// source construction should use the class's public construction API.
  internal primitive allocate() -> Dynamic
}
````

The `allocate` wording above is intentionally cautious: low-level/internal members may need maintainer-facing contracts, but should not redefine the public construction model.

## `Metaclass`

````telos
/// The runtime class of a class object.
///
/// Every Telos class object is itself an object. Its exact runtime class is
/// its metaclass:
///
/// ```telos
/// class Animal {}
/// class Dog is Animal {}
///
/// Dog.class    // Dog's metaclass
/// Animal.class // Animal's metaclass
/// ```
///
/// A metaclass owns and inherits behavior invoked on the class object itself,
/// including class-side methods.
///
/// ## Class-side inheritance
///
/// Metaclasses mirror ordinary class inheritance. If `Dog` extends `Animal`,
/// then `Dog.class` inherits from `Animal.class`:
///
/// ```text
/// Dog                 Dog.class
///  ↓                    ↓
/// Animal              Animal.class
/// ```
///
/// This parallel hierarchy allows class-side behavior defined for `Animal`
/// to be inherited by `Dog`.
///
/// ## When to use
///
/// Most code does not manipulate `Metaclass` values directly. Use a class
/// object, or [`Meta`] when its represented instance type matters, when the
/// goal is to pass or store a class.
///
/// `Metaclass` is primarily useful for reflection over class-side behavior,
/// inheritance, methods, and attributes.
///
/// `Metaclass` must not be confused with [`Meta`]: `Meta<C>` classifies class
/// objects by their represented instance type, while `Metaclass` is the
/// runtime class of those class objects.
export primitive class Metaclass is Behavior {}
````

## A compact method example

Not every declaration should look like the examples above.

````telos
/// Removes and returns the last element.
///
/// Returns `None` when the collection is empty. The relative order of the
/// remaining elements is unchanged.
///
/// ## Complexity
/// Amortized constant time.
pop() -> Option<T>
````

The method is short because its conceptual surface is small.

## A law-bearing trait example

````telos
/// Describes values with a semantic equality relation.
///
/// Implementations must define an equivalence relation: equality is
/// reflexive, symmetric, and transitive. Generic code may rely on these
/// properties.
///
/// Equality describes semantic value equivalence and does not by itself imply
/// object identity.
trait Eq {
  ...
}
````

The trait is richer than its syntax because implementers create obligations for all generic consumers.