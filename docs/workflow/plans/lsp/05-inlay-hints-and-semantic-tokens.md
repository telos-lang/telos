# 05 — Inlay Hints & Semantic Tokens

**Priority:** M1 (`P0-6`, `P0-7`, `P1-10`) / M5 (clickable parts, AST suppression, real token deltas, range tokens & modifiers)  
**Primary Files:** `telos-lsp/src/inlay_hints.rs`, `telos-lsp/src/semantic_tokens.rs`, `telos-lsp/src/backend.rs`, `telos-lsp/src/documents.rs`, `telos-semantic/src/editor.rs`

---

## 1. Flicker-Free Inlay Hints (`P0-6`)

### 1.1 Root Cause of Current Flicker
In `telos-lsp/src/inlay_hints.rs`, `inlay_hints` returns `Vec::new()` whenever `request.source_match != SourceMatch::Exact`. Every single keystroke produces a 5-step visual blink:
1. `textDocument/didChange` advances `DocumentStore` ahead of the published `SemanticSnapshot` (`SourceMatch::Stale`).
2. VS Code immediately requests `textDocument/inlayHint` for the visible viewport.
3. `telos-lsp` returns `[]` — **all type hints disappear for 15–150 ms**, shifting every line horizontally.
4. The analyzer worker publishes the updated snapshot and sends `workspace/inlayHint/refresh`.
5. VS Code re-requests `textDocument/inlayHint` — **all hints pop back in**.

