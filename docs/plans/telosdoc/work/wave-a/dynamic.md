# WIP — `Dynamic` boundary

**Target:** `packages/universe/src/type/boundary.telos`
**Status:** first production-shaped draft

## Module comment

````telos
//! The gradual typing boundary.
//!
//! [`Dynamic`] marks a boundary where precise static type information is
//! intentionally deferred. It is not an ordinary proper type value.
````

## `Boundary`

````telos
/// Identifies type-system boundary markers that are not ordinary proper types.
export const intrinsic data Boundary {
  /// The gradual boundary where precise static type information is deferred.
  Dynamic
}
````

## `Dynamic`

````telos
/// Marks a gradual typing boundary.
///
/// `Dynamic` allows a value to cross a boundary where its precise static type
/// is intentionally not tracked. Static guarantees are recovered only when
/// the value crosses back into statically typed code.
///
/// `Dynamic` is not a proper type value and is not an inhabitant of [`Type`].
/// Use [`Any`] when an API is statically known to accept every Telos value;
/// use `Dynamic` only when static type information is intentionally deferred.
export const Dynamic = Boundary::Dynamic
````

## Review flags

- `CHECK-RECOVERY`: keep “static guarantees are recovered” only if the boundary-checking semantics remain the accepted public formulation.
- `CHECK-LINK`: verify `Type` and `Any` resolve across modules.
- `NO-DESCRIPTOR-CASE`: do not mention internal descriptor representation or absence of a `TypeDescriptor` case in public Telosdoc.