# Telosdoc LSP Integration

**Status:** Proposed implementation contract  
**Baseline:** `main` at `ada585065dbb560620b2b0d75ccdca951203d45a`

This document defines the LSP migration from raw-source Phaldoc harvesting to compiler-owned Telosdoc documentation.

The final authority rule is:

> **The LSP consumes compiler-owned documentation. It does not reconstruct documentation authority from raw source.**

---

## 1. Current authority to retire

Current files:

```text
phalcom-lsp/src/hover.rs
phalcom-lsp/src/backend.rs
```

The live tree currently contains:

```rust
pub struct PhaldocDoc {
    pub summary: String,
    pub tags: Vec<(String, String)>,
}
```

and raw-source harvesting helpers:

```rust
harvest_doc_for_declaration(...)
harvest_pinned_doc_for_member(...)
harvest_doc_for_selector(...)
```

`backend.rs` invokes these helpers against source snapshots.

This architecture must be retired as Telosdoc becomes compiler-owned.

---

## 2. Why the current model is insufficient

The raw-source LSP model has four structural problems:

1. it duplicates documentation parsing outside the compiler;
2. it uses source adjacency/selectors as a second owner-resolution mechanism;
3. it cannot naturally serve source-free dependency artifacts;
4. it creates drift between LSP behavior and artifact/documentation tooling.

The target model removes all four.

---

## 3. Target query path

Hover and related features should use:

```text
cursor/source occurrence
    ↓
EditorSemanticQuery
    ↓
canonical semantic target
    ↓
DocumentationOwnerId
    ↓
SemanticSnapshot::documentation
    ↓
DocumentationRecord
    ↓
protocol rendering
```

No raw-source doc scan occurs after the canonical target is known.

---

## 4. Editor facade

Extend the compiler-owned editor facade in:

```text
phalcom-semantic/src/editor.rs
```

with protocol-neutral documentation access.

Conceptually:

```rust
impl<'a> EditorSemanticQuery<'a> {
    pub fn documentation(
        &self,
        owner: &DocumentationOwnerId,
    ) -> DocumentationAvailabilityView<'a>;

    pub fn callable_documentation(
        &self,
        callable: &CallableId,
    ) -> DocumentationAvailabilityView<'a>;

    pub fn field_documentation(
        &self,
        field: &FieldId,
    ) -> DocumentationAvailabilityView<'a>;
}
```

Exact methods may differ.

The facade must not expose artifact DTOs or native catalogs directly.

---

## 5. Hover

Hover composition becomes:

```text
semantic signature/type facts
+
DocumentationRecord
+
native/legacy provenance only where relevant
+
optional advisory facts
    ↓
Markdown renderer
```

The renderer may combine presentation channels, but semantic facts remain sourced from compiler semantic products.

The documentation body must come from `DocumentationIndex`.

---

## 6. Signature help

Signature help should consume:

```text
CallableSignature
+
DocumentationRecord parameter entries
+
DocumentationRecord returns text
```

`@param` resolution has already mapped authored names to canonical parameter identity.

The LSP must not re-match parameter docs by string name.

Recommended behavior:

- show parameter documentation for the active parameter;
- show callable summary;
- optionally show returns documentation;
- retain semantic types from the signature.

---

## 7. Completion

Completion should generally use:

```text
semantic completion candidate
+
documentation summary
```

Avoid materializing/rendering the complete body for every completion item unless the client explicitly resolves the item later.

This prevents large documentation bodies from inflating completion latency.

A lazy `completionItem/resolve` path is preferred where supported.

---

## 8. Go-to-definition and semantic links

Telosdoc semantic links already resolve to canonical semantic targets.

LSP navigation may reuse those targets when rendering documentation links.

Do not re-resolve link display text in the LSP.

A renderer may encode a client-specific command/URI only after the compiler has supplied the canonical target.

---

## 9. Rename/reference future integration

The initial v1 requirement is read-only documentation consumption.

A later rename implementation may use resolved semantic documentation references as semantic occurrences.

The architecture must preserve:

```text
reference target identity
+
authored source range
```

when source-origin documentation is available.

Do not delay core Telosdoc on documentation-aware rename.

---

## 10. Source-free imported documentation

Hard requirement:

```text
dependency source unavailable
+
dependency artifact PRESENTATION retained
+
LSP workspace uses artifact dependency
```

must still permit:

```text
hover dependency declaration
→ summary/body available
```

The LSP must not:

- request dependency source merely for documentation;
- scrape package caches;
- reconstruct docs from display names.

---

## 11. Documentation availability

The protocol adapter should distinguish internally:

```text
Available
Undocumented
Stripped
Inaccessible
```

Possible presentation policy:

| State | Hover behavior |
|---|---|
| `Available` | render documentation |
| `Undocumented` | render semantic signature only |
| `Stripped` | signature only; optionally expose “documentation stripped” in tooling diagnostics |
| `Inaccessible` | signature only; avoid claiming undocumented |

Do not expose these exact strings unless UX requires them.

---

## 12. Native presentation migration

Current `EditorSemanticQuery` already exposes:

```rust
NativeCallablePresentation {
    documentation: Option<&'static str>,
    conceptual: Option<&'static str>,
}
```

This is a useful migration seam but not the final public documentation authority.

After Telosdoc unification:

- effective source/native docs should be available through the documentation facade;
- native-specific semantic facts may remain separate;
- protocol adapters should not decide source-vs-native documentation precedence.

---

## 13. Keyword help

Syntax-level keyword help is not Telosdoc declaration documentation.

Current `hover.rs` keyword handling may remain separate.

The migration target is specifically declaration/member/module documentation authority.

Do not force language-keyword help into `DocumentationIndex` unless a later design intentionally models language-reference documentation.

---

## 14. Removal sequence

Recommended cutover:

1. add compiler-owned `DocumentationIndex`;
2. add `EditorSemanticQuery` documentation access;
3. move hover to compiler-owned docs;
4. move signature help parameter docs;
5. move completion summaries;
6. add source-free artifact LSP proof;
7. delete or quarantine:
   - `PhaldocDoc`;
   - `parse_doc_block`;
   - `parse_tags`;
   - `harvest_doc_for_declaration`;
   - `harvest_pinned_doc_for_member`;
   - `harvest_doc_for_selector`;
8. remove backend raw-source documentation fallback.

Do not delete compatibility parsing before the compiler path can represent required existing syntax.

---

## 15. Forbidden fallback

After cutover, this is prohibited:

```text
compiler DocumentationIndex has no record
    ↓
LSP rescans source and invents one
```

Absence must remain absence according to the compiler-owned product.

Otherwise the LSP would retain a second documentation authority.

---

## 16. Fast acceptance gates

Required LSP-focused tests:

```text
hover uses DocumentationIndex
attribute-separated docs appear in hover
@param appears in signature help
completion uses summary
source-free dependency hover works
missing PRESENTATION does not crash hover
raw-source harvest fallback is not called
overloaded members receive distinct docs
instance/class-side docs remain distinct
```

Use small semantic snapshots and LSP request fixtures.

Avoid launching full workspace builds for normal gates.
