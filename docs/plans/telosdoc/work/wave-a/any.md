# WIP — `Any`

**Target:** `packages/universe/src/any.telos`
**Status:** first production-shaped draft

## Module comment

Proposed replacement/addition:

````telos
//! Universal value behavior and the root of the Telos class tower.
//!
//! [`Any`] is both the root class of observable values and the top proper type.
//! Universal operations such as runtime-class observation, semantic type
//! testing, equality, exact sameness, and dynamic message sends live here.
````

## Declaration comment

````telos
/// The root class and top proper type of all observable Telos values.
///
/// Every runtime value belongs to `Any`, including identity-bearing objects,
/// immutable values, class objects, numbers, strings, and reified type-level
/// forms.
///
/// The two primary value strata below `Any` are:
///
/// - [`Object`], for values whose semantic identity belongs to the particular
///   object;
/// - [`Value`], for immutable values whose exact sameness does not depend on
///   a particular allocation.
///
/// `Any` is also a first-class type value: the `Any` class object is the
/// runtime value that denotes the top proper type.
///
/// ## When to use
///
/// Use `Any` when an API genuinely accepts every Telos value. Prefer a more
/// specific type whenever the operation depends on stronger guarantees.
///
/// [`AnyForm`] is a more specific type for values known to be reified
/// type-level forms. `Dynamic` is different: it marks a gradual typing
/// boundary rather than an ordinary proper type.
///
/// ## Equality and exact sameness
///
/// `==` is semantic equality and may be specialized by a type. `===` asks
/// whether two values are exactly the same Telos value under their value
/// category: object identity for [`Object`] values and exact semantic value
/// for [`Value`] values.
export primitive abstract base class Any {
  ...
}
````

## High-value member comments

### `class`

````telos
/// Returns this value's exact runtime behavior.
///
/// Runtime class and semantic type are related but are not interchangeable.
/// Generic arguments, structural types, unions, intersections, and other
/// semantic type information can be more precise than runtime class identity.
primitive class -> Behavior
````

Rationale: `Behavior` is the correct return-domain wording because a class object itself is classified by a metaclass. Avoid saying this always returns a `Class`.

### `==`

````telos
/// Tests semantic equality with `other`.
///
/// Equality is type-defined and need not mean object identity. Use `===` when
/// exact sameness rather than the type's ordinary equality relation is
/// required.
const native ==(_ other: Any) -> Bool
````

### `!=`

````telos
/// Tests the inverse of semantic equality with `other`.
const native !=(_ other: Any) -> Bool
````

### `is`

````telos
/// Tests whether this value belongs to the type represented by `target`.
///
/// This follows Telos's semantic type-membership relation. It is more general
/// than class-ancestry reflection: structural types, applied generic types,
/// unions, intersections, and other semantic types are not reducible to
/// `value.class` alone.
///
/// Use [`Behavior.hasInstance`] only when the question is specifically about
/// runtime class ancestry.
final const intrinsic is<B>(_ target: TestOf<B>) -> Bool
````

### `===`

````telos
/// Tests exact sameness with `other`.
///
/// For [`Object`] values, exact sameness is object identity. For [`Value`]
/// values, it is exact semantic value rather than allocation identity.
///
/// `===` is total over Telos values and is distinct from `==`, which is the
/// type's ordinary semantic equality relation.
final const intrinsic ===(_ other: Any) -> Bool
````

### `send(message:)`

````telos
/// Sends the reified `message` to this value.
///
/// The message carries its exact selector, argument-pack type, and
/// caller-expected result type.
primitive send<TSel, A, R>(message: Message<TSel, A, R>) -> R
  where TSel <: Selector, A <: Pack<***: Any>
````

### `doesNotUnderstand`

````telos
/// Handles a message that normal dynamic dispatch could not resolve.
///
/// Implementations may provide fallback behavior or raise an error.
native doesNotUnderstand<TSel <: Selector, A <: Pack<***: Any>, R>(
  _ message: Message<TSel, A, R>
) -> R
````

### `methodFor`

````telos
/// Returns the visible method descriptor for one exact selector, when a
/// unique logical method arm is available.
///
/// This is reflective observation; it does not bind or acquire an executable
/// method.
///
/// @returns The visible descriptor, or `None` when no unique visible arm is
/// available.
final primitive methodFor(_ selector: Selector) -> Option<MethodDescriptor>
````

## Deliberate omissions

The following existing details should **not** survive into public Telosdoc:

- `B2-TOWER-01`, `B2-TYPE-01`, `VALUE-EGAL` invariant identifiers;
- “compiler-owned facade”, “has no runtime Method”, and selector-dispatch implementation notes on `is`;
- hidden-receiver/acquisition implementation detail in `methodFor`.

If those implementation facts are still valuable, retain them as ordinary `//` comments near the implementation or in developer implementation documentation.

## Review flags

- `CHECK-LINK`: verify `Object`, `Value`, `AnyForm`, `Behavior.hasInstance` links resolve from this module.
- `CHECK-HOVER`: ensure the first paragraph is not truncated before “root class and top proper type”.
- `CHECK-EGAL`: verify the short `===` explanation remains aligned with the final opaque/native `Value` semantics.
- `NO-EXAMPLE`: no source example is needed here; the conceptual model is denser and safer than a trivial snippet.