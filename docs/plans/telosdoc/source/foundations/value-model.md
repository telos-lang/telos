# Planned Telosdoc — value and object foundations

The class-tower documentation must teach one coherent `Any → Object | Value` model. The canonical declaration is the root `primitive abstract base class Any`; its class object is also the runtime value of the top proper type `Any`. The duplicate `intrinsic type Any` should be removed rather than documented.

## `Any` — root value surface

````telos
/// The root class and top type of all observable Telos values.
///
/// Every runtime value belongs to `Any`, including identity-bearing objects,
/// immutable values, class objects, numbers, strings, and reified type-level
/// forms.
///
/// Two major strata sit directly below `Any`:
///
/// - [`Object`] contains values whose identity is the particular object;
/// - [`Value`] contains immutable values whose exact sameness is determined
///   by their semantic value rather than allocation identity.
///
/// `Any` owns behavior that is meaningful for every value, including runtime
/// class observation, string conversion, equality, exact sameness, semantic
/// type testing, and dynamic message operations.
///
/// ## When to use
///
/// Use `Any` when an API truly accepts every Telos value. Prefer a more
/// specific type when the operation relies on stronger guarantees.
///
/// [`AnyForm`] is a more specific type for values known to be reified
/// type-level forms. `Dynamic` is different: it marks a gradual typing
/// boundary rather than a proper type.
///
/// ## Equality and exact sameness
///
/// `==` is semantic equality and may be specialized by a type. `===` asks
/// whether two values are exactly the same Telos value under their value
/// category: object identity for `Object` values and exact semantic value for
/// `Value` values.
export primitive abstract base class Any { ... }
````

### Key members

````telos
/// Returns the exact runtime behavior that classifies this value.
///
/// Runtime class and semantic type are related but are not interchangeable:
/// generic arguments, structural types, and other semantic type information
/// may be more precise than runtime class identity.
primitive class -> Behavior

/// Tests whether this value belongs to `target`.
///
/// Unlike [`Behavior.hasInstance`], `is` follows semantic type membership
/// rather than only runtime class ancestry.
final const intrinsic is<B>(_ target: TestOf<B>) -> Bool

/// Tests exact sameness.
///
/// For [`Object`] values, exact sameness is object identity. For [`Value`]
/// values, it is exact semantic value rather than allocation identity.
///
/// `===` is distinct from `==`, which represents the type's ordinary
/// semantic equality relation.
final const intrinsic ===(_ other: Any) -> Bool
````

The current production comment on `is` describes compiler ownership and reflective absence. Those are implementation facts and should move out of public Telosdoc unless a reflection API specifically needs to state that no method object exists.

## `Object`

````telos
/// The root class of identity-bearing Telos objects.
///
/// `Object` values have stable semantic identity independent of their visible
/// state. Two distinct objects remain distinct even when their fields compare
/// equal.
///
/// Ordinary `class` declarations belong to the `Object` stratum unless the
/// language construct explicitly defines value semantics.
///
/// ## Relationship to `Value`
///
/// [`Object`] and [`Value`] are separate strata beneath [`Any`]. `Object` is
/// therefore not the universal type of all Telos values.
///
/// Use an `Object` bound when an API specifically requires object identity,
/// mutation, identity-based lifecycle, or another facility that does not
/// apply to [`Value`] values.
export primitive base class Object is Any { ... }
````

The public type comment should not discuss runtime attributes, invariant guard tokens, or storage-member attachment; those are member-level/internal contracts.

## `Value`

````telos
/// The root class of immutable values whose identity does not depend on allocation.
///
/// A `Value` is identified by its exact semantic value, not by which runtime
/// allocation happens to represent it. Copying, sharing, moving, or
/// rematerializing its representation cannot create a new observable identity.
///
/// Values are immutable through aliases. A value may contain references to
/// mutable [`Object`] values, but the value's own semantic state does not
/// change in place.
///
/// Numbers, strings, symbols, structural products, and `data` values are
/// examples of the `Value` stratum.
///
/// ## Relationship to `Object`
///
/// `Value` and [`Object`] are separate strata beneath [`Any`]. Use `Value`
/// when an API requires immutable value semantics but does not require the
/// complete declared-component structure of [`Data`].
export primitive abstract base class Value is Any {}
````

## `Data`

````telos
/// The root of immutable data values whose complete state comes from declared components.
///
/// A concrete product `data` value is defined by its declared components
/// after generic substitution. Components remain part of the value's semantic
/// state even when their source access is private.
///
/// `Data` extends [`Value`], so data values do not acquire identity from a
/// particular allocation and cannot be observably mutated in place.
///
/// Use a `data` declaration when the value's state is exactly its declared
/// components. Use an ordinary `class` under [`Object`] when identity or
/// mutable instance state is part of the abstraction.
export primitive abstract base class Data is Value {}
````

## `SumData`

````telos
/// The root of closed sum data types with distinct variants.
///
/// A sum value belongs to exactly one variant of its sum declaration. Each
/// variant may carry its own declared components, and the active variant is
/// part of the value's semantic state.
///
/// `Option`, `Result`, `Bool`, and user-defined sum `data` declarations are
/// representative sum values.
///
/// Like all [`Data`], sum values are immutable values rather than
/// identity-bearing objects.
export primitive abstract base class SumData is Data {}
````

## Editorial notes

- Avoid “reference-identity allocated” in the `Object` summary. Allocation is an implementation choice; semantic identity is the public concept.
- Avoid “structural/canonical representation” in the `Value` summary. Developers need the allocation-independence guarantee, not the runtime representation rule.
- `Data` should explain complete declared state and the product-vs-class choice; internal derived-hash mechanics do not belong here.
- The root `Any` comment is intentionally richer than most types because it is the shortest place to teach the `Object`/`Value` split and `==`/`===` distinction.