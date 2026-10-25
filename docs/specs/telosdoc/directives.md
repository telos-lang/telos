# Telosdoc Directives

**Status:** Proposed normative specification

Telosdoc directives provide structured presentation information that can be validated against Telos semantics.

Directives do not establish semantic truth.

---

## 1. Canonical v1 directive set

Telosdoc v1 defines exactly these canonical directive names:

| Directive | Purpose |
|---|---|
| `@param` | Document a callable value parameter |
| `@typeparam` | Document a generic/type parameter |
| `@returns` | Describe the meaning of a callable result |
| `@raises` | Describe an error/exception condition |
| `@see` | Record related semantic or external references |

A conforming formatter SHOULD emit these canonical names.

---

## 2. General syntax

Canonical formatting uses an em dash between the directive subject and description where a subject exists.

Examples:

```telos
/// @param value — Value to insert.
/// @typeparam T — Element type.
/// @returns — The inserted element.
/// @raises IndexError — If the index is invalid.
/// @see [`Sequence#append(_)`]
```

For compatibility with existing Telos source, whitespace-only separation MUST also be accepted:

```telos
/// @param value Value to insert.
/// @typeparam T Element type.
/// @returns The inserted element.
/// @raises IndexError If the index is invalid.
```

The em dash is a canonical formatting convention, not a parse requirement.

A compatibility parser MAY also accept historical spellings such as:

```text
@param value: description
@param value - description
@return description
@throws Error description
```

If accepted, non-canonical aliases SHOULD produce a migration/deprecation-style documentation diagnostic.

Canonical output MUST use the v1 directive names.

---

## 3. `@param`

### 3.1 Purpose

`@param` documents the meaning, role, constraints, or usage of an existing callable parameter.

Example:

```telos
/// Returns the element at `index`.
///
/// @param index — Zero-based position in the sequence.
at(_ index) {
    ...
}
```

### 3.2 Resolution

The authored parameter name MUST resolve to a parameter declared by the documented callable.

A documentation tool SHOULD diagnose:

- unknown parameter names;
- duplicate `@param` entries for the same parameter;
- `@param` on a non-callable owner.

Example:

```telos
/// @param index — Position.
at(_ position) {
    ...
}
```

`index` does not become a parameter. The directive is stale or incorrect.

### 3.3 Semantic boundary

`@param` MUST NOT declare:

- the parameter;
- its type;
- ownership/borrowing semantics;
- default arguments;
- calling convention;
- effects.

Those facts remain owned by Telos semantics.

---

## 4. `@typeparam`

### 4.1 Purpose

`@typeparam` documents an existing generic/type parameter.

This is a required v1 directive because it is already used in Telos source.

Example:

```telos
/// Transforms the successful value.
///
/// @typeparam U — Type produced by the transformation.
/// @param f — Transformation callback.
map<U>(_ f: (T) -> U) -> Result<U, E> {
    ...
}
```

### 4.2 Resolution

The authored type-parameter name MUST resolve to a generic/type parameter in the documented owner's applicable generic parameter set.

A documentation tool SHOULD diagnose:

- unknown type parameters;
- duplicate type-parameter documentation;
- `@typeparam` where no corresponding generic parameter scope exists.

### 4.3 Semantic boundary

`@typeparam` MUST NOT establish:

- generic parameter existence;
- variance;
- constraints;
- defaults;
- associated-type bindings.

Those remain semantic facts.

---

## 5. `@returns`

### 5.1 Purpose

`@returns` describes the meaning of a callable's returned value.

Example:

```telos
/// Finds the first matching element.
///
/// @returns — The first matching item, or `None`.
find(_ predicate) -> Option<T> {
    ...
}
```

The directive explains what the result means.

The signature remains the authority for the type `Option<T>`.

### 5.2 Context

`@returns` is valid for callable owners whose semantics include a result.

A documentation tool SHOULD diagnose invalid contexts or multiple conflicting `@returns` directives.

### 5.3 No return-type duplication requirement

Authors SHOULD NOT be required to restate the return type in prose.

This is valid:

```telos
/// @returns — The first matching item, or `None`.
```

A renderer may combine the semantic signature with the Telosdoc description.

---

## 6. `@raises`

### 6.1 Purpose

`@raises` describes an error/exception-like condition associated with a callable.

Example:

```telos
/// Returns the element at `index`.
///
/// @raises IndexError — If `index` is outside the valid range.
at(_ index) {
    ...
}
```

### 6.2 Target

The raised-error subject SHOULD use semantic-reference syntax or an equivalent resolvable declaration name.

A conforming implementation SHOULD attempt to resolve it to an existing semantic declaration where possible.

### 6.3 Semantic boundary

`@raises` is descriptive.

It MUST NOT create an effect, throws set, contract, control-flow edge, or runtime behavior.

If Telos has machine-readable raised-error/effect authority, a documentation tool MAY cross-check `@raises` against it and diagnose a mismatch.

If Telos does not have machine-readable raised-error authority for the declaration, the directive remains advisory presentation.

---

## 7. `@see`

### 7.1 Purpose

`@see` declares related documentation references.

Examples:

```telos
/// @see [`Sequence#append(_)`]
```

```telos
/// @see [`String`]
/// @see [`collections.Vector`]
```

### 7.2 References

`@see` SHOULD use the semantic-link syntax defined in [semantic-links.md](semantic-links.md).

External URLs MAY also be supported as ordinary Markdown links where appropriate.

### 7.3 Semantic boundary

`@see` does not create dependencies, imports, aliases, or semantic edges in the executable program.

A compiled documentation representation may need to retain external-project identity for presentation portability, but that does not make the reference executable semantic authority.

---

## 8. Directives are structurally parsed

Directive recognition MUST be aware of fenced code blocks and inline code.

Example:

````telos
/// Shows directive syntax.
///
/// ```text
/// @param value This is example text.
/// ```
example() {}
````

