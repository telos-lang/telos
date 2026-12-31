# 02 — Autocomplete, Selectors & Ergonomics

**Last Updated:** 2026-12-23 (Phase 3 — Implementation-Grade Specification)  
**Priority:** M1 (ranking, metadata, `TypeStore` relief) / M4 (new contexts & `completionItem/resolve`)  
**Primary Files:** `telos-lsp/src/completion.rs`, `telos-lsp/src/backend.rs`, `telos-lsp/src/import_completion.rs`, `telos-semantic/src/editor.rs`

---

## 1. Audited Defects & Ergonomic Gaps

1. **Operator Selectors Pollute `.` Completion (`P0-5`):** `compiler_class_completions` sorts by `(deprecated, label)`. In ASCII, `!`, `+`, `-`, `<`, `=`, `[` precede `a`–`z`, placing `!=(_)`, `+(_)`, `==(_)`, `[_]` above `isEmpty`, `byteCount`, and `trim`.
2. **Sparse Metadata (`P1-5`):** `CompletionItem.detail` only holds `member.owner.name` (e.g. `"String"`). No parameter names/labels, no return type, no route-arm count, and LSP 3.17 `CompletionItemLabelDetails` is unused.
3. **Wrong `CompletionItemKind` on Scope Completions (`P1-5`):** `compiler_value_completions` assigns `CompletionItemKind::VARIABLE` to every item (classes, traits, data types, functions, constants, modules).
4. **Missing `::` Trigger & Associated/Variant Completion (`P1-4`):** `completion_provider.trigger_characters` is `["."]`. `Option::`, `Result::`, `Color::`, and `Type::methodRef` do not trigger completion.
5. **String Interpolation Blind Spot (`P1-4`):** `blank_incomplete_member_dots` skips everything inside `"..."`, so `"\(name.)"` fails to blank the trailing dot and gets no member completion.
6. **No Labeled-Argument Completion (`P1-4`):** Inside `rect.move(|)` or `rect.move(to: p, |)`, unused external labels (`duration: `) are not suggested.
7. **Eager Plain-Text Docs & Rigid Prefix Filtering (`P1-5`):** `documentation` only attaches `doc.summary` as plain `Documentation::String`, and `backend.rs` filters with strict `item.label.starts_with(&partial)` instead of letting VS Code fuzzy-match against `filter_text`.

---

## 2. Tiered `sortText` Ranking & Operator Policy

Every completion item receives a deterministic `sort_text` of the form `"{tier:02}_{tiebreaker}_{normalized_label}"`:

| Tier | `sortText` Prefix | Category | Example |
|---|---|---|---|
| **0** | `00_` | Contextual exact fit: unused external call labels (`to: `), expected-type variants (`Some`, `None`), or exact-type local bindings | `duration: `, `Some` |
| **1** | `10_` | Direct own fields, `data` components, and getters on the receiver type | `isEmpty`, `byteCount`, `name` |
| **2** | `20_` | Direct own methods on the receiver type | `trim`, `split(_)` |
| **3** | `30_` | Inherited superclass & trait-conformance members | `compareTo(_)`, `toString` |
| **4** | `40_` | Universal `Object` / blanket members | `hash`, `className` |
| **5** | `50_` | Operator & subscript selectors (`+(_)`, `==(_)`, `[_]`) — **omitted by default on `.`** unless `telos.completion.showOperators == true`, or `partial_member` starts with an operator punctuation byte, or context is `#selector` / `::methodref` | `==(_)` |
| **6** | `90_` | Deprecated members (paired with `tags: Some(vec![CompletionItemTag::DEPRECATED])`) | `legacySize` |

### Operator Classification Rule
A selector is classified as an operator/subscript when `matches!(selector.kind, SelectorKind::SubscriptGet | SelectorKind::SubscriptSet)` or `selector.base` begins with a non-alphabetic, non-`_` ASCII byte (`+`, `-`, `*`, `/`, `%`, `=`, `!`, `<`, `>`, `&`, `|`, `^`, `~`, `?`).

---

## 3. Wire Format: `CompletionItemLabelDetails`, Snippets & `completionItem/resolve`

