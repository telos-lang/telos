# 04 — Hover Popovers, TelosDoc Rendering & Code Actions

**Last Updated:** 2026-12-23 (Phase 3 — Implementation-Grade Specification)  
**Priority:** M1 (TelosDoc `body_markdown` fix) / M3 (fenced signatures, full target coverage, clickable links, `codeAction`)  
**Primary Files:** `telos-lsp/src/hover.rs`, `telos-lsp/src/backend.rs`, `telos-lsp/src/diagnostics.rs`, `telos-semantic/src/documentation.rs`, `telos-semantic/src/diagnostic_presentation.rs`

---

## 1. Shared Fenced Signature Formatter (`telos-lsp/src/hover.rs`)

Introduce a single canonical signature formatter shared by `hover`, `completionItem/resolve`, and `signature_help` so every IDE surface renders Telos declarations identically inside ```` ```telos ```` blocks (syntax-highlighted by VS Code using `tools/telos-vscode/syntaxes/telos.tmLanguage.json`):

| Target | Fenced ```` ```telos ```` Signature Format |
|---|---|
| **Class / Data / Trait / TypeData** | `// module: app.geometry\nsealed base class Point<+T> : Comparable, Equatable` |
| **Type Alias / Intrinsic** | `// module: universe.string\nintrinsic class String : Comparable` / `type UserId = Int` |
| **Method / Function** | `// Point (app.geometry)\nmove<T>(_ dx: T, to target: Point<T>) -> Unit where T: Numeric` |
| **Getter / Setter** | `// String (universe.string)\nisEmpty -> Bool` / `value=(_ next: Int) -> Unit` |
| **Initializer / Class-Side** | `init Self(_ x: Int, _ y: Int) -> Self` / `Self.parse(_ text: String) -> Option<Int>` |
| **Field (`FieldId`)** | `// Point (private)\nmut _x: Int` (includes formal type from `field_presentation`!) |
| **Data Component** | `// data Person\nname: String` (shows formal type, mutability, parent `data`) |
| **Variant (`VariantId`)** | `// data Option<T>\nOption::Some(_ value: T) -> Option<T>` (shows payload types) |
| **Local / Parameter** | `let items: List<String>` / `let mut count: Int` / `param target: Point` |

### Hard Presentation Invariants
- Follow `telos-lsp/src/presentation.rs`: **never** emit epistemic decoration (`≈`, `Confidence:`, `"Observed type"`) on ordinary type labels.
- Run `hover::keyword_at_offset` **after** `compiler.occurrence_at(module, offset)` returns `None` (fixes `P2-1` where contextual words like `match`, `on`, `catch`, `ensure`, `via`, `mut`, `any` can shadow member/field hovers).
- Render deprecation banners at the very top of the hover (`> **Deprecated:** ...`) for declarations, callables, variants, and fields.

---

## 2. Complete TelosDoc Markdown Pipeline (`render_doc_record`)

Audit of `telos-semantic/src/documentation.rs` vs `telos-lsp/src/hover.rs::render_doc_record` confirmed that `DocumentationRecord` already stores `summary`, `body_markdown`, `directives`, `examples`, and resolved `references`, while `hover.rs` currently drops `body_markdown` (`P0-4`) and renders references as dead backticks (`P1-6`).

### Canonical Section Order in `render_doc_record(doc, resolver)`
1. **Deprecation Banner** (if `@deprecated` directive or deprecation table entry exists).
2. **Summary** (`doc.summary`, trimmed).
3. **Body Markdown** (`doc.body_markdown`, trimmed — **currently omitted; P0-4 fix**).
4. **Type Parameters** (`@typeparam T ...` grouped under `**Type Parameters**`).
5. **Parameters** (`@param name ...` grouped under `**Parameters**`).
6. **Returns** (`@returns ...` rendered as `**Returns:** ...`).
7. **Raises** (`@raises ErrType ...` with clickable link to `ErrType` when resolved).
8. **Contracts** (seam for `@requires`, `@ensures`, `@invariant` directives/attributes when present).
9. **Examples** (`doc.examples` wrapped in ```` ```telos\n...\n``` ```` fenced code blocks).
10. **See Also** (`@see Target` rendered as clickable Markdown links).

### Clickable Cross-Reference Resolution (`doc.references`)
For every resolved `SemanticTargetId` in `doc.references` (and `@see` / `@raises` targets):
1. Resolve target's primary definition via `SnapshotLocationMapper` to `Location { uri, range }`.
2. Format as `[DisplayName]({uri}#L{line},{col})` where `line = range.start.line + 1`, `col = range.start.character + 1` (works for both `file:///...` and `telos://universe/...` in VS Code!).
3. If unresolved, fall back cleanly to inline code `` `RawText` `` (never emit broken links or empty `()`).

### TelosDoc Diagnostics Surfacing (`P1-7`)
- In `combined_diagnostics_for` (`telos-lsp/src/backend.rs`), merge `compiler_snapshot.documentation.diagnostics_for(module)` (or equivalent module-scoped doc diagnostics) into the published LSP `Diagnostic` list with:
  - `source: Some("telosdoc".to_string())`
  - `severity: Some(DiagnosticSeverity::WARNING)` (or `HINT` for style/missing-doc advisories)
  - `code: Some(NumberOrString::String(code))`