### 1.2 Concrete Edit-Delta Remapping Algorithm
Maintain a lightweight per-open-document `CachedHintState` in `Backend` (or `DocumentStore`):
```rust
struct CachedHintState {
    snapshot_generation: u64,
    snapshot_revision: SourceRevision,
    /// Hints computed on the last Exact snapshot, stored with UTF-8 byte offsets.
    hints: Vec<AnchoredInlayHint>,
    /// Cumulative byte edits applied since `snapshot_revision`.
    pending_deltas: Vec<ByteEditDelta>,
}

struct ByteEditDelta {
    old_start: usize,
    old_end: usize,
    new_len: usize,
}
```
When `textDocument/inlayHint` arrives:
1. **`SourceMatch::Exact`:** Compute fresh hints from `compiler.editor().type_hints(...)`, store them in `CachedHintState` with `pending_deltas.clear()`, and return them.
2. **`SourceMatch::Stale` (with cached hints from a prior `Exact` snapshot):**
   - For each cached hint at byte offset `pos`, fold `pos` through `pending_deltas` in chronological order:
     - If `pos < delta.old_start`: unchanged (`pos`).
     - If `delta.old_start <= pos <= delta.old_end` (or `pos` is on the same line as an edit that touched the binding's initializer): **drop this hint** (never display a misaligned or stale type on the actively edited binding).
     - If `pos > delta.old_end`: shift by `pos = pos - (delta.old_end - delta.old_start) + delta.new_len`.
   - Convert surviving byte offsets through the *current* `request.document.line_index` and filter to the requested LSP `Range`.
   - **Result:** Zero blank frames on unchanged lines; actively edited bindings clear cleanly until the fresh snapshot arrives.
3. **`SourceMatch::Missing` (cold open, no prior snapshot):** Return `[]` until the first snapshot publishes and triggers `workspace/inlayHint/refresh`.

### 1.3 Fingerprint-Gated `workspace/inlayHint/refresh`
- Compare a compact hash of the open document's rendered hints (or `SourceIndexFingerprints.presentation`) before sending `workspace/inlayHint/refresh`.
- Skip `workspace/inlayHint/refresh` when a background edit (e.g., comment edit or unrelated module) did not alter any open document's hints.

---

## 2. Richer, Clickable Inlay Hints (LSP 3.17)

### 2.1 Clickable `InlayHintLabelPart`
Upgrade `InlayHint.label` from flat `InlayHintLabel::String(": List<Point>")` to `InlayHintLabel::LabelParts(Vec<InlayHintLabelPart>)`:
- Walk the `TypeId` structure (`TypePresenter` / structured type tokens) to emit:
  - Punctuation/connectors (`": "`, `"<"`, `", "`, `">"`, `" | "`, `" -> "`) as plain `InlayHintLabelPart { value, location: None, tooltip: None, command: None }`.
  - Each nominal type (`List`, `Point`, `Result`, `Bool`) with `location: Some(declaration_location)` via `SnapshotLocationMapper`, enabling `Cmd+Click` directly on any inferred type hint to jump to its definition (`file://...` or `telos://universe/...`).
- **Lazy Tooltips via `inlayHint/resolve`:**
  - Advertise `InlayHintServerCapabilities::Options(InlayHintOptions { resolve_provider: Some(true), .. })`.
  - Keep `textDocument/inlayHint` fast by populating `data` with lightweight `(module_id, target_id)` keys and rendering full TelosDoc hover tooltips only when the user hovers a hint (`inlayHint/resolve`).

### 2.2 Config Default Alignment & Refresh (`P1-10`)
1. **Default Mismatch Fix:** Align `ServerConfig::default().inlay_hints.suppress_obvious` (`false` in `telos-lsp/src/backend.rs`) with `tools/telos-vscode/package.json` (`true`). Standardize on **`true`** by default.
2. **Configuration Refresh Fix:** In `Backend::did_change_configuration`, when `inlay_hints` settings change, immediately call `self.client.inlay_hint_refresh().await` (matching `semantic_tokens_refresh`), so toggling `telos.inlayHints.*` in VS Code Settings takes effect immediately without requiring a buffer edit.

### 2.3 AST-Backed Obvious-Initializer Suppression (`P2-3`)
Replace the naive byte-slice `obvious_initializer_text` heuristic in `telos-lsp/src/inlay_hints.rs` (which only inspects leading `"`, `'`, digit/`-`, `true`/`false`) with AST-backed detection on the binding's initializer `Expr`:
- **Suppress when:**
  - Literal expressions matching their default type (`Expr::Int`, `Expr::Float`, `Expr::String`, `Expr::Char`, `Expr::Boolean`).
  - Direct nominal constructor / `data` factory call whose head declaration matches the inferred type (`let p = Point(1, 2)`, `let xs = List<String>()`, `let r = Result::Ok(x)` when type is not widened).
  - Explicit `as Type` cast or `Expr::RecordConstruction` matching the inferred type.
- **Keep visible when:**
  - The initializer is a function/method call, field read, binary op, `match`/`if`, collection literal (`[]`, `{}`), or a constructor whose type is widened to an existential (`any Trait`) or union.

### 2.4 Expanded Hint Kinds (Configurable)
- `telos.inlayHints.bindingTypes` (default `true`): `let` / destructuring binding types.
- `telos.inlayHints.closureParameterTypes` (default `true`): closure parameters (`|item|` -> `|item: String|`) positioned cleanly inside `|...|`.
- `telos.inlayHints.returnTypes` (default `false`): optional inferred return type hints on unannotated methods/functions.
- `telos.inlayHints.parameterNames` (default `"literals"` | `"all"` | `"none"`): positional call-site parameter name hints (skipping when the argument expression is an identifier matching the parameter name, or for single-arg obvious calls like `print(x)`).
- `telos.inlayHints.chainingHints` (default `false`): end-of-line intermediate type hints on multi-line method chains (`items\n  .filter(...)\n  .map(...)`).

---

## 3. Upgraded Semantic Tokens (`P0-7`, `P1-13`)

### 3.1 Fix Stale Semantic-Token Cache Key (`P0-7`)
- **Current Bug:** `Backend::semantic_tokens_for_request` (`telos-lsp/src/backend.rs`) caches tokens keyed **only by `document.revision`**. When a file opens or is edited, the first token request runs while `source_match != Exact` and caches lexical-only tokens. When the analyzer publishes the exact snapshot and sends `workspace/semanticTokens/refresh`, VS Code re-requests tokens, hits the same `document.revision` cache entry, and receives the **stale lexical-only tokens**!
- **Fix:** Key the token cache by `(uri, document.revision, semantic_generation: Option<u64>)` where `semantic_generation = matches!(request.source_match, SourceMatch::Exact).then(|| compiler.generation)`. After `workspace/semanticTokens/refresh`, `(rev, Some(gen))` misses the `(rev, None)` lexical entry and computes full semantic tokens.

### 3.2 Real Incremental Delta Computation (`textDocument/semanticTokens/full/delta`)
- **Current Bug:** `semantic_tokens_full_delta` always emits a single `SemanticTokensEdit` replacing the entire array (`start: 0, delete_count: prev.len(), data: Some(next)`).
- **Fix (5-`u32` Chunked Prefix/Suffix Diff):**
  1. Treat `prev` and `next` as slices of 5-`u32` encoded tokens (`[deltaLine, deltaStart, length, tokenType, tokenModifiers]`).
  2. Scan `prefix` from the front while `prev[i] == next[i]`.
  3. Scan `suffix` from the back while `prev[prev.len() - 1 - j] == next[next.len() - 1 - j]` (stopping before `prefix`, and noting that because token 0 after the edit uses `deltaLine` relative to the preceding token, exact equality on the 5-tuple automatically preserves delta integrity!).
  4. If `prefix + suffix == prev.len() && prev.len() == next.len()`, return `edits: vec![]`.
  5. Otherwise emit a single minimal `SemanticTokensEdit { start: (prefix * 5) as u32, delete_count: ((prev.len() - prefix - suffix) * 5) as u32, data: Some(next[prefix..next.len() - suffix].to_vec()) }`.
  - Typical single-line edit drops payload from ~2,000 `u32`s to **5–15 `u32`s**.

### 3.3 Viewport Range Provider (`textDocument/semanticTokens/range`)
- Advertise `range: Some(true)` in `SemanticTokensOptions`.
- Serve visible-viewport tokens by filtering the cached/computed token slice to `[params.range.start.line, params.range.end.line]` (re-anchoring the first emitted token's `delta_line` / `delta_start` to absolute coordinates) so large files highlight the visible screen in < 1 ms on open.

### 3.4 Semantic Token Modifiers Bitmask
Populate `SemanticTokensLegend.token_modifiers` (currently empty) backed directly by `SourceSemanticIndex` and `SemanticSnapshot`:

| Bit | Modifier | Telos Backing Signal | Visual Effect in Themes |
|---:|---|---|---|
| `0` | `declaration` | `OccurrenceRole::Declaration` / declaration name sites | Distinguishes definitions from uses |
| `1` | `readonly` | Immutable `let` / `const` bindings, read-only getters/fields | Differentiates `let` from `let mut` |
| `2` | `modification` | `let mut` bindings, `mut` fields, `OccurrenceRole::Write` | Subtle emphasis/underline on mutable state |
| `3` | `deprecated` | Deprecated declarations & callables (`DocumentationRecord` / attributes) | Strikethrough in editor |
| `4` | `static` | `DispatchSide::Class` (`Self.` members), `static` / `typeData` items | Distinguishes class-side vs instance-side |
| `5` | `defaultLibrary` | Targets owned by `ProjectIdentity::Universe` | Distinguishes Universe stdlib types/methods |
| `6` | `abstract` | `trait` requirements and abstract classes/methods | Italic/muted distinction |

- Pair with `semanticTokenScopes` in `tools/telos-vscode/package.json` mapping Telos's custom `"selector"` token type to `["constant.other.symbol.telos", "entity.name.function.telos"]` so selectors highlight consistently across all VS Code themes.

### 3.5 Eliminate Redundant Lexing in `contextual.rs` (`P2-2`)
- Reuse the single token stream from `semantic_tokens.rs` (or cached per-revision lexer output) instead of spawning fresh `Lexer::new(text)` passes in `contextual_mut_ranges` and `contextual_any_ranges`.

---

## 4. Acceptance Criteria

- [ ] Rapid typing inside a method produces **zero** blank inlay-hint frames on unchanged lines; edited lines suppress only the actively edited binding.
- [ ] Inlay hints emit `InlayHintLabelPart` with clickable `location` targets for nominal types and lazy tooltips via `inlayHint/resolve`.
- [ ] `ServerConfig::default()` and `package.json` agree on `suppressObvious = true`; `did_change_configuration` triggers `inlay_hint_refresh()`; constructor initializers (`Point(...)`) are suppressed when obvious.
- [ ] **P0-7:** Opening a file and waiting for `workspace/semanticTokens/refresh` upgrades tokens from lexical to full semantic tokens (never returning the cached lexical-only array).
- [ ] `semantic_tokens_full_delta` emits minimal prefix/suffix edits (`< 20 u32` on a single-token edit); `semantic_tokens_range` and all 7 modifiers are live and tested.
