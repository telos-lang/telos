# Telosdoc directives and syntax

This page documents the Telosdoc syntax currently recognized by the documentation pipeline and the canonical style contributors should use.

## Comment forms

Use `///` for declaration documentation and `//!` for module-level documentation.

```telos
//! Collection traversal abstractions.
//!
//! Defines [`Iter`] and [`Iterable`].

/// A stateful, single-pass traversal.
class Iter<T> { ... }
```

Module documentation belongs at the module boundary. Do not use a detached `///` block as a substitute for `//!` module documentation.

## Summary

Telosdoc treats the initial prose paragraph as the summary. Put the summary before headings, directives, or fenced examples.

```telos
/// Returns the first element when one exists.
///
/// The collection is not modified.
```

## Supported directives

The structured directive vocabulary is intentionally small:

| Canonical form | Purpose |
| --- | --- |
| `@param name — description` | Documents a value parameter. |
| `@typeparam T — description` | Documents a type parameter. |
| `@returns description` | Documents the returned value when useful. |
| `@raises ErrorType — condition` | Documents a declared raised error/diagnostic. |
| `@see Target` | Adds supplemental declaration references. |

The parser also accepts `@return` and `@throws`, but new documentation SHOULD use `@returns` and `@raises` for consistency.

Use an em dash between a named directive target and its description:

```telos
/// @param lower — Inclusive lower bound.
/// @typeparam G — Concrete [`Generator`] type.
/// @raises ArgumentError — When `upper <= lower`.
```

## `@param`

Use `@param` only when the parameter needs information not already obvious from its name, type, and surrounding prose.

Do not produce boilerplate:

```telos
/// @param index — The index.
```

Prefer meaningful constraints or roles:

```telos
/// @param index — Zero-based position in `0..<size`.
```

## `@typeparam`

Use `@typeparam` when a generic parameter has a semantic role, constraint interpretation, or relationship worth naming.

```telos
/// @typeparam C — Upper bound for instance types represented by accepted class objects.
```

Do not restate `T` as 'the element type' when that is already completely obvious and adds no guidance.

## `@returns`

Use `@returns` when the return semantics need clarification. Do not duplicate the summary merely to fill a directive.

Good:

```telos
/// @returns `None` when the sequence is empty; otherwise the first element.
```

Unnecessary:

```telos
/// Returns the size.
/// @returns The size.
```

## `@raises`

Use `@raises` for a raised public error or diagnostic and state the condition that causes it.

```telos
/// @raises ArgumentError — When `upper <= lower`.
```

Do not use `@raises` for internal assertions, compiler bugs, or failures that are impossible under the public contract.

## `@see`

Use `@see` for supplemental navigation, not as a substitute for explaining an important relationship.

```telos
/// @see Iterable Sequence
```

If `Meta<C>` and `Metaclass` are easy to confuse, the body must explain the distinction even if both also appear in `@see`.

## Declaration references

Use Markdown declaration references in prose:

```telos
/// Use [`Iterable`] when repeated traversal is required.
```

Prefer references attached to meaningful prose rather than bare link dumps.

## Code examples

Fenced code blocks are parsed as examples. Telos examples use the `telos` language tag.

````text
```telos
let value = Option::Some(42)
```
````

Checked example modes are:

| Mode | Meaning |
| --- | --- |
| `run` | Compile and run the example. |
| `no_run` | Compile without running. |
| `compile_fail` | The example is expected not to compile. |
| `ignore` | Do not check the example. |

Spell the mode after the language:

````text
```telos compile_fail
let impossible: Never = value
```
````

Prefer checked examples whenever the surrounding toolchain supports the declaration context. Use `ignore` only when checking is genuinely impractical, not to silence broken examples.

## Planned metadata extensions

`@since` is the accepted planned Telosdoc extension for API availability provenance:

```telos
/// Returns a frozen view of this collection.
///
/// @since 0.7.0
freeze() -> FrozenList<T>
```

It is not yet recognized by the production Telosdoc parser, so do not use it in production source until the implementation lands. The implementation plan is tracked in [`docs/workflow/plans/documentation/telosdoc`](../../workflow/plans/documentation/telosdoc/README.md).

Deprecation is deliberately **not** a Telosdoc directive. It is planned as machine-actionable declaration metadata:

```telos
@deprecated(since: "0.9.0", message: "Use `newApi` instead.")
oldApi() -> Value
```

Generated documentation should render that declaration metadata automatically. Authors must not duplicate it as `/// @deprecated`.

`@experimental` is not planned as a Telosdoc directive. If Telos later introduces API-stability metadata, it requires a separate machine-actionable design.

Other ad-hoc directives such as `@complexity` or `@safety` remain unsupported. Language/API metadata that affects compilation or tooling belongs in declaration attributes when Telos provides such an attribute. Human explanation belongs in prose.

Complexity and safety guidance should currently use Markdown sections:

```telos
/// ## Complexity
/// Linear in the number of elements.
```

## One directive per fact

Keep structured directives concise. Longer conceptual explanations belong in the body, where headings, paragraphs, lists, and examples can express relationships more clearly.