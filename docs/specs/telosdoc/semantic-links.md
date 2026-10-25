# Telosdoc Semantic Links

**Status:** Proposed normative specification

Telosdoc semantic links connect documentation prose to canonical Telos declarations and members.

A semantic link is presentation metadata. It does not create or alter executable semantic relationships.

---

## 1. Canonical syntax

Telosdoc semantic links use Markdown-link-like code notation:

```text
[`String`]
[`collections.Vector`]
[`Object#methodFor(_)`]
[`Number::new(_)`]
[`#at(_)`]
[`::new(_)`]
```

The backticked content denotes a Telos semantic reference.

The surrounding documentation renderer MAY display a normal hyperlink, hoverable semantic reference, or equivalent presentation.

---

## 2. Reference forms

### 2.1 Lexical declaration

```text
[`String`]
```

Resolves using the documented owner's semantic context.

### 2.2 Qualified declaration

```text
[`collections.Vector`]
```

Resolves through the ordinary module/package naming model.

### 2.3 Instance-side member

```text
[`Object#methodFor(_)`]
```

`#` denotes the instance/member side defined by Telos member semantics.

### 2.4 Class/static-side member

```text
[`Number::new(_)`]
```

`::` denotes the class/static side defined by Telos member semantics.

### 2.5 Relative instance-side member

```text
[`#at(_)`]
```

Resolves relative to the documented owner's applicable enclosing semantic owner.

### 2.6 Relative class/static-side member

```text
[`::new(_)`]
```

Resolves relative to the applicable enclosing semantic owner.

---

## 3. Canonical semantic resolution

A semantic link MUST resolve using compiler-owned Telos name/member semantics.

Resolution MUST NOT use:

- global first-match name search;
- display-name string equality as final authority;
- base selector name alone;
- debug formatting;
- arbitrary source order.

The resolution process MUST preserve distinctions necessary to identify the exact semantic target.

---

## 4. Resolution context

A relative or lexical semantic link is resolved in the semantic context of the documented owner.

Conceptually:

```text
semantic-link syntax
        ↓
documented owner's lexical/module context
        ↓
ordinary Telos name resolution
        ↓
ordinary member/selector resolution where required
        ↓
one canonical semantic target
```

Telosdoc MUST NOT define a parallel global namespace with different name-resolution behavior.

---

## 5. Member identity

Member links must preserve enough information to distinguish callable identity.

These may be distinct:

```text
foo()
foo(_)
foo(_,_)
foo(_,using)
```

Likewise:

```text
Object#foo(_)
Object::foo(_)
```

must remain distinct when Telos semantics distinguish them.

A link resolver MUST NOT identify a method by base selector name alone.

---

## 6. Ambiguity

If a semantic reference can denote multiple canonical targets and ordinary Telos context does not disambiguate it, the documentation reference is ambiguous.

A conforming tool MUST NOT pick one target arbitrarily.

It SHOULD produce a documentation diagnostic and preserve the authored text.

---

## 7. Unresolved references

If no semantic target exists, the tool SHOULD produce an unresolved-reference documentation diagnostic.

An unresolved Telosdoc reference MUST NOT create a declaration, import, alias, conformance, or dependency edge in executable semantics.

---

## 8. External URLs

Ordinary Markdown URLs are not Telos semantic links.

Example:

```markdown
[CommonMark specification](https://commonmark.org/)
```

A documentation system MAY retain external URLs alongside semantic references.

External URLs do not resolve to Telos semantic identities.

Renderers SHOULD apply appropriate URL-safety policy.

---

## 9. Links inside code are inert

Semantic-link syntax inside inline code or fenced code MUST remain literal documentation text.

Example:

```telos
/// To display the literal syntax, write ``[`String`]``.
```

The inner text is not resolved.

Similarly:

````telos
/// ```text
/// [`String`]
/// ```
````

contains no active semantic link.

---

## 10. Relationship to `@see`

`@see` uses semantic links as structured related-reference content.

Example:

```telos
/// Adds an element.
///
/// @see [`Sequence#append(_)`]
/// @see [`MutableCollection`]
add(_ value) {
    ...
}
```

The semantic-link resolution rules are identical whether the link appears in ordinary prose or a structured directive.

---

## 11. Refactoring expectations

Because semantic links resolve to canonical targets, tooling SHOULD be able to identify them as semantic documentation occurrences.

A future refactoring system MAY:

- update authored link text after rename;
- report a stale link;
- preserve an already-resolved target while prompting source repair.

This capability is not required for initial v1 tooling, but the syntax and ownership model MUST NOT prevent it.

---

## 12. Presentation-only authority

Semantic links MAY affect:

- documentation navigation;
- hover rendering;
- generated documentation hyperlinks;
- artifact presentation closure;
- documentation diagnostics.

They MUST NOT affect:

- executable imports;
- module resolution authority;
- dispatch;
- type checking;
- visibility;
- conformance;
- executable dependency graphs.

If a portable documentation artifact needs to retain a referenced external project's stable identity, that requirement belongs to presentation portability, not executable semantic authority.

---

## 13. Examples

### Declaration reference

```telos
/// Converts this value to [`String`].
to_string() -> String {
    ...
}
```

### Qualified reference

```telos
/// Returns a [`collections.Vector`] containing the elements.
to_vector() {
    ...
}
```

### Instance member

```telos
/// Uses the same ordering semantics as [`Object#compare(_)`].
sort() {
    ...
}
```

### Class/static member

```telos
/// Equivalent to [`Number::new(_)`] for integer input.
from_int(_ value) {
    ...
}
```

### Relative reference

```telos
class Sequence {
    /// See [`#at(_)`] for indexed access.
    first() {
        ...
    }
}
```

---

## 14. Non-goals

This document does not define:

- compiler resolver APIs;
- stable artifact reference structs;
- LSP navigation protocol;
- URL-scheme policy details;
- documentation artifact encoding.

Those implementation details must preserve the semantic-resolution contract above.
