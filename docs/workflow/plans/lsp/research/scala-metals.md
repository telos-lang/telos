# Comparative Research Report: Scala (`scalameta/metals` + `metals-vscode`)

**Date:** 2026-12-23  
**Ecosystem:** `scalameta/metals` (Scala LSP server) + `scalameta/metals-vscode` (VS Code extension)  
**Primary Telos Parallels:** Extension methods & implicit/trait-like dispatch, overloaded methods, virtual decoded stdlib/dependency documents, expression-type hover, granular inlay hint toggles & X-Ray mode, and polished VS Code client middleware.

---

## 1. Architecture, Incremental Pipeline & Best-Effort Compilation

- **Interactive Presentation Compiler vs. Background Build Server (BSP):**
  - `MetalsLanguageServer.scala` manages server lifecycle; `WorkspaceLspService.scala` dispatches per workspace folder to `MetalsLspService.scala` ([architecture.md](https://github.com/scalameta/metals/blob/main/architecture.md), [Getting Started](http://scalameta.org/metals/docs/contributors/getting-started/)).
  - Latency-sensitive interactive requests (completion, hover, signature help) run in-process via `Compilers.scala` -> `ScalaPresentationCompiler` (`InteractiveDriver` in Scala 3, bundled directly in the Scala 3 compiler since 3.3.5, [Metals v1.3.0 Thallium](http://scalameta.org/metals/blog/2024/04/15/thalium/)).
  - Heavy compilation & full workspace diagnostics run out-of-process over BSP (`BspConnector.scala`, `BuildServerConnection.scala`).
- **Fast Approximate Indexing (`Mtags`) & Best-Effort Mode:**
  - `ScalaToplevelMtags` / `JavaToplevelMtags` use lightweight tokenizers/parsers that skip method bodies to build low-memory SemanticDB indices for 3rd-party dependencies, uncompiled files, and broken buffers.
  - `InteractiveSemanticdbs` computes SemanticDB on the fly via the presentation compiler whenever disk-persisted `FileSystemsSemanticdbs` misses ([architecture.md](https://github.com/scalameta/metals/blob/main/architecture.md)).
  - **`metals.enableBestEffort: true`** (Scala 3): keeps semantic features and partial typechecking alive on uncompilable buffers instead of bailing out on the first upstream compile error ([Metals User Configuration](http://scalameta.org/metals/docs/editors/user-configuration/)).

---

## 2. Dot-Autocomplete, Extension/Trait Dispatch & Noise Suppression

- **Member Filtering & Relaxed Fuzzy Matching (`CompletionProvider.scala`):**
  - Uses `CompletionFuzzy.matchesSubCharacters` for type members (dot completion) vs `CompletionFuzzy.matches` for lexical completion ([metals-feature-requests#110](https://github.com/scalameta/metals-feature-requests/issues/110)).
  - **Relaxed fuzzy matching (Metals v1.6.1 Osmium, Jul 31, 2025):** Fixed overly strict first-letter case matching so typing lowercase prefixes smoothly matches camelCase/PascalCase members ([Metals v1.6.1 Osmium](http://scalameta.org/metals/blog/2025/07/31/osmium/)).
- **`isUninterestingSymbolOwner` & `excludedPackages` with Opt-Out Syntax:**
  - Explicitly filters noisy universal extension methods (e.g., `ArrowAssoc`, `Ensuring`) that otherwise pollute every `.` completion popup — directly applicable to Telos for universal `Object`/`Any` methods and operator selectors.
  - Default `excludedPackages` list filters noisy internal namespaces (`META-INF`, `jdk`, `sun`, `oracle`, `com.sun`, `com.sourcegraph.shaded`, etc.) and supports `--<pkg>` opt-out syntax so users can re-enable a single excluded package without rewriting the whole list ([Metals User Configuration](http://scalameta.org/metals/docs/editors/user-configuration/)).
- **`isNotLocalForwardReference` & Multi-Stage Comparator:**
  - Excludes local variables declared *after* the cursor (unless parameters).
  - Multi-stage ranking: `CompletionPosition#compare` (`isPrioritized`) -> `ArgCompletion#compare` -> `compareLocalSymbol` (preferring closer preceding declarations) -> `IdentifierComparator`.
  - Position-aware completions: `MatchCaseCompletions.scala` (including exhaustive matches for union types, [Metals v1.3.0 Thallium](http://scalameta.org/metals/blog/2024/04/15/thalium/)), implicit class completions, and `Keywords.scala` injection.
- **Chained Completion & Parameter Hints Commands:**
  - `metals-vscode/src/extension.ts` sets `initializationOptions.compilerOptions` with `completionCommand: "editor.action.triggerSuggest"` and `parameterHintsCommand: "editor.action.triggerParameterHints"` so accepting a completion chains smoothly into nested suggestions or signature help ([metals-vscode/src/extension.ts](https://github.com/scalameta/metals-vscode/blob/main/src/extension.ts)).

---

## 3. Go-to-Definition, Implementations & Virtual/Stdlib Sources

- **Multi-Scheme Virtual Documents (`metals-vscode/src/extension.ts`):**
  - Registers `MetalsFileProvider` as a `TextDocumentContentProvider` for both `metalsDecode` and `jar` schemes, and advertises `initializationOptions.isVirtualDocumentSupported: true` so the server knows it can emit virtual URIs ([metals-vscode/src/extension.ts](https://github.com/scalameta/metals-vscode/blob/main/src/extension.ts)).
  - Supports decoded read-only views (`cfr`, `javap`, `semanticdb-compact`, `tasty-decoded`) and build-target inspection via `metalsDecode:file:///{workspace}/{target}.metals-buildtarget`.
  - Optional readonly `JarFileSystemProvider` mounted at `jar-fs` with symmetric `uriConverters` (`translateJarFsToJar` / `translateJarToJarFs`), plus `CodeLensProvider` registered across `file`, `jar`, and `jar-fs`.
- **Dependency Go-to-Implementations & Search:**
  - Metals v1.3.0 added go-to implementations across dependency sources ([Metals v1.3.0 Thallium](http://scalameta.org/metals/blog/2024/04/15/thalium/)).
  - Custom `metals.symbol-search` works around VS Code built-in workspace-symbol limitations (`vscode#98125`), and `metals.find-text-in-dependency-jars` enables full-text search across stdlib/dependency sources.

---

## 4. Hover, Expression-Type Inspection & Trusted Markdown

- **Expression-Type Hover via Selection Middleware (`metals-vscode/src/extension.ts`):**
  - `middleware.provideHover = hoverLinksMiddlewareHook` sends a custom `ext.hover` request carrying `range: editor.selection` whenever the hovered position falls inside the user's active selection!
  - Highlighting *any* subexpression (e.g., `items.filter(...).map(...)`) and hovering shows the exact inferred type of that subexpression — a huge ergonomic win for Telos pipelines and typed-route expressions.
- **Trusted Markdown:** Configures `markdown: { isTrusted: true }` in `LanguageClientOptions` so hover popovers can embed clickable command URIs.

---

## 5. Signature Help, 9-Category Inlay Hints (incl. X-Ray Mode) & Semantic Tokens

- **Signature Help:** Advertises `signatureHelpProvider` with `triggerCharacters: ["(", "[", ","]` ([helix#10162](https://github.com/helix-editor/helix/issues/10162)).
- **Complete 9-Category Inlay Hint Surface (all default `false`, [Metals User Configuration](http://scalameta.org/metals/docs/editors/user-configuration/)):**
  1. `metals.inlayHints.inferredTypes.enable`
  2. `metals.inlayHints.namedParameters.enable`
  3. `metals.inlayHints.byNameParameters.enable`
  4. `metals.inlayHints.implicitArguments.enable`
  5. `metals.inlayHints.implicitConversions.enable`
  6. `metals.inlayHints.typeParameters.enable`
  7. `metals.inlayHints.hintsInPatternMatch.enable`
  8. `metals.inlayHints.hintsXRayMode.enable` — **X-Ray Mode** (introduced in [Metals v1.6.1 Osmium](http://scalameta.org/metals/blog/2025/07/31/osmium/)): displays intermediate types on multi-line fluent method chains (e.g., `List(1, 2, 3).map(x => x * 2)/* : List[Int]*/.map(x => x.toString)/*: List[String]*/...`).
  9. `metals.inlayHints.closingLabels.enable`
  - Each category is paired with a quick toggle command in `metals-vscode/src/extension.ts` (`metals.toggle-named-parameters`, `metals.toggle-x-ray-mode`, etc.).
- **Semantic Tokens:** Advertises the full 23 standard LSP semantic token types ([metals-zed#48](https://github.com/scalameta/metals-zed/issues/48)).

---

## 6. VS Code Extension Middleware, Workflow Ergonomics & Practitioner Traps

- **5-Rule Doc-Comment `onEnterRules` (`enableScaladocIndentation`):**
  1. `/** | */` -> `IndentAction.IndentOutdent` + `appendText: " * "`
  2. `/** ...|` -> `IndentAction.None` + `appendText: " * "`
  3. `* ...|` -> `appendText: "* "`
  4. `*/|` and `*-----*/|` -> `removeText: 1` (re-aligns closing delimiter)
  5. Blank-line guard (`beforeText: /^\s*$/`, `afterText: /[^\]\}\)]+/`) -> `IndentAction.None` ([metals-vscode/src/extension.ts](https://github.com/scalameta/metals-vscode/blob/main/src/extension.ts)).
- **Modern Editor Ergonomics:** `metals.enableIndentOnPaste`, `metals.scalafixLintEnabled`, and built-in AI-agent integration via `metals.startMcpServer` + `metals.mcpClient` ([Metals User Configuration](http://scalameta.org/metals/docs/editors/user-configuration/)).
- **Status Bar & Slow-Task Debouncing:**
  - Dedicated status bar items with `ThemeColor("statusBarItem.errorBackground")` / `"statusBarItem.warningBackground"`, tooltip, and clickable command.
  - `MetalsSlowTaskType` waits `waitTime = 2` seconds before popping a cancellable progress notification, canceling the timer immediately if the task finishes faster — preventing notification flicker.
- **Programmatic `files.watcherExclude`:** Adds `**/target/**`, `**/.bloop/**`, and `**/.metals/**` to `files.watcherExclude` because `configurationDefaults` in `package.json` is limited to language-scoped settings.
- **Stale Diagnostics Trap ([Metals #4652](https://github.com/scalameta/metals/issues/4652)):** Always emit an explicit empty `publishDiagnostics` (`diagnostics: []`) when a file's errors clear so concurrent compiles never leave stale squiggles stuck.

---

## 7. Concrete Telos Design Blueprint & Verification Tests

| Pattern Adopted | Target Telos Crate / File | Concrete Implementation Spec | Verification Test |
|---|---|---|---|
| `isUninterestingSymbolOwner` + `excludedPackages` | `telos-lsp/src/completion.rs`, `config.rs` | Demote universal `Object`/`Any` methods into tier `6_` on `.` completion; support `telos.completion.excludedModules` with `--<module>` opt-out syntax. | `dot_completion_demotes_universal_object_methods` |
| Expression-type hover (`editor.selection`) | `tools/telos-vscode/src/extension.ts`, `telos-lsp/src/hover.rs` | Add `middleware.provideHover` forwarding active selection range to `telos/hoverRange` so highlighting any subexpression shows its exact inferred `TypeId`. | `hover_range_returns_subexpression_type` |
| X-Ray chaining hints + toggle commands | `telos-lsp/src/inlay_hints.rs`, `tools/telos-vscode/package.json` | Add `telos.inlayHints.{chainingXRay,routeArms,parameterNames,inferredTypes,patternMatch}.enable` + `telos.toggleXRayMode` / `telos.toggleRouteArmHints` commands. | `chaining_xray_hints_emit_per_line_chain_types` |
| 5-rule doc-comment `onEnterRules` + `watcherExclude` | `tools/telos-vscode/src/extension.ts`, `language-configuration.json` | Continue `/// `, `//! `, and `/* * */` cleanly on Enter; exclude `**/target/**` and `**/.telos/**` from file watchers. | `on_enter_rules_continue_telosdoc_comments` |
| 2 s slow-task debounce + explicit empty diagnostics | `tools/telos-vscode/src/extension.ts`, `telos-lsp/src/diagnostics.rs` | Debounce spinner by 150 ms and slow-task toast by 2 s; always publish `diagnostics: []` when a buffer's errors clear. | `clearing_last_error_publishes_empty_diagnostics` |
