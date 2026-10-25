# Telosdoc

**Status:** Proposed normative specification

Telosdoc is the canonical source-documentation format for Telos. It defines documentation text, structured documentation directives, semantic cross-references, examples, ownership, source-level attachment rules, documentation diagnostics, artifact retention, source-free availability, and compatibility/migration behavior.

Telosdoc is a **presentation system**. It is not a source of executable or semantic truth.

> **Telosdoc explains semantic entities; it does not define them.**

This directory specifies the language-facing and product-facing Telosdoc contract. Implementation architecture, compiler data structures, artifact wire schemas, LSP integration, and migration mechanics are specified separately under `docs/implementation-spec/telosdoc/`.

---

## 1. Scope

Telosdoc v1 defines:

- declaration documentation using `///`;
- module/package documentation using `//!`;
- documentation block formation and normalization;
- declaration attachment and canonical ownership;
- a Markdown-based documentation dialect;
- summaries derived from the first prose paragraph;
- structured directives:
  - `@param`
  - `@typeparam`
  - `@returns`
  - `@raises`
  - `@see`
- semantic links to Telos declarations and members;
- recognized Telos code-example fence modes;
- documentation-specific diagnostics;
- explicit documentation retention for `.telosc`;
- source-free documentation guarantees when presentation is retained;
- public/private documentation publication rules;
- compatibility with existing Telos/Phaldoc source;
- staged migration from legacy `@!documentation(...)`.

The following are not part of the normative v1 core:

- executable doctest semantics;
- runtime documentation reflection;
- inherited/effective documentation;
- documentation-defined contracts or effects;
- arbitrary user-defined documentation directives.

Those areas MAY be specified later without changing the authority boundary defined here.

---

## 2. Authority boundary

Telosdoc is **presentation authority only**.

A Telosdoc document MAY describe semantic facts already established by the language, compiler, module system, contract system, or attributes. A Telosdoc document MUST NOT establish or override those facts.

Documentation text and directives MUST NOT establish or alter:

- type identity;
- parameter types;
- return types;
- generic constraints;
- visibility;
- effects or purity;
- contracts such as preconditions, postconditions, or invariants;
- dispatch identity;
- trait/protocol conformance;
- deprecation semantics;
- runtime behavior;
- executable code;
- module export authority;
- semantic identity;
- semantic/query fingerprints.

The governing direction is:

```text
semantic facts
    ↓
documentation presentation
```

The reverse relationship is invalid:

```text
documentation prose
    ✗
semantic truth
```

A tool MAY compare Telosdoc against semantic facts and produce documentation diagnostics. Such diagnostics do not turn Telosdoc into semantic authority.

---

## 3. Canonical source forms

Telosdoc v1 recognizes two line-comment forms:

```telos
/// Declaration documentation.
//! Module/package documentation.
```

The forms have distinct ownership semantics:

| Form | Meaning |
|---|---|
| `///` | Outer documentation attached to the following documentable declaration |
| `//!` | Module/package documentation in the module preamble |

The following are ordinary comments and MUST NOT be interpreted as Telosdoc:

```telos
//// ordinary comment
// ! ordinary comment
// ordinary comment
```

Telosdoc v1 does not define a block-documentation form such as `/** ... */`.

Ordinary Telos block comments may exist independently. Their existence does not imply a Telosdoc block form.

See [language-format.md](language-format.md).

---

## 4. Canonical ownership

Documentation is owned by the canonical semantic entity it documents, not by a textual name.

A conforming implementation MUST NOT use any of the following as documentation identity:

- display names;
- unqualified textual names;
- “first declaration with this name” behavior;
- debug-formatted identifiers;
- incidental source ordering where a canonical identity exists.

Conceptually documentable categories include:

- modules;
- declarations;
- callables;
- fields;
- variants and canonically identified variant members;
- data components;
- static domains/cases;
- associated types;
- type members;
- other entities only when Telos defines a canonical identity suitable for the required documentation lifetime.

A construct without an adequate canonical identity MUST NOT gain durable documentation ownership merely by inventing display-name identity.

See [attachment-and-ownership.md](attachment-and-ownership.md).

---

## 5. Markdown and summary model

Telosdoc content uses a Markdown dialect based on CommonMark with:

- fenced code blocks;
- pipe tables;
- semantic Telos links;
- Telosdoc directives.

Raw HTML MUST NOT be interpreted as active HTML by the language-level Telosdoc contract.

The first prose paragraph is the documentation summary. There is no `@summary` directive.

A renderer SHOULD generate declaration and module titles from semantic information rather than requiring documentation authors to repeat declaration names as headings.