The `@param` line inside the fence is not a directive.

A conforming implementation MUST NOT parse directives solely using a regular expression over lines beginning with `@`.

---

## 9. Directives not defined by v1

Telosdoc v1 does not define the following directives:

```text
@type
@returntype
@pure
@effect
@requires
@ensures
@invariant
@deprecated
@since
@internal
@author
@summary
@example
@note
@warning
```

Some of these concepts belong to semantic language facilities.

For example:

```telos
@requires(index >= 0)
at(_ index) {
    ...
}
```

is an executable/semantic contract.

Telosdoc may explain it:

```telos
/// ## Preconditions
///
/// `index` must be non-negative.
```

but MUST NOT create a second documentation-level `@requires` authority.

Concepts such as notes, warnings, examples, and sections SHOULD use ordinary Markdown unless a later specification adds a compelling structured need.

---

## 10. Unknown directives

A line that syntactically resembles a Telosdoc directive but uses an unknown directive name SHOULD produce a documentation diagnostic.

Tools MUST NOT silently reinterpret unknown directives as machine-semantic attributes.

A renderer MAY preserve their authored text for recovery or display, but no semantic meaning is implied.

---

## 11. Ordering

Telosdoc does not require one fixed global directive order.

Formatters SHOULD prefer stable, readable grouping, for example:

```text
@typeparam
@param
@returns
@raises
@see
```

Reordering directives MUST NOT alter semantic program behavior.

---

## 12. Examples

### Existing whitespace syntax

```telos
/// Maps a successful result.
///
/// @typeparam U The type of successful value produced by the transformation.
/// @param f A callback that transforms the successful value.
/// @returns A result containing the transformed success value, or the original error.
map<U>(_ f: (T) -> U) -> Result<U, E> {
    ...
}
```

This form is valid v1 input.

### Canonically formatted equivalent

```telos
/// Maps a successful result.
///
/// @typeparam U — The type of successful value produced by the transformation.
/// @param f — A callback that transforms the successful value.
/// @returns — A result containing the transformed success value, or the original error.
map<U>(_ f: (T) -> U) -> Result<U, E> {
    ...
}
```

Both forms express the same Telosdoc structure.
