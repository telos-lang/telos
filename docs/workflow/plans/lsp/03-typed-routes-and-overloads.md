# 03 — Typed Routes & Selector Overloads

**Last Updated:** 2026-12-23 (Phase 3 — Implementation-Grade Specification)  
**Priority:** M1 (`SignatureHelp` `LabelOffsets` + Markdown fix) / M2 (full typed-route & overload support)  
**Primary Files:** `telos-lsp/src/signature_help.rs`, `telos-lsp/src/hover.rs`, `telos-lsp/src/backend.rs`, `telos-semantic/src/routes.rs`, `telos-semantic/src/editor.rs`

---

## 1. Compiler Authority Already Available (`telos-semantic/src/routes.rs`)

`SemanticSnapshot.module_routes` already certifies the complete typed-route dispatch model:

- **`DeclaredRouteSet` / `EffectiveRouteSet`:** Every arm for `(RouteDomainId, Selector)` in canonical specificity order, plus `discriminating_slots` and `expected_slots`.
- **`RouteArm`:** Carries `source_callable: CallableId`, `slot_predicates: Arc<[RouteSlotPredicate]>`, parameter types, return type, and specificity order.
- **`apply_route` -> `RouteApplication`:**
  - `RouteApplication::Static { arm }` — compile-time proof selecting one exact arm.
  - `RouteApplication::Residual { candidates, results, dynamic }` — runtime residual dispatch over the surviving candidate arms.
- **`route_entry_signature`:** Union over-approximation of parameter and return types across all arms.
- **Route Diagnostics (`telos-semantic/src/diagnostic.rs`):** `RouteDuplicateArm`, `RouteMalformed`, `RouteIncoherent`, `RouteNonMonotoneResult`, `RouteUntestable`, `RouteNoApplicableArm`, `RouteUncovered`.

---

## 2. New `telos-semantic::editor` Query Contract

Add two thin, read-only projection methods to `EditorQueryFacade` in `telos-semantic/src/editor.rs` (zero duplicate dispatch logic in `telos-lsp`):

```rust
pub enum RouteDispatchView {
    /// Call site proved statically to select arm at `selected_index`.
    Static { selected_index: usize },
    /// Call site narrows to `surviving_indices` at runtime.
    Residual { surviving_indices: Vec<usize>, dynamic: bool },
    /// Viewing a declaration arm (`arm_index`) or unresolved call site.
    DeclarationArm { arm_index: usize },
    /// Multiple sibling selector overloads (different arity/labels, same base name).
    SelectorOverloads,
}

pub struct RouteArmPresentation {
    pub callable: CallableId,
    pub signature_text: String,        // e.g. "handle(_ value: Int) -> String"
    pub predicates: Vec<String>,       // e.g. ["arg 0: Int"]
    pub is_fallback: bool,
    pub deprecated: bool,
}

pub struct RouteHoverView {
    pub domain_name: String,           // Owner class/module name
    pub selector_encoded: String,      // e.g. "handle(_)"
    pub discriminating_slots: Vec<usize>,
    pub dispatch: RouteDispatchView,
    pub arms: Vec<RouteArmPresentation>,
    pub sibling_selectors: Vec<String>, // Other selectors with same base name
}
```

- `editor.route_hover_at(module, offset, target) -> Option<RouteHoverView>`
- `editor.signature_candidates_for_call(module, receiver, base_name, typed_slots, access) -> Vec<SignatureCandidate>` where each `SignatureCandidate` carries `callable: CallableId`, `route_arm_index: Option<(usize, usize)>`, `dispatch_status: Option<RouteDispatchBadge>`, and `match_rank: u8`.

---

## 3. Multi-Signature `SignatureHelp` Specification

### A. Fixing Active-Parameter Highlighting with UTF-16 `LabelOffsets` (`P0-2`)

**Root Bug Today:** `SignatureInformation.label` is `"move(_,to,duration) -> Unit"`, while `ParameterInformation.label` is `ParameterLabel::Simple("to: to: Int")` (not a substring -> VS Code never highlights the active parameter).