See [language-format.md](language-format.md).

---

## 6. Structured directives

Telosdoc v1 defines exactly these canonical structured directives:

```text
@param
@typeparam
@returns
@raises
@see
```

The directives are descriptive presentation data. They do not duplicate semantic authority.

Examples:

```telos
/// Transforms the successful value.
///
/// @typeparam U — Result type produced by `f`.
/// @param f — Callback applied to the successful value.
/// @returns — A transformed result preserving any existing error.
/// @raises ConversionError — If the callback cannot produce a value.
/// @see [`Result`]
map<U>(_ f: (T) -> U) -> Result<U, E> {
    ...
}
```

Existing repository syntax without an em dash remains valid:

```telos
/// @typeparam U Result type produced by the transformation.
/// @param f Callback applied to the successful value.
/// @returns A transformed result.
```

Canonical formatting MAY use `—`, but parsers MUST accept the whitespace form required by existing Telos source.

See [directives.md](directives.md).

---

## 7. Semantic links

Telosdoc supports semantic references such as:

```text
[`String`]
[`collections.Vector`]
[`Object#methodFor(_)`]
[`Number::new(_)`]
[`#at(_)`]
[`::new(_)`]
```

A semantic link denotes a compiler-resolvable semantic target rather than an arbitrary display string.

Resolution MUST:

- use the documented entity's semantic context;
- preserve instance/class or equivalent member side;
- preserve full selector/callable identity where required;
- diagnose ambiguity rather than selecting an arbitrary match.

See [semantic-links.md](semantic-links.md).

---

## 8. Examples

Telosdoc v1 recognizes these Telos fence forms:

````text
```telos
...
```

```telos no_run
...
```

```telos compile_fail
...
```

```telos ignore
...
```
````

For migration compatibility, `phalcom` MAY be accepted as an alias for a Telos code fence.

Recognition and retention of example mode are normative in v1. Execution of examples is deferred.

See [examples.md](examples.md).

---

## 9. Documentation diagnostics

Telosdoc diagnostics belong to a documentation/tooling domain.

Malformed, stale, ambiguous, or inconsistent documentation MAY produce documentation diagnostics. Such diagnostics MUST NOT silently redefine the semantic validity of the Telos program.

A documentation-quality command MAY choose stricter failure policy than ordinary compilation.

See [diagnostics.md](diagnostics.md).

---

## 10. Artifact retention and source-free guarantees

Documentation retention is an explicit distribution policy, independent of executable semantics.

The normative retention levels are:

```text
None
Public
All
```

When documentation is retained in `.telosc`, it is carried through the existing `PRESENTATION` capability/section. Stripping presentation MUST NOT affect execution or semantic compiler authority.

A retained documentation artifact MUST be usable without access to the original `.ph` source.

See [artifact-retention.md](artifact-retention.md).

---

## 11. Compatibility and migration

Telosdoc is the successor architecture to historical **Phaldoc** work.

Compatibility requirements include:

- existing `///` source documentation;
- existing `//!` module documentation;
- existing `@typeparam` usage;
- existing whitespace directive syntax;
- legacy `phalcom` code fences where required.

Legacy `@!documentation(...)` is a staged migration concern, not a second permanent Telosdoc authority.

Telos `//!` is the intended human-authored module documentation authority.

See [compatibility-and-migration.md](compatibility-and-migration.md).

---

## 12. Normative language

The key words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** are used normatively.

Where a document explicitly marks behavior as compatibility or deferred, that behavior does not redefine the v1 core contract.

---

## 13. Specification map

| File | Authority |
|---|---|
| [README.md](README.md) | Scope, terminology, authority boundary |
| [language-format.md](language-format.md) | Markers, blocks, normalization, Markdown, summaries |
| [attachment-and-ownership.md](attachment-and-ownership.md) | Attachment and canonical documentation ownership |
| [directives.md](directives.md) | Structured directive grammar and meaning |
| [semantic-links.md](semantic-links.md) | Semantic reference syntax and resolution contract |
| [examples.md](examples.md) | Code-example fence syntax and v1 execution boundary |
| [diagnostics.md](diagnostics.md) | Documentation diagnostic domain and normative categories |
| [artifact-retention.md](artifact-retention.md) | Retention, publication, stripping, and source-free guarantees |
| [compatibility-and-migration.md](compatibility-and-migration.md) | Phaldoc/source compatibility and staged migration |

This normative family intentionally does not define Rust interfaces, implementation crate boundaries, compiler query plumbing, or portable wire structs.