---

## 3. `textDocument/codeAction` Specification

`telos-semantic/src/diagnostic_presentation.rs` already produces `PresentedDiagnostic` with:
- `fixes: Vec<DiagnosticFix>` where `DiagnosticFix { message: String, replacement: Option<(SourceRange, String)> }`
- `guidance: Vec<DiagnosticGuidance>` (`ChangeAnnotation { range, ty }`, `SupplyAssignableValue { expected }`, `UseCallableShape { callable }`, `EstablishTypeEvidence`, `ResolveGenericParameter`)

### A. Server Capability Advertisement
```rust
code_action_provider: Some(CodeActionProviderCapability::Options(CodeActionOptions {
    code_action_kinds: Some(vec![
        CodeActionKind::QUICKFIX,
        CodeActionKind::REFACTOR,
        CodeActionKind::SOURCE_ORGANIZE_IMPORTS,
    ]),
    resolve_provider: Some(false),
    ..CodeActionOptions::default()
}))
```

### B. Phase 1 — Direct Compiler Quick Fixes (M3)
In `Backend::code_action(&self, params: CodeActionParams)`:
1. Pin `RequestContext` and verify `SourceMatch::Exact`.
2. Filter `compiler.diagnostics.get(module)` to diagnostics whose `primary_range` intersects `params.range`.
3. For each matching `SemanticDiagnostic`:
   - Convert every `fix` in `diagnostic.fixes` where `let Some((range, new_text)) = &fix.replacement` into a `CodeAction`:
     - `title`: `fix.message.clone()`
     - `kind`: `Some(CodeActionKind::QUICKFIX)`
     - `is_preferred`: `Some(diagnostic.fixes.len() == 1)`
     - `diagnostics`: `Some(vec![matching_lsp_diagnostic])`
     - `edit`: `Some(WorkspaceEdit { changes: Some(HashMap::from([(uri.clone(), vec![TextEdit { range: line_index.range(range.start..range.end), new_text: new_text.clone() }])])), .. })`
   - For `DiagnosticGuidance::ChangeAnnotation { range, ty }`: synthesize a `CodeAction` (`title: format!("Change type annotation to `{presented}`")`, `kind: QUICKFIX`) replacing `range` with `TypePresenter::new(&compiler.store).present_type(*ty)`.

### C. Phase 2 — High-Value Compiler-Backed Assists (M4)
| Assist | Trigger Condition | `CodeActionKind` | Edit Produced |
|---|---|---|---|
| **Add explicit type annotation** | Cursor on unannotated `let x = expr` with formal `TypeKnowledge::Known` | `REFACTOR` | Inserts `: <Type>` after binding identifier |
| **Fill missing `match` arms** | Diagnostic `DiagnosticCode::MatchNonExhaustive` overlaps range | `QUICKFIX` (`is_preferred: true`) | Inserts missing `Variant(...) => todo()` arms before closing `}` |
| **Auto-import unresolved symbol** | Diagnostic `NameUnresolved` or `AnnotationUnresolved` with unique exported match in workspace/Universe | `QUICKFIX` | Inserts `from <mod> import <Symbol>` in the import header |
| **Implement missing trait requirements** | Diagnostic `ImplConformanceIncomplete` overlaps `impl` header/body | `QUICKFIX` | Inserts missing method/getter stubs with full signatures before `}` |

---

## 4. Verification & E2E Test Matrix (`telos-lsp/tests/`)

| Test Case | Scenario | Expected Assertion |
|---|---|---|
| `hover_renders_telosdoc_body_markdown_and_examples` | `/// Summary\n///\n/// Detailed body.\n/// @param x Value\n/// @returns Doubled\n/// @example\n/// f(2)` | Hover contains ```` ```telos ```` signature, `Summary`, `Detailed body.`, `**Parameters**`, `**Returns:**`, and fenced example |
| `hover_clickable_see_and_raises_links` | `@see OtherClass` and `@raises AppError` | Rendered as `[OtherClass](file:///...#L...)` and `[AppError](...)` |
| `hover_field_data_component_and_variant_types` | Hover on `_count`, `person.name`, `Option::Some` | All three display formal types, parent owner, and attached TelosDoc |
| `hover_declaration_generics_and_conformances` | `sealed base class Box<+T> : Comparable` | Fenced signature includes `sealed base`, `<+T>`, and `: Comparable` |
| `hover_contextual_keyword_does_not_shadow_member` | `obj.match` or field named `on` | Resolves semantic occurrence hover, not keyword blurb |
| `code_action_surfaces_compiler_diagnostic_fixes` | Diagnostic with `DiagnosticFix::replacement` or `ChangeAnnotation` guidance | `textDocument/codeAction` returns `QUICKFIX` `CodeAction` with exact `WorkspaceEdit` |
| `telosdoc_diagnostics_published` | Unknown `@param typo` in `///` doc | Published with `source: "telosdoc"` and `WARNING` severity |
