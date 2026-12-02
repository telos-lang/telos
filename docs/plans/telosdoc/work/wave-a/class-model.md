# WIP — class objects, metaclasses, and `Behavior`

**Targets:**

- `packages/universe/src/class.telos`
- `packages/universe/src/metaclass.telos`
- `packages/universe/src/behavior.telos`

**Status:** first production-shaped draft with one signature blocker

## `Class`

### Module comment

````telos
//! First-class class objects.
//!
//! A class declaration introduces a class object that participates in normal
//! runtime behavior while also denoting the nominal type of its instances.
````

### Declaration comment

````telos
/// The common base type of first-class class objects.
///
/// Every Telos class declaration has a corresponding class object. A class
/// object can be passed as a value, reflected upon, receive class-side
/// messages, and itself has a runtime class.
///
/// In value position, a class name denotes that class object:
///
/// ```telos
/// class User {}
///
/// let userClass: Class = User
/// ```
///
/// `User` here is the class object, not an instance of `User`.
///
/// A class object also denotes the nominal instance domain of the class and
/// its subclasses. If `Dog` extends `Animal`, the class object `Animal`
/// denotes a type that includes both `Animal` instances and `Dog` instances.
///
/// ## When to use
///
/// Use `Class` when working with class objects without preserving their
/// represented instance type. Prefer [`Meta`] when an API should retain that
/// relationship statically.
///
/// ## Metaclasses
///
/// A class object is itself an object and therefore has an exact runtime
/// class. That class is its [`Metaclass`]. Class-side behavior follows the
/// metaclass hierarchy.
export primitive base class Class is Behavior {
  ...
}
````

### `allocate`

`allocate` is `internal` and should not be used to teach ordinary construction. Proposed narrow internal comment:

````telos
/// Allocates an uninitialized instance for internal construction machinery.
internal primitive allocate() -> Dynamic
````

Do not claim this is the ordinary public constructor API.

---

## `Metaclass`

### Module comment

````telos
//! Runtime classes of class objects.
//!
//! Metaclasses carry class-side behavior and inherit in parallel with the
//! ordinary class hierarchy.
````

### Declaration comment

````telos
/// Represents metaclass objects: the runtime classes of class objects.
///
/// Every class object has an exact runtime class of its own. That class is its
/// metaclass and governs behavior invoked on the class object itself,
/// including class-side methods.
///
/// Metaclass inheritance parallels ordinary class inheritance:
///
/// ```text
/// Dog                 Dog.class
///  ↓                    ↓
/// Animal              Animal.class
/// ```
///
/// This allows class-side behavior inherited by `Animal`'s subclasses to
/// follow the same nominal relationship as instance-side behavior.
///
/// ## When to use
///
/// Most code does not manipulate `Metaclass` values directly. Use a class
/// object—or [`Meta`] when its represented instance type matters—when the goal
/// is to pass or store a class.
///
/// `Metaclass` is primarily useful for reflection over class-side behavior,
/// inheritance, methods, and declaration metadata.
///
/// `Metaclass` is distinct from [`Meta`]: `Meta<C>` classifies class objects
/// by their represented instance type, while `Metaclass` is the runtime class
/// of those class objects.
export primitive class Metaclass is Behavior {}
````

---

## `Behavior`

### Module comment

````telos
//! Reflection shared by classes and metaclasses.
//!
//! [`Behavior`] exposes hierarchy, method, acquisition, and declaration
//! metadata for both instance-side and class-side runtime behavior.
````

### Declaration comment

````telos
/// The shared reflection surface of classes and metaclasses.
///
/// `Behavior` lets reflective code inspect runtime behavior without first
/// distinguishing whether the reflected value is a [`Class`] or
/// [`Metaclass`]. It exposes hierarchy information, declared and effective
/// methods, method acquisition, and declaration metadata.
///
/// ## Instance classification
///
/// `hasInstance(value)` follows `value`'s runtime class ancestry. It is
/// therefore a class-hierarchy query, not a replacement for semantic type
/// membership.
///
/// Use the `is` operation when testing whether a value belongs to an
/// arbitrary Telos type, including types whose semantics are more precise
/// than runtime class ancestry.
export primitive abstract base class Behavior is Object {
  ...
}
````

### `name`

````telos
/// Returns the source-facing name of this behavior.
native name -> String
````

### `methods`

````telos
/// Returns the methods declared directly by this behavior.
///
/// Symbolic-rest declarations are represented once at their declaration
/// level rather than expanded into every selector they may accept.
native methods -> MethodTable
````

### `effectiveMethods`

````telos
/// Returns the methods visible through this behavior after composition.
///
/// The result includes declared, inherited, trait-provided, and forwarded
/// behavior as visible to this reflective surface.
native effectiveMethods -> MethodTable
````

### `acquire`

````telos
/// Acquires the executable implementation described by `descriptor` when the
/// current reflective authority permits it.
///
/// @returns The acquired method, or `MethodAcquisitionError` when the
/// descriptor cannot be acquired through this behavior.
native acquire(_ descriptor: MethodDescriptor)
  -> Result<DynamicMethod, MethodAcquisitionError>
````

Exact-selector overload:

````telos
/// Acquires one exact selector specialization of `descriptor`.
///
/// This does not grant access to other selectors accepted by the same
/// declaration.
native acquire(
  _ descriptor: MethodDescriptor,
  for selector: Selector,
) -> Result<DynamicMethod, MethodAcquisitionError>
````

### `hasInstance`

````telos
/// Tests whether this behavior appears in `value`'s runtime class ancestry.
///
/// This query follows `value.class` and its runtime superclasses. It does not
/// inspect applied generic arguments or structural type membership.
///
/// Use `value.is(type)` for semantic type membership.
///
/// @returns `true` when this behavior classifies `value` directly or appears
/// in its runtime superclass chain.
hasInstance(_ value: Dynamic) -> Bool {
  ...
}
````

## Confirmed source mismatch — `Behavior.superclass`

The class model requires parallel metaclass inheritance:

```text
(C.class).superclass == (C.superclass).class
```

and artifact validation models non-root metaclass superclasses as metaclass references. Current source nevertheless declares:

```telos
native superclass -> Option<Class>
```

`Metaclass` is a sibling of `Class` under `Behavior`, so the result type is too narrow for the shared member.

The likely canonical surface is:

````telos
/// Returns the direct superclass behavior, or `None` at the root of this
/// hierarchy.
native superclass -> Option<Behavior>
````

This accommodates both ordinary class superclasses and parallel metaclass superclasses, including the root metaclass chain through `Class`. Production source must be reconciled before promotion.

## Additional review flags

- `CHECK-CLASS-EXAMPLE`: compile the `let userClass: Class = User` example.
- `CHECK-META-LINK`: verify a bare [`Meta`] link resolves to the intrinsic generic classifier.
- `CHECK-EFFECTIVE-METHODS`: confirm “trait-provided and forwarded” remains exactly the public composition contract.
- `CHECK-ACQUIRE-AUTHORITY`: determine whether “reflective authority” is acceptable public terminology or should be replaced with a more concrete access/visibility description.
- `NO-METHOD-DICTIONARY`: avoid the old “method dictionary” wording in class-level entry points; it sounds like a representation guarantee.