### A. LSP 3.17 `CompletionItem` Schema (Before vs After)

**Before (current):**
```json
{
  "label": "move(_,to,duration)",
  "kind": 2,
  "detail": "Point",
  "insertText": "move(${1:_}, to: ${2:to}, duration: ${3:duration})",
  "insertTextFormat": 2,
  "documentation": "Moves the point."
}
```

**After (target):**
```json
{
  "label": "move(_, to:, duration:)",
  "labelDetails": {
    "detail": " (_ dx: Int, to: Point, duration: Float) -> Unit",
    "description": "Point"
  },
  "kind": 2,
  "sortText": "20_move",
  "filterText": "move to duration",
  "insertText": "move(${1:dx}, to: ${2:target}, duration: ${3:duration})$0",
  "insertTextFormat": 2,
  "data": {
    "v": 1,
    "generation": 42,
    "target": { "kind": "callable", "module": "app.geometry", "owner": "Point", "selector": "move(_,to,duration)", "side": "instance" }
  }
}
```

### B. `CompletionItemKind` Mapping Contract (Shared Across Member & Lexical Completion)

| Telos Construct | `CompletionItemKind` |
|---|---|
| `class` | `CLASS` |
| `data` | `STRUCT` |
| `trait` | `INTERFACE` |
| `type` alias / `typeData` / `intrinsic` | `TYPE_PARAMETER` / `CLASS` |
| `data` variant / `typeData` case | `ENUM_MEMBER` |
| `data` component / stored field `_x` | `FIELD` |
| Getter / setter selector | `PROPERTY` |
| Instance method / class-side method | `METHOD` |
| Module function | `FUNCTION` |
| `init Self` constructor | `CONSTRUCTOR` |
| `const` binding | `CONSTANT` |
| `let` / `let mut` / param | `VARIABLE` |
| Module / import root | `MODULE` |
| Labeled call argument (`to: `) | `PROPERTY` (Tier 0) |

### C. Snippet Generation Rules
- **Getters & properties (`SelectorKind::Getter`):** Plain text `name` (no `()`).
- **Zero-arg methods:** `name()$0`.
- **Positional & labeled methods:** Use real parameter local names from `CallableSemanticSignature.parameters` as placeholders (`split(${1:separator})$0`, `move(${1:dx}, to: ${2:target})$0`).
- **Trailing closure methods:** When the final parameter has a function type and no external label, emit `map { |${1:item}| $0 }` or `map(${1:|item| ...})$0` matching Telos's canonical closure syntax (`|x| { ... }`).
- **Multi-arm typed routes:** Collapse all arms sharing `(owner, selector)` into **one** completion item whose `labelDetails.detail` shows the route entry signature plus ` (N routes)` (e.g. ` (_ value: Int | Float) -> String (3 routes)`).

