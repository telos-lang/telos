# WIP — kinds and binder modes

**Target:** `packages/universe/src/type/domain.telos`
**Status:** first production-shaped draft

## Module comment

````telos
//! Kinds and binder modes for type-level forms.
//!
//! A kind classifies a reified type-level form. Arrow kinds describe
//! type-level functions and constructors; binder modes describe how their
//! arguments are collected.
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
/// [`Kind::Arrow`] describes type-level functions and constructors. For
/// example:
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
  /// The kind of proper types: forms that classify Telos values.
  Type

  /// A type-level function with the supplied parameter classifiers and result
  /// classifier.
  Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)

  /// A record-row kind whose fields have the supplied classifier.
  Row(_ field: Type)

  /// Refers to an earlier arrow parameter whose classifier is `Kind`.
  ///
  /// `level` counts from the first parameter of the enclosing arrow.
  Bound(_ level: Int)
}
````

## `Parameter`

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
````

## `BinderMode`

````telos
/// Describes how one type-level parameter collects arguments.
export const intrinsic data BinderMode {
  /// Accepts one argument, as in `T`.
  Single

  /// Collects positional arguments, as in `*Ts`.
  Positional

  /// Collects labeled pack arguments, as in `**Ls`.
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
/// parameter or result classifier depends on an earlier parameter classified
/// by [`Type`].
///
/// `L` counts from the first parameter of the enclosing arrow. Most
/// application code does not name `BoundType` directly.
///
/// @typeparam L — Binder level of the earlier type-valued parameter.
export intrinsic type BoundType<L: Int>
````

## Why this split

The top-level `Kind` comment teaches only the public mental model. Dependent-binder details stay on `Kind::Bound` and `BoundType`, where a developer encountering those forms can learn them without making every `Kind` hover read like a type-theory chapter.

## Review flags

- `CHECK-KIND-SYNTAX`: the `(Type) -> Type` notation is conceptual `text`, not source syntax; keep it that way unless the documentation renderer has a canonical kind-display notation.
- `CHECK-ROW`: verify “record-row kind” remains the preferred public term after row/reflection documentation settles.
- `CHECK-LEVEL`: authoritative domain spec says levels count from the first parameter of the declaration's outermost arrow; confirm the shorter “enclosing arrow” wording cannot mislead in nested display contexts.
- `NO-TELESCOPE-TUTORIAL`: substitution, higher-rank exclusions, and elaboration rules belong in deeper language docs rather than the entry-point Telosdoc.