# Comparative Research Report: Rust (`rust-analyzer` + `editors/code`)

**Date:** 2026-12-23  
**Ecosystem:** `rust-lang/rust-analyzer` (Rust LSP server) + `editors/code` (VS Code extension)  
**Primary Telos Parallels:** Rust-native incremental LSP architecture, trait methods & method resolution, generics/`where` clauses, virtual/sysroot stdlib sources, clickable inlay hints, semantic token deltas, and VS Code client middleware.

---

## 1. Architecture, Incremental Pipeline & Cancellation

### 1.1 Pure, I/O-Free Database Split (`AnalysisHost` / `Analysis`)
- Core analysis performs **zero filesystem I/O**. Every external mutation enters through `AnalysisHost::apply_change(&mut self, ChangeWithProcMacros)` wrapping `FileChange` (`change_file`, `set_roots`, `set_crate_graph`) ([Architecture Guide](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/guide.md)).
- `AnalysisHost` is the exclusive mutator; `AnalysisHost::analysis(&self)` produces cheap, cloneable `Analysis` snapshots (newtype wrappers over the Salsa `RootDatabase`) dispatched to the worker threadpool.
- Every `Analysis` query returns `Cancellable<T>`. Calling `AnalysisHost::apply_change` triggers writer-side cancellation across all in-flight `Analysis` snapshots, **blocks until all active snapshots are dropped**, and then applies the batched mutation in-place. Worker threads catch `Err(Cancelled)` cleanly and never serve stale data.

