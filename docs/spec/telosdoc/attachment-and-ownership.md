# Telosdoc Attachment and Ownership

**Status:** Proposed normative specification

This document defines how Telosdoc blocks attach to Telos entities and how documentation ownership is understood at the language level.

The core rule is:

> **Telosdoc attaches by source structure, but is owned by canonical semantic identity.**

Textual names are never sufficient documentation identity.

---

## 1. Outer documentation

A `///` block is outer documentation.

It attaches to the following documentable declaration when no attachment-breaking boundary intervenes.

Basic example:

```telos
/// An immutable sequence.
class Sequence {
    ...
}
```

The documentation is owned by the canonical declaration represented by `Sequence`, not by the string `"Sequence"`.

---

## 2. Declaration-prefix attachment

Declaration attributes MUST NOT break outer-documentation attachment.

This pattern is valid for an attributed declaration:

```telos
/// Creates an error from a message.
///
/// @param msg Message describing the failure.
init Self(_ msg) {
    ...
}
```

The initializer head is part of the declaration syntax, not an attribute:

```telos
/// Parses a TOML document.
Self.parse(_ input: String) {
    ...
}
```

The conceptual attachment relation is:

```text
/// documentation block
        ↓
zero or more declaration modifiers or attributes
        ↓
documented declaration
```

Documentation is considered to precede the declaration's complete attribute prefix.

A tool MUST NOT treat an attribute as an ordinary-comment boundary.

---

## 3. Attachment-breaking boundaries

A raw blank source line between a documentation block and its declaration breaks attachment.

```telos
/// Detached.

class Example {}
```

An intervening ordinary comment breaks attachment:

```telos
/// Detached.
// implementation note
class Example {}
```

A documentation-empty line does not break attachment:

```telos
/// First paragraph.
///
/// Second paragraph.
class Example {}
```

Other source constructs that form an independent declaration or statement boundary MUST NOT be skipped in order to “find” a later declaration.

A tool MUST NOT search forward arbitrarily for a declaration whose name appears to match the documentation.

---

## 4. Module/package documentation

A `//!` block in the module/package preamble documents the module/package semantic owner.

Example:

```telos
//! Identity types and allocation utilities.
//!
//! This module defines distinct logical identity domains.

from .token import IdentityToken
```

For v1:

- `//!` is a module/package documentation form;
- it MAY appear before imports and ordinary module declarations;
- it MAY appear before module metadata handled by the language;
- a module SHOULD have at most one logical module documentation record;
- arbitrary nested `//!` usage is not a v1 nested-owner mechanism.

Example of unsupported nested use:

```telos
class Matrix {
    //! Not class-inner documentation in Telosdoc v1.
}
```

A conforming tool SHOULD diagnose such use instead of attaching it to `Matrix`.

---

## 5. Canonical owner principle

Every retained Telosdoc document MUST have an owner with a canonical semantic identity suitable for the lifetime of that documentation.

Examples of conceptually documentable owner categories include:

- module;
- declaration;
- callable;
- field;
- variant;
- variant family;
- variant field;
- data component;
- static domain;
- static case;
- associated type;
- type member.

This list describes semantic categories, not a required implementation enum.

A later specification MAY add further categories when Telos has appropriate canonical identity for them.

---

## 6. Forbidden ownership strategies

A conforming implementation MUST NOT use the following as authoritative documentation identity:

```text
"foo"
"Object.foo"
"Sequence#append"
first declaration named "foo"
first member with selector base "append"
debug-formatted compiler identifier
source line number alone
source offset alone
```

Source location is useful for attachment and diagnostics. It is not, by itself, durable semantic ownership.

Documentation for overloaded or side-distinct members MUST preserve the same distinctions required by Telos semantics.

For example, these may denote different owners:

```text
foo
foo()
foo(_)
foo(_,_)

Object#foo(_)
Object::foo(_)
```

Telosdoc MUST NOT collapse them merely because they share a base name.

---

## 7. Unsupported owner categories

A source construct MUST NOT gain durable Telosdoc ownership solely because documentation syntax appears above it.

If a construct lacks a canonical identity suitable for documentation, an implementation SHOULD:

1. reject or diagnose documentation on that construct; or
2. explicitly defer support.

It MUST NOT invent display-name identity.

### 7.1 Top-level bindings/constants

If Telos defines a canonical static-constant or equivalent identity, documentation MAY attach to that identity.

A snapshot-local lexical binding identity is not sufficient for durable artifact documentation.

### 7.2 `impl` blocks

Documentation on members inside an `impl` naturally belongs to the canonical members.

Documentation on the `impl` declaration itself requires an appropriate canonical implementation identity.

Until such ownership is deliberately specified, tools SHOULD reject or defer prose documentation on the `impl` block itself rather than assign it by textual names.

---

## 8. Ownership is independent of presentation origin

The conceptual owner is the same whether documentation later comes from:

- Telos source;
- a compiled artifact;
- native implementation fallback;
- migration compatibility input.

The origin MAY affect precedence, diagnostics, or provenance. It MUST NOT create a second identity system for the documented entity.

---

## 9. Documentation does not create declarations

A Telosdoc block MUST NOT cause an otherwise nonexistent semantic entity to exist.

For example:

```telos
/// Describes `Widget`.
```

does not declare `Widget`.

Likewise:

```telos
/// @param x Description.
```

does not add a parameter named `x`.

Structured directives must resolve against declarations already established by Telos semantics.

See [directives.md](directives.md).

---

## 10. Attachment and semantic authority

Attachment determines **which existing entity receives presentation documentation**.

Attachment MUST NOT:

- alter declaration boundaries;
- alter attribute meaning;
- change visibility;
- change dispatch;
- add contracts;
- change type checking;
- create exports;
- influence overload resolution.

Moving or editing Telosdoc may change presentation ownership or diagnostics. It MUST NOT change semantic truth merely because documentation moved.

---

## 11. Documentation attachment examples

### Class declaration modifier

```telos
/// Token representation with same-module subclasses.
sealed class Token {
    ...
}
```

The documentation belongs to the class declaration.

### Initializer declaration

```telos
/// Creates an instance.
///
/// @param value Initial value.
init Self(_ value) {
    ...
}
```

The documentation belongs to the canonical initializer/callable owner.

### Contract attribute

```telos
/// Returns the item at `index`.
///
/// `index` must be within the valid range.
@requires(index >= 0)
at(_ index) {
    ...
}
```

The prose may explain the precondition.

The executable `@requires` attribute remains the sole semantic authority for the contract.

---

## 12. Duplicate and ambiguous attachment

A declaration SHOULD have at most one directly declared Telosdoc record for a given documentation authority.

If source arrangement would cause multiple independent blocks to claim the same owner, the tool SHOULD report a documentation diagnostic rather than merge them implicitly.

Module/package documentation likewise SHOULD have one logical record.

Implicit concatenation across detached blocks is not permitted.

---

## 13. Refactoring implication

Because documentation ownership is semantic rather than textual, tools SHOULD be able to retain the owner relation across ordinary source movement.

Where semantic links or directives contain authored names, those names MAY become stale and require diagnostics or refactoring updates, but the documentation record itself remains conceptually attached to the canonical owner.

---

## 14. Non-goals

This document does not prescribe:

- source-index data structures;
- parser APIs;
- compiler ID types;
- portable `.telosc` stable reference types;
- LSP query interfaces.

Those are implementation concerns and must realize the ownership rules defined here without weakening them.