### D. Lazy `completionItem/resolve`
- Advertise `completion_provider.resolve_provider = Some(true)`.
- Keep `textDocument/completion` free of full Markdown rendering so 100+ items serialize in < 2 ms.
- In `Backend::completion_resolve`:
  1. Deserialize `item.data` into `CompletionResolveData { v: u8, generation: u64, target: ResolveTarget }`.
  2. Look up `target` against the current `Arc<SemanticSnapshot>` (tolerating a newer generation as long as the canonical ID still resolves).
  3. Populate `item.documentation = Some(Documentation::MarkupContent(MarkupContent { kind: MarkupKind::Markdown, value }))` using the **same shared renderer** as `hover.rs` (fenced ```` ```telos ```` signature + route-arm table if multi-arm + full TelosDoc `summary` + `body_markdown` + directives + examples).

---

## 4. Expanded Completion Contexts & Recovery Algorithms

### A. String Interpolation Dot Blanking (`"\(name.)"`)
Update `blank_incomplete_member_dots` in `telos-lsp/src/backend.rs` with a small state stack instead of a flat `quote: Option<u8>` flag:
- Maintain `enum LexState { Code { paren_depth: usize }, String { delimiter: u8 } }`.
- Inside `String { delimiter: b'"' }`: when encountering `\(` (unescaped), push `Code { paren_depth: 0 }`.
- Inside `Code`: track `(` / `)` depth; when `)` closes `paren_depth == 0` and an enclosing `String` state is below it on the stack, pop back to `String`.
- Apply trailing-dot blanking whenever top-of-stack is `Code` — including when followed by `)` closing an interpolation (`"\(name.)"`).

### B. `::` Associated, Variant & Method-Ref Completion
- Update `completion_provider.trigger_characters` to `Some(vec![".".into(), ":".into()])`.
- In `Backend::completion`, detect `::` directly before the cursor (or `Type::partial|`):
  - If the trigger was a single `:` (not `::`), only return type-position completions when inside a type annotation (`let x: |`, `-> |`), never spamming value completions on `label: `.
  - On `Type::|`, resolve `Type` via `SourceScopeIndex` / `SemanticSnapshot`:
    - If `data` sum type -> emit all variants (`Some(${1:value})$0`, `None`) at Tier 0.
    - If `typeData` / static domain -> emit all static cases at Tier 0.
    - If `class` / `trait` -> emit associated types, static domains, and `::methodRef` selectors.

### C. Labeled-Argument Completion Inside Calls
- Reuse the lexer-aware `call_site_at` from `03-typed-routes-and-overloads.md`.
- When cursor is at the start of an argument slot (`foo(|)`, `foo(1, |)`, `foo(to: p, dur|)`):
  - Collect all candidate callables/routes matching the already-supplied prefix.
  - Gather all remaining unused external labels across surviving candidates.
  - Emit each label as `label: ` (`sortText: "00_{label}"`, `insertText: "{label}: $0"`, `labelDetails.detail: " {param_type}"`) alongside normal in-scope value completions (Tier 1+).

### D. Client-Side Fuzzy Filtering
- Remove `items.retain(|item| item.label.starts_with(&target.partial_member))` in `telos-lsp/src/backend.rs` when returning a complete receiver list (`CompletionList { is_incomplete: false, items }`).
- VS Code natively performs subsequence/fuzzy matching against `filterText`, so typing `str.bc` matches `byteCount` and `p.mv` matches `move(_, to:, duration:)`.

---

## 5. Verification & E2E Test Matrix (`telos-lsp/tests/`)

| Test Case | Input / Trigger | Expected Assertion |
|---|---|---|
| `dot_completion_hides_operators_by_default` | `v_str.` | Zero operator selectors (`+(_)`, `==(_)`, `!=(_)`); `isEmpty`, `byteCount` appear in Tier 1 |
| `dot_completion_shows_operators_when_configured` | `v_str.` (`showOperators: true`) | Operators present with `sortText` starting `"50_"` (after all named methods) |
| `dot_completion_label_details_and_resolve` | `p.` -> `completionItem/resolve` | `labelDetails.detail` has full signature + return type; resolved `documentation` is `MarkupKind::Markdown` with fenced `telos` block and TelosDoc `body_markdown` |
| `double_colon_variant_completion` | `Option::` and `Result::O` | Returns `Some`, `None` (`ENUM_MEMBER`, Tier 0); `Result::O` includes `Ok` |
| `interpolation_dot_completion` | `let s = "\(name.)"` | Blanked inside `\(...\)`; returns `String` members (`isEmpty`, `trim`, etc.) |
| `self_Self_super_completion` | `self.`, `Self.`, `super.` inside class method | `self.` shows instance members + `_fields`; `Self.` shows class-side factories; `super.` shows superclass methods |
| `generic_and_chained_completion` | `list.first.` (`List<String>`), `person.name.` | Resolves `Option<String>` and `String` members respectively |
| `labeled_argument_completion` | `rect.move(10, |)` | Suggests `to: ` and `duration: ` at Tier 0 with parameter types |
| `value_completion_kinds_accurate` | Top-level scope | `class` -> `CLASS`, `data` -> `STRUCT`, `trait` -> `INTERFACE`, `fn` -> `FUNCTION`, `const` -> `CONSTANT`, `let` -> `VARIABLE` |
| `fuzzy_filter_text_preserved` | `v_str.bc` | Server returns full candidate list with `filterText: "byteCount"` (not dropped by `starts_with`) |
