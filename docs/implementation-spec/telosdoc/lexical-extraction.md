# Telosdoc Lexical Extraction

**Status:** Proposed implementation contract

This document defines how `///` and `//!` are observed as compiler-owned lexical trivia without changing executable token semantics.

Normative source syntax is defined in:

```text
docs/specs/telosdoc/language-format.md
```

---

## 1. Required invariant

Telosdoc recognition must use the same lexical rules as the language lexer.

Do not implement documentation extraction with:

```rust
source.lines().filter(|line| line.starts_with("///"))
```

or equivalent ad-hoc rescanning.

Such scanners can diverge from the real lexer around strings, comments, multiline constructs, and future lexical extensions.

---

## 2. Do not add executable documentation tokens

Do not add:

```rust
enum Token {
    ...
    DocComment(...),
}
```

to the ordinary parser token stream.

Reasons:

- documentation remains trivia;
- parser recovery remains unchanged;
- structural hashing remains isolated;
- compiler-minimal modes can avoid allocations;
- executable syntax does not gain presentation state.

---

## 3. Recommended trivia model

Introduce a compiler-owned trivia representation equivalent to:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineCommentKind {
    Ordinary,
    OuterDocumentation,
    InnerDocumentation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommentTrivia {
    pub kind: LineCommentKind,
    pub range: SourceRange,
    pub content_range: SourceRange,
}
```

Exact type location is implementation-defined, but recognition must be shared with `Lexer`.

---

## 4. Recognition

The lexical classifier must distinguish:

```text
///  -> OuterDocumentation
//!  -> InnerDocumentation
//// -> Ordinary
// ! -> Ordinary
//   -> Ordinary
```

It must not classify documentation syntax occurring inside strings or block comments.

Ordinary `/* ... */` comments remain ordinary language trivia.

V1 does not define `/** ... */` Telosdoc.

---

## 5. API shape

Acceptable implementation patterns include:

```rust
pub fn scan_comment_trivia(
    source: &str,
) -> Result<Vec<CommentTrivia>, LexicalError>;
```

or:

```rust
let mut lexer = Lexer::with_comment_capture(source);
let tokens = lexer.by_ref().collect::<Result<Vec<_>, _>>()?;
let comments = lexer.into_comments();
```

The key requirement is shared lexical recognition, not one exact API.

---

## 6. Lazy extraction

Do not permanently store complete comment vectors on every `ParsedModuleUnit` unless profiling later justifies it.

Current raw source retention is enough.

Required behavior:

```text
PresentationLevel::None
    → no Telosdoc trivia extraction

PresentationLevel::Full
    → extract documentation trivia for changed/relevant modules
```

This preserves compiler-minimal cost.

---

## 7. Raw documentation representation

Create a syntax-only normalized block model equivalent to:

```rust
pub enum DocCommentKind {
    Outer,
    Inner,
}

pub struct RawDocLine {
    pub source_range: SourceRange,
    pub content_range: SourceRange,
}

pub struct RawDocBlock {
    pub kind: DocCommentKind,
    pub text: Box<str>,
    pub source_range: SourceRange,
    pub lines: Box<[RawDocLine]>,
}
```

The normalized text must remain mappable back to exact source ranges.

---

## 8. Block formation

Consecutive documentation comment lines of the same documentation kind form one raw block.

Rules:

```text
/// line
/// line
    -> one block

/// line
///
/// line
    -> one block with a blank normalized line

/// line

declaration
    -> detached

/// line
// ordinary
declaration
    -> detached
```

A raw blank source line breaks attachment.

An ordinary comment breaks attachment.

A documentation-empty `///` line does not.

---

## 9. Normalization

Per line:

1. remove exactly `///` or `//!`;
2. remove at most one following ASCII space;
3. preserve all remaining bytes/Unicode text;
4. preserve explicit blank documentation lines;
5. record source mapping.

Example:

```text
///    indented
```

becomes:

```text
   indented
```

Do not reflow prose or normalize punctuation during parsing.

---

## 10. Attachment anchors

Outer documentation attaches above the complete declaration attribute prefix.

Do not infer attachment by scanning arbitrary source gaps.

Use parser/AST declaration and attribute ranges to compute an attachment anchor.

Conceptually:

```rust
fn documentation_anchor(
    declaration_start: usize,
    attribute_ranges: &[SourceRange],
) -> usize {
    attribute_ranges
        .iter()
        .map(|range| range.start)
        .min()
        .unwrap_or(declaration_start)
}
```

The exact implementation must handle all supported declaration categories.

The resulting record is assigned to the canonical semantic identity from the source index, not to the syntax node itself.

---

## 11. Module `//!`

For v1, only a module/package preamble `//!` block is valid.

Extraction may recognize `//!` anywhere lexically, but attachment must diagnose non-preamble/nested uses.

The module owner is the canonical `ModuleId`.

At most one logical module documentation record should be published.

---

## 12. Parser boundary

After `RawDocBlock` formation, pass normalized blocks to the dedicated Telosdoc syntax parser.

The syntax parser should understand:

```text
summary/body structure
Markdown
directives
semantic reference syntax
examples
syntax diagnostics
```

It must not know:

```text
DeclarationId
CallableId
FieldId
ModuleId
Stable*Ref
```

Semantic resolution belongs to `phalcom-semantic`.

---

## 13. Structural hashing invariant

No documentation text, comment trivia, `RawDocBlock`, or parsed Telosdoc tree may participate in:

```text
phalcom-ast/src/structural_hash.rs
semantic executable structural fingerprints
QUERY_IMAGE fingerprints
```

A documentation-only source edit may affect:

```text
source digest
documentation source fingerprint
PRESENTATION digest
artifact content digest
```

but not semantic identity merely because the prose changed.

---

## 14. Required focused tests

Unit tests should prove classification for:

```text
/// doc
//! module doc
//// ordinary
// ! ordinary
"/// not a comment"
/* /// ordinary block comment */
```

Normalization tests should prove:

```text
/// text
///
///    indented
/// ünicode
```

with exact source mapping.

Attachment tests should cover:

```telos
/// docs
@sealed
class C {}
```

and detachment by blank line/ordinary comment.

These tests should be parser/lexer-level and fast.