**Target Formatting & Offset Algorithm:**
1. Build `label: String` incrementally while tracking `utf16_cursor: u32`:
   - Append `"{base_name}("` (advancing `utf16_cursor += s.encode_utf16().count() as u32`).
   - For each parameter `i`:
     - If `i > 0`, append `", "` and advance `utf16_cursor`.
     - Record `start = utf16_cursor`.
     - Format parameter as `"{external_label_or_underscore} {local_name}: {type_text}"` (or `"{name}: {type_text}"` when external label == local name).
     - Append parameter string, advance `utf16_cursor`, record `end = utf16_cursor`.
     - Push `ParameterInformation { label: ParameterLabel::LabelOffsets([start, end]), documentation: param_doc_markdown }`.
   - Append `") -> {return_type}"`.
2. Example wire payload:
   ```json
   {
     "signatures": [
       {
         "label": "move(_ dx: Int, to target: Point, duration: Float) -> Unit",
         "documentation": {
           "kind": "markdown",
           "value": "**Route arm 1 of 2** *(statically selected)*\n\nMoves the point smoothly.\n\n**Returns:** `Unit`"
         },
         "parameters": [
           { "label": [5, 14], "documentation": { "kind": "markdown", "value": "Horizontal delta." } },
           { "label": [16, 32], "documentation": { "kind": "markdown", "value": "Destination point." } },
           { "label": [34, 49], "documentation": { "kind": "markdown", "value": "Duration in seconds." } }
         ]
       }
     ],
     "activeSignature": 0,
     "activeParameter": 1
   }
   ```
3. All `documentation` fields use `Documentation::MarkupContent(MarkupContent { kind: MarkupKind::Markdown, value })` (`P0-3`).

### B. Multi-Arm & Overload Ordering (`P0-1`)
- Remove `let [callable] = candidates.as_slice() else { return None; };` in `telos-lsp/src/backend.rs`.
- Return **all** candidate signatures in `SignatureHelp.signatures`:
  1. For a typed route with `RouteApplication::Static { arm }`: include all arms in canonical specificity order, set `active_signature = Some(arm_index as u32)`, and badge the active arm `**Route arm K of N** *(statically selected)*`.
  2. For `RouteApplication::Residual { candidates, .. }`: include all arms, set `active_signature` to the first surviving arm in specificity order, and badge surviving arms `*(candidate arm — residual dispatch)*` vs eliminated arms `*(eliminated by current argument types)*`.
  3. For selector overloads (`move(_)`, `move(_, to:)`, `move(_, to:, duration:)`): sort overloads whose selector prefix matches the already-typed positional/labeled arguments first, and set `active_signature = Some(0)`.

### C. Lexer-Aware `call_site_at` & Labeled-Argument Tracking (`P1-2`, `P1-3`)
Replace the raw byte scanner in `telos-lsp/src/signature_help.rs` with a token-aware backward scanner:
1. Lex `text[..offset]` once via `telos_ast::lexer::Lexer` (ignoring trailing lexer error at incomplete EOF).
2. Walk tokens backward maintaining balanced `()`, `[]`, `{}` depth (string literals and comments are single tokens, so `"(a, b: c)"` can never corrupt nesting or comma counts!).
3. When hitting the enclosing unmatched `(`:
   - Scan left of `(` across optional `<...>` generic arguments to identify `callee_name_range`.
   - If preceded by `.`, walk backward across balanced `()`, `[]`, and identifier/`. ` chains to recover the full `receiver_range` — handling `foo().bar(`, `arr[0].bar(`, and `(a + b).bar(`.
4. Parse top-level arguments between `(` and `offset` into `Vec<TypedArgSlot { label: Option<String>, range: SourceRange }>`:
   - If the active (last) slot starts with `Identifier(label)` followed by `Colon`, record `active_label = Some(label)`.
   - Also recognize label punning `_: name` as `active_label = Some(name)`.
