# Telosdoc Native Documentation Unification

**Status:** Proposed implementation contract  
**Baseline:** `main` at `ada585065dbb560620b2b0d75ccdca951203d45a`

This document defines how existing native/Rust documentation converges with Telos source Telosdoc.

The product rule is:

> **Telos source Telosdoc is primary public documentation. Native documentation is fallback or supplementary presentation.**

---

## 1. Current native documentation path

The repository already captures native documentation.

Relevant current surfaces include:

```text
phalcom-native-decl / native declaration pipeline
phalcom-semantic/src/core_surface/presentation.rs
phalcom-semantic/src/editor.rs
```

Current presentation records include fields such as:

```rust
pub documentation: Option<String>
```

and:

```rust
pub struct NativeCallablePresentation {
    pub documentation: Option<&'static str>,
    pub conceptual: Option<&'static str>,
}
```

The native declaration pipeline already captures attached Rust `///` documentation without making it semantic truth.

That behavior should be reused.

---

## 2. Authority precedence

For a Telos semantic owner with both source and native docs:

```text
Telos source Telosdoc
    ↓ if absent
native documentation
    ↓ if absent
legacy compatibility documentation
    ↓
undocumented
```

Do not concatenate source and native documentation automatically.

Source documentation should be allowed to intentionally replace implementation-oriented Rust prose.

---

## 3. Semantic facts stay semantic

Native metadata may carry machine facts such as:

```text
effects
raises
flow
lifecycle
ABI
intrinsic identity
trust
visibility
types
```

These remain semantic/native metadata authority.

Telosdoc/native prose may describe them but must not override them.

For example, native prose saying “pure” does not establish purity if native metadata says otherwise.

---

## 4. Common syntax parser

Where native documentation contains Telosdoc syntax, feed it through the same Telosdoc parser used for Telos source.

Do not maintain:

```text
source directive parser
+
native directive parser
```

as separate grammars.

The parser input should be normalized Markdown/document text, independent of Rust token syntax.

---

## 5. Native origin

Native records should retain provenance:

```rust
DocumentationOrigin::Native
```

or a richer equivalent.

Provenance is useful for:

- diagnostics;
- generated documentation badges;
- debugging precedence;
- migration auditing.

It must not affect canonical owner identity.

---

## 6. Owner mapping

Native docs must map to the same canonical Telos semantic owner used by source Telosdoc.

The native catalog's stable anchor/key may help locate that owner, but the final `DocumentationRecord.owner` is a canonical compiler documentation owner.

Do not create:

```text
NativeDocumentationOwnerId
```

as a parallel user-visible identity system.

---

## 7. Source declaration with native implementation

The live core-surface merge already contains source/native merge cases and currently selects:

```text
source.doc_comment.or_else(native.docs)
```

for some presentations.

Telosdoc should formalize the same direction at the compiler documentation layer:

```text
resolved source DocumentationRecord
    ↓ primary
parsed/resolved native DocumentationRecord
    ↓ fallback
```

The LSP/core-surface renderer should then consume the effective compiler-owned result.

---

## 8. Native-only declarations

If a canonical native declaration has no Telos source declaration but does have a stable Telos semantic owner, native documentation may be the primary documentation record for that owner.

The owner must still be representable in artifact stable identity if documentation is to be portable.

If no stable portable owner exists, do not invent display-name identity.

---

## 9. `conceptual` text

Current native presentation may expose both:

```text
documentation
conceptual
```

Do not silently merge `conceptual` into the canonical Telosdoc body without an explicit rule.

Recommended v1:

- `documentation` participates in Telosdoc fallback;
- `conceptual` remains separate implementation/presentation metadata;
- a later renderer may display it in a distinct section.

This prevents accidental semantic or editorial conflation.

---

## 10. Artifact projection

Effective native fallback documentation may be emitted to `PRESENTATION` if:

- it has a valid package-owned stable owner;
- retention policy includes that owner;
- public/private filtering admits it.

The wire representation should not care whether the source was Telos or Rust.

Provenance may optionally be retained if useful.

---

## 11. Public/private filtering

Native docs must obey the same publication filter as source docs:

```text
artifact ownership
+
export reachability
+
visibility
```

Native implementation details must not leak into public artifacts merely because Rust documentation exists.

---

## 12. Migration from current presentation APIs

Recommended sequence:

1. preserve native documentation capture;
2. parse native docs through the common Telosdoc parser;
3. resolve against canonical Telos owner;
4. publish native-origin `DocumentationRecord`;
5. implement source-over-native precedence in `DocumentationIndex` construction;
6. migrate `NativeCallablePresentation.documentation` consumers;
7. retain native semantic metadata separately.

Do not remove native documentation capture during the migration.

---

## 13. Diagnostics

Native documentation may produce Telosdoc diagnostics.

Because native docs may not have Telos source ranges, diagnostics may use:

```text
native declaration key
Rust source span if available
generated/native provenance
```

The absence of a Telos source range must not prevent validation.

---

## 14. Fast acceptance gates

Required tests:

```text
source docs override native docs
native docs appear when source docs absent
native directives use common parser
native semantic facts are not overridden by prose
native-only stable owner can be documented
public filtering excludes private native docs
artifact round-trip preserves effective native fallback docs
```

Use catalog/unit fixtures rather than running the entire native surface suite.
