# Planned raisable values, catching, and Result extraction

Status: **non-normative accepted future design**, decomposed 2026-11-16 from
`docs/work/history/buildwork/ratified/errors.md`. This page owns the *target design only*.
It does not supersede the currently normative
[Error model](error-model.md), [Result](result.md),
[Type errors](type-errors.md), or
[bottom-intrinsic errors](bottom-errors.md).

## 1. Target Error capability

The future proposal replaces the current native root class `Error` with a
dispatchable trait and a reified existential:

```telos
trait Error {
  message -> String
  cause -> Option<AnyError> = None
  final native raise() -> Never
}
type AnyError = any Error
trait NetworkError |= Error {}
```

The proposed `cause` body is a provided member, not a default parameter.
The `Error` trait carries no `Eq` or `Hash` supertrait. Grouping traits
such as `NetworkError` derive from `Error` through ordinary supertrait
elaboration, not class inheritance. A value can be raised by virtue of an
explicit conforming witness rather than inheriting class `Error`.

**Current boundary:** `packages/universe/src/diagnostic/error.telos`
still declares `native base class Error is Object` with
`native raise() -> Dynamic`. This target is **not** the current API.

## 2. Component requirements and structured values

Under the target model a `data` component getter can discharge an `Error`
member requirement only if its selector and result type match exactly.
Thus `data ConfigError(message: String)` can satisfy `Error.message`
with an empty conformance body. A component named `cause` with an
incompatible type is a compile-time clash; rename it and implement the
required getter explicitly.

Builtin errors derive their human-readable `message` from structured fields
rather than storing duplicate message state. Leaf errors use the provided
`cause = None`, without a stored cause component. Error identity and
structural equality exclude source origin, trace, help text and displacement.
Legacy `_kind`/`_displaced` exception slots disappear when the class-rooted
error representation is retired.

An existential `AnyError` retains its reified concrete type and trait
witness. A future data value containing an `AnyError` component does not
automatically derive `Eq` or `Hash`: `Error` has neither law as a
supertrait. If equality is performed explicitly at an existential boundary,
the target semantics first distinguishes concrete reified types before
delegating to their public equality surface. This is not a claim of
`AnyError |= Eq`.

## 3. VM-owned raise envelope

```telos
native class Raised {
  native error -> AnyError
  native origin -> SourceLocation
  native traceback -> Traceback
  native help -> Option<String>
}
```

`Raised` is an execution envelope, never structural `data` state. A source
`throw e` requires `e: E` with `E |= Error` and lowers to `e.raise()`.
The error value and its envelope are distinct: source position, trace and
diagnostic help do not affect equality or error classification. Fatal VM
faults bypass this envelope and the ordinary catch path. A host allocator
catastrophe is fatal, not a promise to allocate `Raised` after OOM.

## 4. Catching through type and trait evidence

The proposed `Block#on(_)(_)` matches through the same type-membership
kernel used for other runtime type tests. It admits a concrete error type,
a precise variant such as `IndexingError::Key(_)`, or a dispatchable
grouping trait such as `ParseFailure` or `NetworkError`.

A matched handler binds the error at the matched concrete type or at the
existential `any Tr` for a trait; it may also bind the VM envelope:

```telos
block.on(ParseFailure) { error, raised -> handle(error, raised) }
```

Supertrait elaboration makes every `NetworkError` conformer catchable by
`on(Error)` as well.
Under the proposed existential subtype rule, `any NetworkError <: any Error`. Catching does not give the handler private structural
reflection rights, and does not manufacture a separate subtype relation.
Exact matching, visibility and any future authority restrictions must compose
with the accepted type-test and dispatch specifications.

## 5. Result target and extraction laws

The *future* case name is `Err`; the actual current case remains
`Result::Error`. `Result<T,E>` keeps `E` unconstrained.

```telos
data Result<T, E> {
  Ok(_ value: T)
  Err(_ error: E)
}

impl<T, E> Result<T, E> {
  unwrap() -> T {
    match self {
      Result::Ok(value) => value
      Result::Err(error) => UnwrapError::ErrResult(error, None).raise()
    }
  }
  expect(_ note: String) -> T {
    match self {
      Result::Ok(value) => value
      Result::Err(error) => UnwrapError::ErrResult(error, Some(note)).raise()
    }
  }
}

impl<T, E> Result<T, E> where E |= Error {
  get() -> T {
    match self {
      Result::Ok(value) => value
      Result::Err(error) => error.raise()
    }
  }
}
```

The general `unwrap` and `expect` paths wrap any payload in the structured
future `UnwrapError::ErrResult`. If that payload also conforms to `Error`,
the wrapper's `cause` delegates to it; otherwise there is no `cause`.
The `get` path is deliberately bound by `E |= Error`, so it can raise the
payload itself. The future `Block<T>.attempt()` is proposed to produce
`Result<T, AnyError>` by catching the ordinary raisable plane.

The target `Result::Err` and extraction behavior are **not** silently
added to the current [Result](result.md) contract.

## 6. Adoption dependencies

Promotion requires coordinated compiler/Universe/VM changes:
`trait Error` and conformances, `final` and `Never` on `raise`,
existential witness handling, typed `throw`, matching/catching, VM envelopes,
`Result::Err`, and migration of the existing class-rooted families.
Adopting only the spelling `Err` would not satisfy this design.

See [migration status](migration-status.md) for ordered steps, and
[planned taxonomy](planned-taxonomy.md) for individual data-error targets.