5. Per signature, compute `active_parameter`:
   - If `active_label` is `Some(label)` -> find the parameter index whose external label equals `label` (or starts with `label` while mid-typing).
   - Otherwise -> use the positional index among unlabeled parameters.
6. Update `signature_help_provider` triggers to `trigger_characters: ["(", ",", ":"]`, `retrigger_characters: [",", ":", " "]`, and add a 150 ms bounded `wait_for_exact_source` with prior-snapshot receiver fallback.

---

## 4. Hover Layout for Typed Routes & Selector Overloads

### A. Hover on a Typed-Route Call Site (`router.handle(x)`)
```markdown
```telos
handle(_ value: Int) -> String
```
*Route arm 1 of 3 on `Router` — statically selected (`arg 0: Int`)*

Handles integer payloads.

---
**Typed Route Arms** *(canonical specificity order)*
1. **`handle(_ value: Int) -> String`** *(selected)*
2. `handle(_ value: Float) -> String`
3. `handle(_ value: Any) -> String` *(fallback)*

*Also overloaded as:* `handle(_, format:)`
```

- When dispatch is **residual** (`x: Int | Float`):
  - Header shows the route entry / residual signature: `handle(_ value: Int | Float) -> String`.
  - Subtitle shows `*Residual dispatch on Router — 2 of 3 candidate arms*`.
  - Arms 1 and 2 are marked `*(candidate)*`; arm 3 is unbolded.

### B. Hover on a Declaration Arm (`handle(_ value: Int) -> String`)
- Shows the arm's own fenced signature + TelosDoc, followed by `*Arm 1 of 3 in typed route Router::handle(_)*` and the specificity-ordered arm list so authors immediately see dispatch precedence while editing.

---

## 5. Route-Aware Navigation & Optional Inlay Hint

- **Go-to-Definition on a Call Site:**
  - `RouteApplication::Static { arm }` -> single `Location` pointing to `arm.source_callable`.
  - `RouteApplication::Residual { candidates, .. }` -> `GotoDefinitionResponse::Array(locations)` for all surviving candidate arms in canonical specificity order (opens VS Code Peek Definition).
- **Opt-in Route Inlay Hint (`telos.inlayHints.routeArm`, default `false`):**
  - When enabled, renders a compact hint after overloaded/route call sites: `/* arm #1 */` or `/* 2/3 arms */`.

---

## 6. Verification & E2E Test Matrix (`telos-lsp/tests/`)

| Test Case | Scenario | Expected Assertion |
|---|---|---|
| `signature_help_label_offsets_utf16` | Call with ASCII + emoji/multibyte in preceding param/type | `LabelOffsets([start, end])` slices exact parameter substring in UTF-16 |
| `signature_help_markdown_docs` | Documented callable with `@param` and `@returns` | `Documentation::MarkupContent` (`Markdown`), zero raw `**` in plain string |
| `signature_help_selector_overloads` | `move(_)`, `move(_, to:)`, `move(_, to:, duration:)` | Returns all 3 signatures; typing `move(1, to: |)` selects overload with `to:` and highlights `to:` param |
| `signature_help_typed_route_static_and_residual` | Multi-arm typed route called with `Int` vs `Int \| Float` | Static call sets `activeSignature` to `Int` arm; residual call lists surviving arms |
| `signature_help_chained_and_string_call_sites` | `foo().bar("a, b: c", |)`, `arr[0].baz(|)`, `(a + b).qux(|)` | Recovers receiver and exact `activeParameter` without being fooled by `,` or `:` inside strings |
| `hover_typed_route_call_and_declaration` | Hover on static call, residual call, and declaration arm | Shows fenced signature, arm index/count, static vs residual status, and specificity-ordered arm list |
| `goto_definition_typed_route_static_vs_residual` | Go-to-Def on static vs residual route call | Static returns 1 location; residual returns all surviving arm locations in specificity order |
