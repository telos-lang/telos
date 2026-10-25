# Telosdoc Language Format

**Status:** Proposed normative specification

This document defines the source-level Telosdoc format: markers, block formation, normalization, Markdown content, summaries, directive boundaries, and fence-aware parsing.

Ownership and attachment are specified in [attachment-and-ownership.md](attachment-and-ownership.md).

---

## 1. Documentation markers

Telosdoc v1 recognizes exactly these documentation line-comment prefixes:

```telos
/// Outer documentation.
//! Module/package documentation.
```

The lexical distinction is exact.

```text
///   Telosdoc outer documentation
//!   Telosdoc module/package documentation
////  ordinary line comment
// !  ordinary line comment
//    ordinary line comment
```

A conforming implementation MUST NOT interpret `////` as `///` documentation followed by a literal slash.

A conforming implementation MUST NOT interpret `// !` as `//!`.

---

## 2. No Telosdoc block comments in v1

Telosdoc v1 does not define:

```text
/** ... */
```

or any other block-documentation form.

This rule is independent of whether the Telos language supports ordinary `/* ... */` comments.

The reason for the restriction is format stability:

- one canonical authoring notation;
- deterministic attachment;
- simpler source mapping;
- predictable editor formatting;
- no second documentation-specific block grammar.

A future specification MAY add a block form, but v1 tools MUST NOT infer one.

---

## 3. Documentation blocks

Consecutive documentation-comment lines of the same documentation kind form one documentation block.

Example:

```telos
/// Searches for the first matching element.
///
/// Evaluation proceeds from left to right.
find(_ predicate) {
    ...
}
```

The three `///` lines form one outer Telosdoc block.

A documentation-empty line:

```telos
///
```

is part of the block and contributes a Markdown blank line.

A raw blank source line terminates a block's ability to attach to a following declaration:

```telos
/// Detached documentation.

class Example {}
```

The block is detached.

An intervening ordinary comment also terminates attachment:

```telos
/// Detached documentation.
// implementation note
class Example {}
```

A tool SHOULD diagnose such detached documentation rather than silently attaching it across the boundary.

---

## 4. Marker normalization

For each Telosdoc line, normalization MUST proceed as follows:

1. remove exactly the documentation marker (`///` or `//!`);
2. remove at most one conventional ASCII space immediately following the marker;
3. preserve all remaining characters exactly, including indentation and Unicode;
4. preserve explicit documentation-empty lines;
5. preserve authored punctuation and code verbatim;
6. retain enough source correspondence for precise diagnostics.

Example:

```telos
/// Returns the element.
///
///     Preserved indentation.
/// ünicode remains unchanged.
```

Normalizes to:

```markdown
Returns the element.

    Preserved indentation.
ünicode remains unchanged.
```

The source line:

```text
///    indented
```

normalizes to:

```text
   indented
```

because the marker and one conventional ASCII space are removed.

Implementations MUST NOT normalize prose punctuation, rewrite Unicode, reflow paragraphs, or canonicalize authored code during parsing.

Formatting tools MAY perform separate, explicit formatting operations.

---

## 5. Markdown dialect

Telosdoc prose uses:

```text
CommonMark
+ fenced code blocks
+ pipe tables
+ semantic Telos links
+ Telosdoc directives
```

The language specification does not mandate a particular Markdown implementation library.

### 5.1 Raw HTML

Raw HTML MUST NOT be interpreted as active HTML merely because it appears in Telosdoc.

A renderer targeting HTML MUST escape or otherwise render raw HTML inert unless a later specification explicitly defines a trusted extension.

### 5.2 Ordinary Markdown

Authors MAY use ordinary Markdown constructs including:

- paragraphs;
- emphasis;
- strong emphasis;
- lists;
- headings;
- block quotes;
- inline code;
- fenced code blocks;
- tables where supported by the Telosdoc dialect.

Structured Telosdoc directives are not ordinary Markdown paragraphs; they are defined in [directives.md](directives.md).

---

## 6. Summary

The first prose paragraph of a Telosdoc document is its summary.

Example:

```telos
/// Searches for the first matching element.
///
/// Evaluation proceeds from left to right.
///
/// ## Complexity
///
/// O(n).
find(_ predicate) {
    ...
}
```

Conceptually yields:

```text
summary:
    Searches for the first matching element.

body:
    Evaluation proceeds from left to right.

    ## Complexity

    O(n).
```

A summary MUST come from prose, not from a dedicated `@summary` directive.

Telosdoc v1 does not define `@summary`.

A renderer SHOULD generate declaration/module titles from semantic information rather than requiring authors to start with headings repeating the owner name.

For module documentation, this form is preferred:

```telos
//! Collection types and algorithms.
//!
//! This module provides common collection abstractions.
```

rather than:

```telos
//! # Collections
```

when the heading would merely repeat the module name.

A documentation-checking tool MAY diagnose a document with no initial prose summary.

---

## 7. Directives and prose boundaries

A Telosdoc directive is recognized only where structural parsing permits a directive.

The parser MUST be fence-aware.

This is documentation text, not a directive:

````telos
/// Demonstrates directive syntax.
///
/// ```text
/// @param value This is example text.
/// ```
example() {}
````

Likewise, semantic-link syntax inside inline code MUST remain inert:

```telos
/// The literal text ``[`String`]`` is shown here as code.
```

A conforming parser MUST NOT implement directive recognition as a context-free regular expression over every line beginning with `@`.

At minimum the parser must distinguish:

```text
ordinary prose
fenced code
headings
directives
paragraph boundaries
```

---

## 8. Headings and sections

Telosdoc does not define special section directives such as:

```text
@example
@note
@warning
@summary
```

Authors SHOULD use Markdown headings for prose sections:

```telos
/// Removes an element.
///
/// ## Complexity
///
/// O(1) amortized.
///
/// ## Safety
///
/// The collection remains valid after removal.
```

Machine-semantic concepts MUST remain owned by their corresponding Telos language facilities rather than duplicated as documentation directives.

---

## 9. Module/package documentation source form

`//!` is reserved in v1 for module/package documentation.

Example:

```telos
//! Horn clauses and inference rules.
//!
//! This module provides the rule representation used by Telogue.

from .clause import Clause
```

Arbitrary nested `//!` documentation inside a class, trait, method body, or unrelated scope is not a v1 feature.

Such use SHOULD produce a documentation diagnostic rather than being silently reinterpreted as nested-owner documentation.

Attachment is defined precisely in [attachment-and-ownership.md](attachment-and-ownership.md).

---

## 10. Unicode and line endings

Telosdoc content is Unicode text and MUST preserve authored Unicode code points.

Implementations MAY normalize platform line-ending representation as part of ordinary source-text handling, but Telosdoc normalization itself MUST NOT apply Unicode normalization or character replacement.

Source maps and diagnostics SHOULD report locations according to the compiler's ordinary source-location conventions.

---

## 11. Error recovery

Malformed documentation SHOULD NOT prevent the surrounding Telos source from being parsed or semantically analyzed merely because the documentation is invalid.

Documentation tooling MAY report errors for:

- malformed directives;
- malformed semantic links;
- unclosed documentation code fences;
- invalid example modes;
- detached blocks;
- missing summaries.

The surrounding program's semantic validity remains governed by Telos, not by Telosdoc.

---

## 12. Canonical examples

### Minimal declaration

```telos
/// Returns the number of elements.
size -> Int
```

### Multi-paragraph declaration

```telos
/// Returns the first matching element.
///
/// Search proceeds from left to right.
///
/// ## Complexity
///
/// O(n).
find(_ predicate) {
    ...
}
```

### Module documentation

```telos
//! Result types and transformation utilities.
//!
//! This module defines success/error composition.

data Result<T, E> {
    ...
}
```

### Detachment

```telos
/// This block does not document `Example`.

class Example {}
```

### Ordinary comment boundary

```telos
/// This block is detached.
// rationale for the implementation
class Example {}
```

---

## 13. Non-goals

This document does not define:

- canonical semantic identity;
- declaration lookup algorithms;
- artifact encoding;
- LSP behavior;
- runtime reflection;
- executable doctest behavior.

Those concerns must preserve this source-level contract.
