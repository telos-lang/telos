# Telosdoc Diagnostics

**Status:** Proposed normative specification

Telosdoc diagnostics report problems in documentation syntax, attachment, structured directives, semantic references, examples, migration compatibility, and documentation consistency.

Telosdoc diagnostics are **documentation/tooling diagnostics**.

They are not a second semantic-program diagnostic authority.

---

## 1. Authority boundary

A Telosdoc diagnostic MAY report that documentation is:

- malformed;
- detached;
- ambiguous;
- stale;
- inconsistent with an existing semantic fact;
- non-canonical;
- using a legacy compatibility form.

A Telosdoc diagnostic MUST NOT establish semantic truth.

For example:

```telos
/// @param index — Position to read.
at(_ position) {
    ...
}
```

may produce an unknown-parameter documentation diagnostic.

It MUST NOT create a parameter named `index`, rename `position`, or alter the callable signature.

Similarly:

```telos
/// @raises IndexError — If the index is invalid.
```

MUST NOT create a semantic raises/effect contract.

---

## 2. Diagnostic domain

Telosdoc diagnostics SHOULD use a distinct code namespace:

```text
telosdoc.*
```

They SHOULD remain distinguishable from ordinary parser/type/semantic/runtime diagnostics.

A tool MAY merge Telosdoc diagnostics with other diagnostics for presentation, but MUST preserve their Telosdoc domain.

---

## 3. Severity

Telosdoc diagnostics MAY have implementation-defined severities such as:

```text
error
warning
information
hint
```

Severity does not alter the authority boundary.

Ordinary compilation MAY succeed in the presence of documentation diagnostics unless the invoked command explicitly requests documentation checking.

A documentation-quality command such as:

```text
telos doc --check
```

MAY define a stricter failure policy.

The specification of that command MUST NOT imply that documentation prose becomes executable semantic authority.

---

## 4. Attachment diagnostics

Tools SHOULD support diagnostics equivalent to:

| Code | Meaning |
|---|---|
| `telosdoc.dangling` | Documentation block does not attach to a valid owner |
| `telosdoc.misplaced_inner_doc` | `//!` appears outside the valid module/package preamble role |
| `telosdoc.duplicate_module_doc` | More than one independent module documentation authority is declared |
| `telosdoc.duplicate_owner_doc` | Multiple directly declared records claim the same owner where merging is not defined |

Example:

```telos
/// Detached documentation.

class Example {}
```

SHOULD be diagnosable as dangling documentation.

---

## 5. Summary diagnostics

A documentation-checking tool MAY diagnose a document without an initial prose summary.

Recommended code:

```text
telosdoc.missing_summary
```

Example:

```telos
/// ## Complexity
///
/// O(n).
find(_ predicate) {
    ...
}
```

This is structurally valid Markdown but lacks the preferred first prose paragraph.

A missing summary MUST NOT make the underlying declaration semantically invalid.

---

## 6. Directive diagnostics

Tools SHOULD support diagnostics equivalent to:

| Code | Meaning |
|---|---|
| `telosdoc.unknown_directive` | Directive name is not recognized |
| `telosdoc.invalid_directive` | Directive syntax or context is invalid |
| `telosdoc.duplicate_param` | Same semantic parameter documented more than once |
| `telosdoc.unknown_parameter` | `@param` subject does not resolve |
| `telosdoc.duplicate_typeparam` | Same semantic type parameter documented more than once |
| `telosdoc.unknown_typeparam` | `@typeparam` subject does not resolve |
| `telosdoc.invalid_returns` | `@returns` is used in an invalid context |
| `telosdoc.raises_not_declared` | `@raises` contradicts machine-readable raises authority where such authority exists |

Directive diagnostics validate documentation against semantic entities already established by Telos.

They MUST NOT synthesize missing semantic entities.

---

## 7. Semantic-reference diagnostics

Tools SHOULD support:

```text
telosdoc.unresolved_reference
telosdoc.ambiguous_reference
```

Unresolved example:

```telos
/// See [`DoesNotExist`].
```

Ambiguous references MUST NOT be resolved by arbitrary first-match behavior.

A renderer MAY preserve the authored reference text even when resolution fails.

---

## 8. Example diagnostics

Tools SHOULD support diagnostics equivalent to:

```text
telosdoc.unclosed_fence
telosdoc.invalid_example_mode
```

Example:

````telos
/// ```telos invalid_mode
/// foo()
/// ```
````

The example may be retained for recovery, but the mode is not canonical v1 syntax.

Because executable doctests are deferred, v1 diagnostics do not require running example code.

---

## 9. Compatibility and migration diagnostics

Tools MAY report compatibility diagnostics for accepted legacy syntax.

Recommended codes include:

```text
telosdoc.legacy_directive
telosdoc.legacy_module_documentation
telosdoc.legacy_module_documentation_shadowed
telosdoc.legacy_language_tag
```

A compatibility diagnostic SHOULD NOT reject a form that the compatibility specification requires the parser to accept.

Canonical formatting MAY rewrite accepted legacy forms to current Telosdoc syntax.

See [compatibility-and-migration.md](compatibility-and-migration.md).

---

## 10. Legacy module-documentation shadowing

During migration, a module may contain both:

```telos
//! Canonical Telosdoc module documentation.

@!documentation("Legacy module documentation")
```

The Telosdoc `//!` record is the human-documentation authority.

A tool MAY diagnose the legacy metadata as shadowed:

```text
telosdoc.legacy_module_documentation_shadowed
```

The diagnostic does not remove or alter the legacy metadata's compatibility behavior for consumers that have not yet migrated.

---

## 11. Semantic consistency diagnostics

Where Telos exposes machine-readable semantic facts, Telosdoc tooling MAY compare documentation against them.

Examples include:

- `@param` against actual callable parameters;
- `@typeparam` against actual generic parameters;
- `@raises` against an authoritative machine-readable raises/effect contract;
- semantic links against actual declarations/members.

The result is documentation validation.

The documentation text MUST NOT become the fallback semantic authority when the check fails.

---

## 12. Source ranges and labels

Diagnostics SHOULD identify the most precise authored Telosdoc source range available.

Where useful, a diagnostic MAY include labels pointing to both:

- the documentation reference/directive;
- the corresponding semantic declaration or parameter.

For example:

```text
telosdoc.unknown_parameter

documentation references `index`

declared parameter:
    position
```

Exact rendering is not normative.

Structured diagnostic identity and source correspondence are more important than prose formatting.

---

## 13. Rendered diagnostics

The normative specification does not mandate one terminal rendering.

Human-readable output SHOULD be consistent with Telos's general diagnostic design direction, but renderers MAY target:

- terminal;
- LSP;
- JSON;
- generated documentation reports;
- IDE problem views.

The diagnostic code and semantic meaning must remain stable across renderers.

---

## 14. Suppression and policy

The normative core does not define a source-level Telosdoc suppression syntax.

Tools MAY define command-level policy for:

- which severities fail `--check`;
- whether compatibility diagnostics are shown;
- whether missing summaries are required;
- whether undocumented public APIs are warned about.

Such policy MUST NOT silently redefine Telos language semantics.

---

## 15. Non-goals

Telosdoc diagnostics do not:

- replace parser/type/semantic diagnostics;
- create contracts;
- define visibility;
- affect dispatch;
- make documentation executable;
- establish artifact ownership.

They report presentation-quality and presentation-consistency problems only.
