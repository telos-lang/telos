# Planned Telosdoc — class and behavior model

## `Class`

````telos
/// The common base type of first-class class objects.
///
/// Every Telos class declaration has a corresponding class object. A class
/// object can be passed as a value, inspected, receive class-side messages,
/// and itself has a runtime class.
///
/// ```telos
/// class User {}
///
/// let userClass: Class = User
/// ```
///
/// `User` here is the class object, not an instance of `User`.
///
/// A class object also denotes the nominal type of its instances. For:
///
/// ```telos
/// class Animal {}
/// class Dog is Animal {}
///
/// let dog = Dog()
/// ```
///
/// `dog.class` is `Dog`, while the class object `Animal` denotes the
/// nominal instance domain that includes both `Animal` instances and
/// instances of subclasses such as `Dog`.
///
/// ## When to use
///
/// Use `Class` when working with class objects without preserving their
/// represented instance type. Prefer [`Meta`] when an API should retain that
/// relationship statically.
///
/// ## Metaclasses
///
/// A class object is itself an object and therefore has a runtime class. That
/// class is its [`Metaclass`]. Class-side methods and inheritance follow the
/// metaclass hierarchy.
export primitive base class Class is Behavior { ... }
````

## `Metaclass`

````telos
/// Represents metaclass objects: the runtime classes of class objects.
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
/// Metaclasses mirror ordinary class inheritance:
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
/// object—or [`Meta`] when its represented instance type matters—when the goal
/// is to pass or store a class.
///
/// `Metaclass` is primarily useful for reflection over class-side behavior,
/// inheritance, methods, and attributes.
///
/// `Metaclass` is distinct from [`Meta`]: `Meta<C>` classifies class objects
/// by their represented instance type, while `Metaclass` is the runtime class
/// of those class objects.
export primitive class Metaclass is Behavior {}
````

## `Behavior`

````telos
/// The shared reflection surface of classes and metaclasses.
///
/// `Behavior` exposes the runtime behavior associated with a class or
/// metaclass: its superclass, declared and effective methods, attached
/// metadata, and exact method acquisition.
///
/// Values of `Behavior` are useful when reflection should work uniformly
/// over instance-side and class-side behavior without requiring the caller to
/// know whether the reflected object is a [`Class`] or [`Metaclass`].
///
/// ## Instance classification
///
/// `hasInstance(value)` follows the runtime class ancestry of `value`. It is
/// therefore a class-hierarchy query, not a replacement for semantic type
/// membership.
///
/// Use the `is` operation when testing whether a value belongs to an
/// arbitrary Telos type, including types whose semantics are more precise
/// than runtime class ancestry.
export primitive abstract base class Behavior is Object { ... }
````

## Key member comments

````telos
/// The direct superclass of this behavior, or `None` at the root of its
/// hierarchy.
native superclass -> Option<Class>

/// The source-facing name of this behavior.
native name -> String

/// Returns methods declared directly by this behavior.
native methods -> MethodTable

/// Returns the methods available after inheritance, trait-provided behavior,
/// forwarding, and other visible method composition.
native effectiveMethods -> MethodTable

/// Tests whether `value` has this behavior in its runtime class ancestry.
///
/// This is a class-hierarchy query. It does not inspect generic arguments or
/// structural type membership; use `is` for semantic type membership.
///
/// @returns `true` when this behavior is the exact runtime class of `value`
/// or one of its runtime superclasses.
hasInstance(_ value: Dynamic) -> Bool { ... }
````

## Editorial notes

- The `Class` comment should not call class objects “instantiable object types”; that phrasing collapses the class object and the instance type.
- The `Metaclass` comment should open with “runtime class of a class object,” because that is the shortest disambiguating definition.
- `Behavior` should explain *why* it exists: one reflection surface over both sides of the class model.
- Method-table and acquisition details belong on their members, not in the opening paragraph.