### 1.2 Main Event Loop & Open-Buffer Precedence (`mem_docs`)
- `GlobalState::run` (`crates/rust-analyzer/src/main_loop.rs`) merges editor LSP notifications and `vfs-notify` filesystem watcher events, batches mutations in `GlobalState::process_changes` (`crates/rust-analyzer/src/global_state.rs`), and dispatches read requests via `let snapshot = self.snapshot(); self.task_pool.handle.spawn_with_sender(...)` ([main_loop.rs](https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/src/main_loop.rs), [Discussion #16578](https://github.com/rust-lang/rust-analyzer/discussions/16578)).
- **Critical race guard (`mem_docs`):** `main_loop.rs` explicitly ignores `didChangeWatchedFiles` disk events for any URI currently tracked in `mem_docs` (open editor buffers), guaranteeing that background saves, `git` operations, or external formatters never overwrite live unsaved typing.

### 1.3 Source Roots, Library Durability & Firewall Queries (`LSPX002` Blueprint)
- **Library Durability:** Files (`FileId`) are partitioned into disjoint `SourceRoot`s carrying an `is_library` flag mapped to higher Salsa durability levels so stdlib and external dependencies stay cached while workspace files churn. The analyzer only sees relative UTF-8 paths inside a `SourceRoot`.
- **Rowan Lossless CST:** Every file parses independently into an immutable lossless syntax tree with parent/sibling pointers and best-effort error recovery.
- **Position-Independent Firewalls (`ItemTree`, `AstIdMap`, `block_def_map_query`):** Module-tree and name-resolution queries never depend directly on the raw `parse` CST. Whitespace or function-body-only edits stop at Salsa early-cutoff when `ItemTree` / `block_def_map` is unchanged.
- **Source Map Pattern:** Lowering assigns stable positional/file-local IDs (`ItemLoc`, `ExprId`, `AstId`) paired with separate source maps linking IDs back to transient CST offsets — keeping volatile byte offsets completely out of query keys and cached values.
- **Per-Function Inference:** Function bodies lower into HIR expressions with explicit `Missing` placeholders and infer `ExprId -> Type` at per-function granularity.
- **Crash-Safety Invariant:** Malformed syntax, broken builds, and macro failures must never panic ordinary IDE features; maintainers use `stdx::never!` / `stdx::always!` with safe fallbacks ([CLAUDE.md](https://github.com/rust-lang/rust-analyzer/blob/master/CLAUDE.md)).

---

## 2. Dot-Autocomplete, Ranking, Snippets & Lazy Resolution

### 2.1 Incomplete Member Syntax ("IntelliJ Trick")
- For incomplete member expressions like `foo.bar|` or `foo.\nlet y = 1`, `ide-completion` inserts a dummy identifier at the cursor, reparses the modified file into a valid-enough CST, and constructs `CompletionContext` carrying `expected_name: Option<NameOrNameRef>` (e.g., active parameter name) and `expected_type: Option<Type>` ([Architecture Guide](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/guide.md)).

### 2.2 Dot Completion (`complete_dot`) & Relevance Scoring (`CompletionRelevance`)
- `crates/ide-completion/src/completions/dot.rs` extracts the semantic receiver type from `DotAccess`, checks inherent and trait implementations (including special syntactic sugar like `Future` -> `.await`), and emits fields, inherent methods, and trait methods ([`dot.rs`](https://fuchsia.googlesource.com/third_party/github.com/rust-lang/rust-analyzer/+/81e621af0b1cc33102d1180e1e7bb227e60d547c)).
- **`CompletionRelevance` & server-side sorting:** `ide::CompletionRelevance` ([ide docs](https://rust-lang.github.io/rust-analyzer/ide/)) is computed in `ide-completion` and mapped to a score driving LSP `sortText` ([Issue #7935](https://github.com/rust-lang/rust-analyzer/issues/7935)). Verified field example: `type_match: Some(CompletionRelevanceTypeMatch::Exact)` ([rust.googlesource.com diff](https://rust.googlesource.com/rust/+/592311db8bb259e8e79d708e7832bddf56004c55%5E1..592311db8bb259e8e79d708e7832bddf56004c55/)), floating methods/fields whose return type matches the expected type to the top.

### 2.3 Callable Snippets & Companion Completion Ergonomics
All verified defaults from [Configuration (`config.rs`)](https://rust-analyzer.github.io/book/configuration.html):
- **`rust-analyzer.completion.callable.snippets`** (default `"fill_arguments"`): controls whether completing a function/method inserts parentheses and pre-fills argument snippet placeholders (`"fill_arguments"`), adds empty parentheses (`"add_parenthesis"`, configured via `CallableSnippets` enum in `ide`), or inserts only the name (`"none"`) ([ide docs](https://rust-lang.github.io/rust-analyzer/ide/), [Stack Overflow](https://stackoverflow.com/questions/55533379/how-can-i-make-vs-code-add-parentheses-when-autocompleting-functions)).
- **Smart punctuation & sugar completion toggles (all default `true`):**
  - `completion.addColonsToModule`: appends `::` when completing modules outside `use`.
  - `completion.addSemicolonToUnit`: appends `;` for unit-returning calls (`,` inside `match` arms).
  - `completion.autoAwait.enable`, `completion.autoIter.enable`, `completion.autoself.enable`, `completion.autoDyn.enable`, `completion.turbofish.enable`.
- **`completion.fullFunctionSignatures.enable`** (default `false`): shows full fn/method signatures in completion docs.
- **Method-only exclusion (`completion.autoimport.exclude`):** Default excludes `core::borrow::Borrow` and `BorrowMut` with `type: "methods"` only so noisy blanket methods don't pollute `.` completion while the trait name itself remains completable in `where`/type positions.
- **Postfix & Custom Snippets (`crates/ide-completion/src/snippet.rs`):** `completion.postfix.enable` (default `true`) and `completion.snippets.custom` support dot-triggered postfix completions (`ok`, `err`, `some`, `arc`, `rc`, `pinbox`, with `requires` auto-import) ([snippet.rs](https://rust-lang.github.io/rust-analyzer/src/ide_completion/snippet.rs.html)).

### 2.4 Lazy `completionItem/resolve` & `additionalTextEdits`
- On LSP 3.16+, `rust-analyzer` inspects `ClientCapabilities.textDocument.completion.completionItem.resolveSupport.properties` (e.g., `["documentation", "detail", "additionalTextEdits"]`) and advertises `CompletionOptions::resolve_provider` so heavy fields — especially `additionalTextEdits` for auto-imports — are lazily computed only for the focused item via `ide::CompletionFieldsToResolve` ([Issue #6366](https://github.com/rust-lang/rust-analyzer/issues/6366), [ide docs](https://rust-lang.github.io/rust-analyzer/ide/)).
- Auto-import formatting is governed by `completion.autoimport.enable` + `imports.granularity.group`, `imports.prefix`, `imports.merge.glob`.
- **Empty edits wire pitfall:** Always emit `additional_text_edits: None` (never `Some(vec![])`) when no edits are needed ([Issue #11467](https://github.com/rust-lang/rust-analyzer/issues/11467)).

---

## 3. Go-to-Definition, Implementations & Virtual/Stdlib Sources

- **Unified Semantic Navigation Layer:** Navigation lives in `crates/ide/src/{goto_definition,goto_declaration,goto_implementation,goto_type_definition}.rs`, backed by `crates/hir/src/semantics.rs`, `semantics/source_to_def.rs`, `semantics/child_by_source.rs`, and `source_analyzer.rs` ([scip.rs source tree](https://rust-lang.github.io/rust-analyzer/src/rust_analyzer/cli/scip.rs.html)).
- **Method & Trait Dispatch:** `hir_ty/src/method_resolution/{probe,confirm}.rs` and `autoderef.rs` feed IDE features through `hir::Semantics` and `try_to_nav(self.sema)`.
- **Recursive Virtual Files (`HirFileId`):** Macro expansions act as virtual source files via `enum HirFileId { FileId(FileId), Macro(MacroCallId) }` bit-packed into a single `u32`, letting `goto_definition` map generated items back to real source spans.
- **On-Demand Resolution for Erased Segments:** Name resolution drops intermediate path segments (`foo`, `bar` in `use foo::bar::baz`) to keep caches small; `goto_definition` resolves intermediate segments on demand when the cursor lands on them.
- **Stdlib / Sysroot Navigation:** `GlobalState::fetch_workspaces` queries `rustc --print sysroot`, creates high-durability library `SourceRoot`s for `rust-src`, and links them into the `CrateGraph` ([installation.md](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/installation.md)).

---

## 4. Hover, Doc Rendering & Actions

- **Modular Hover & Intra-Doc Links:** Lives in `crates/ide/src/hover.rs`, `hover/render.rs`, `doc_links.rs`, and `doc_links/intra_doc_links.rs`. Resolves `[Type]` / `[method](path)` intra-doc links using `rust-analyzer`'s own path resolver into clickable links inside hover popovers ([Issue #6168](https://github.com/rust-lang/rust-analyzer/issues/6168)).
- **Hover Rendering Controls (`rust-analyzer.hover.*`, [Configuration](https://rust-analyzer.github.io/book/configuration.html)):**
  - **Generic substitutions:** `hover.maxSubstitutionLength` = `20` (`null` = unlimited, `"hide"` = off; truncates concrete generic argument expansions with an ellipsis so complex types never blow up the popover).
  - **Memory layout:** `hover.memoryLayout.enable` = `true`, `size` = `"both"`, `alignment` = `"hexadecimal"`, `offset` = `"hexadecimal"`, `padding` = `null`, `niches` = `false` ([arXiv 2412.06251](https://arxiv.org/html/2412.06251v2)).
  - **Item previews:** `hover.show.enumVariants` = `5`, `hover.show.fields` = `5`, `hover.show.traitAssocItems` = `null`, `hover.dropGlue.enable` = `true`.
  - **Docs & links:** `hover.documentation.enable` = `true`, `keywords.enable` = `true`, `links.enable` = `true`.
- **Hover Actions (`ide::HoverAction`):** Attaches clickable footer links (`GoToType`, `Implementation`, `Run`, `Debug`, `UpdateTest`) directly inside hover popovers ([HoverAction docs](https://rust-lang.github.io/rust-analyzer/ide/enum.HoverAction.html)), governed by `hover.actions.enable` = `true`, `gotoTypeDef.enable` = `true`, `implementations.enable` = `true`, `references.enable` = `false`, `run.enable` = `true`, `debug.enable` = `true`, `updateTest.enable` = `true`.
- **Embedded Doctest Highlighting:** `crates/ide/src/syntax_highlighting/inject.rs` recursively highlights Rust code inside doc comments and doctests ([inject.rs](https://rust-lang.github.io/rust-analyzer/src/ide/syntax_highlighting/inject.rs.html)).

---

## 5. Signature Help, Inlay Hints & Semantic Tokens

### 5.1 Signature Help
- Lives across `crates/ide/src/signature_help.rs` and `crates/rust-analyzer/src/handlers/` (`active_parameter.rs` helper) ([rust_analyzer/lib.rs](https://rust-lang.github.io/rust-analyzer/src/rust_analyzer/lib.rs.html)).
- Configured by `signatureInfo.detail` = `"full"` (full callable signature vs parameters-only) and `signatureInfo.documentation.enable` = `true` ([Configuration](https://rust-analyzer.github.io/book/configuration.html)).

### 5.2 Modular Inlay Hints & Suppression Heuristics (`crates/ide/src/inlay_hints/`)
Dedicated submodules: `bind_pat.rs`, `chaining.rs`, `closure_ret.rs`, `closure_captures.rs`, `param_name.rs`, `generic_param.rs`, `closing_brace.rs`, `adjustment.rs`, `bounds.rs`, `discriminant.rs`, `implied_dyn_trait.rs`.

All verified defaults from [Configuration](https://rust-analyzer.github.io/book/configuration.html):
- **Type hints (`bind_pat.rs`):** `typeHints.enable` = `true`, `location` = `"inline"`, `renderColons` = `true`, `hideNamedConstructor` = `false` (hides hints on `Foo::new()` when `true`), `hideClosureInitialization` = `false`, `hideClosureParameter` = `false`, `hideInferredTypes` = `false`, `maxLength` = `25` (`null` = unlimited, soft hint).
- **Parameter hints (`param_name.rs`):** `parameterHints.enable` = `true`, `parameterHints.missingArguments.enable` = `false` (shows parameter name hints for missing args at call sites).
- **Chaining & closing braces:** `chainingHints.enable` = `true`, `closingBraceHints.enable` = `true` (`minLines` = `25`).
- **Advanced / opt-in hints:**
  - `expressionAdjustmentHints.enable` = `"never"`, `disableReborrows` = `true` (skips builtin `&*` reborrows while keeping overloaded `Deref`), `mode` = `"prefix"`, `hideOutsideUnsafe` = `false`.
  - `genericParameterHints`: `const.enable` = `true`, `lifetime.enable` = `false`, `type.enable` = `false`.
  - `impliedDynTraitHints.enable` = `true`, `closureReturnTypeHints.enable` = `"never"` (`closureStyle` = `"impl_fn"`), `discriminantHints.enable` = `"never"`, `implicitDrops.enable` = `"never"`, `lifetimeElisionHints.enable` = `"never"`.
- **Clickable Parts & Lazy `inlayHint/resolve`:** Emits clickable `InlayHintLabelPart` items via `try_to_nav(self.sema)` ([inlay_hints.rs](https://docs.rs/ra_ap_ide/latest/src/ra_ap_ide/inlay_hints.rs.html)). `crates/rust-analyzer/src/lsp/to_proto.rs` (`pub(crate) fn inlay_hint`) computes `let needs_resolve = ...` to defer heavy tooltip/location/edit payloads until `inlayHint/resolve` ([Issue #15604](https://github.com/rust-lang/rust-analyzer/issues/15604)).
- **Flicker Caveat:** Dropping hints on syntax errors causes flicker unless editors debounce or the server remaps prior hints ([Zed Discussion #10390](https://github.com/zed-industries/zed/discussions/10390)).

### 5.3 Semantic Tokens & Delta Diffs
- **Custom Token Modifiers & Theme Scopes (`editors/code/package.json`):** Declares `semanticTokenModifiers` including `async`, `consuming` ("Style for locals that are being consumed"), and `mutable` (gated by `semanticHighlighting.nonStandardTokens` = `true`), and maps custom tokens to TextMate scopes via `semanticTokenScopes` (e.g., `"attribute": ["meta.attribute.rust"]`, `"boolean": ["constant.language.boolean.rust"]`) ([editors/code/package.json](https://github.com/rust-lang/rust-analyzer/blob/master/editors/code/package.json)).
- **Granular Toggles:** `comments.enable` (`true`), `strings.enable` (`true`), `doc.comment.inject.enable` (`true`), `operator.enable` (`true`), `operator.specialization.enable` (`false`), `punctuation.enable` (`false`), `punctuation.specialization.enable` (`false`, disambiguates `<`/`>` generics from comparisons, [Issue #16402](https://github.com/rust-lang/rust-analyzer/issues/16402)), `punctuation.separate.macro.bang` (`false`).
- **Canonical Delta Diff Algorithm:** Downstream Rust LSPs (e.g., Tinymist `semantic_tokens_delta.rs`) cite `crates/rust-analyzer/src/semantic_tokens.rs#L219` as the reference implementation for computing minimal LSP `SemanticTokensEdit` diffs ([Tinymist reference](https://gitlab.kit.edu/andrej.rode/tinymist/-/blob/v0.13.41/crates/tinymist-query/src/semantic_tokens_delta.rs)).
- **`augmentsSyntaxTokens` Trade-Off:** `editors/code/src/client.ts` sets `caps.augmentsSyntaxTokens = false` so VS Code trusts semantic tokens over TextMate, though maintainers noted this suppresses TextMate injection inside doc comments unless handled explicitly ([Issue #16253](https://github.com/rust-lang/rust-analyzer/issues/16253)).

---

## 6. VS Code Extension Middleware, On-Type Formatting & Practitioner Traps

- **Lockstep Custom Protocol (`lsp/ext.rs` <-> `lsp_ext.ts`):** Custom requests are typed in lockstep between Rust and TypeScript. Client explicitly advertises supported custom commands (`runSingle`, `debugSingle`, `showReferences`, `gotoLocation`) in `initialize` so non-VS Code clients don't receive dead links.
- **Client Middleware (`editors/code/src/client.ts`):** Uses `vscode-languageclient` middleware hooks including `handleDiagnostics()` ([Issue #14280](https://github.com/rust-lang/rust-analyzer/issues/14280)) and code-action rewriting to `applyActionGroup` ([Issue #13759](https://github.com/rust-lang/rust-analyzer/issues/13759)).
- **On-Type Formatting Triggers (`rust-analyzer.typing.triggerChars` = `"=."`):** `=` smartly inserts/removes `;`, `.` auto-indents method chains, `{`/`(` wrap expressions, `>` after `->` adds space, `<` in type/path position closes `>` ([Configuration](https://rust-analyzer.github.io/book/configuration.html)). Bracket matching and `onEnterRules` live in `editors/code/language-configuration.json` ([Issue #16402](https://github.com/rust-lang/rust-analyzer/issues/16402)).
- **Documented Traps to Avoid in Telos:**
  1. **`CodeAction` `edit` + `command` VS Code regression (`#13759`):** Grouped actions required `applyActionGroup` middleware because VS Code once stopped running `command` after applying `edit`.
  2. **VS Code fork capability mismatch (`#23137`, Aug 2026):** Forks (e.g., Cursor) can falsely advertise custom command support — always negotiate custom Telos commands explicitly in `initializationOptions`.
  3. **Non-shell `PATH` (`#16837`):** VS Code doesn't source interactive shell profiles when spawning LSP servers — resolve workspace/bundled binaries directly rather than relying solely on `PATH`.
  4. **Invalid relative URIs on `didChangeWatchedFiles` (`#19910`):** Diff viewers / AI extensions can send relative paths — ignore malformed URIs gracefully instead of panicking.

---

## 7. Concrete Telos Design Blueprint & Verification Tests

| Pattern Adopted | Target Telos Crate / File | Concrete Implementation Spec | Verification Test |
|---|---|---|---|
| `mem_docs` open-buffer precedence | `telos-lsp/src/analysis_service.rs` | Skip `disk_refreshes` for any URI present in `DocumentStore` open overlays. | `open_buffer_wins_over_watched_disk_change` |
| `CompletionRelevance` + method-only exclude | `telos-lsp/src/completion.rs` | Compute `expected_type: Option<TypeId>` at dot/lexical sites; boost exact type match; exclude/demote blanket `Object`/`Any` methods while keeping `Object` completable in type position. | `dot_completion_boosts_expected_type_and_demotes_blanket_methods` |
| `completionItem/resolve` + `CompletionFieldsToResolve` | `telos-lsp/src/completion.rs`, `handlers.rs` | Defer full TelosDoc & auto-import `additionalTextEdits` to `completionItem/resolve` gated on client `resolveSupport`; emit `None` (never `Some(vec![])`) when empty. | `completion_resolve_populates_docs_and_omits_empty_edits` |
| `HoverAction` + intra-doc links + `maxSubstitutionLength` | `telos-lsp/src/hover.rs`, `telos-semantic/src/documentation.rs` | Render fenced ```` ```telos ````, truncate deep generic expansions (default 20–40 chars configurable), resolve `@see`/`@raises`/`[Type]`, append `Go to Type` / `Implementations` footer actions when client advertises command support. | `hover_renders_intra_doc_links_and_actions` |
| `InlayHintLabelPart` + `needs_resolve` + suppression | `telos-lsp/src/inlay_hints.rs` | Add `maxLength`, `hideNamedConstructor`, clickable `location` parts, and lazy `inlayHint/resolve`. | `inlay_hint_label_parts_resolve_locations` |
| Custom `semanticTokenScopes` + minimal delta diffs | `tools/telos-vscode/package.json`, `telos-lsp/src/semantic_tokens.rs` | Register `"selector"` token type + `"mutable"` modifier with TextMate fallbacks; key delta cache by `(uri, revision, semantic_generation)`. | `semantic_tokens_delta_invalidates_on_generation_change` |
