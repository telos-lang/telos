# Comparative Research Report: Swift (`sourcekit-lsp` + `vscode-swift`)

**Date:** 2026-12-23  
**Ecosystem:** `swiftlang/sourcekit-lsp` (Swift LSP server) + `swiftlang/vscode-swift` (VS Code extension)  
**Primary Telos Parallels:** Labeled-argument message sends (`foo(_ x: Int, to: String)`), selector overloads, protocol/trait conformances (`extension Bool: Protocol`), generated virtual stdlib interfaces, DocC documentation, and Swift Testing integration.

---

## 1. Architecture, Concurrency, Cancellation & Indexing

### 1.1 Core Stack & Build Abstraction
- `sourcekit-lsp` coordinates `sourcekitd` (Swift compiler IDE/semantic engine), `clangd` (C/C++/ObjC), and `IndexStoreDB` for cross-file/cross-module queries (`goto_definition`, `references`, workspace symbols), driven by a build-system abstraction (`BuildServerProtocol` > `SwiftPM` > `compile_commands.json`) ([sourcekit-lsp](https://github.com/swiftlang/sourcekit-lsp), [Configuration File.md](https://github.com/swiftlang/sourcekit-lsp/blob/main/Documentation/Configuration%20File.md)).
- Message routing uses `QueueBasedMessageHandler` + `LocalConnection` inside `LanguageServerProtocolExtensions` (targeted for extraction into `swift-tools-protocols`, July 2025) ([Swift Forums #81025](https://forums.swift.org/t/rfc-split-up-sourcekit-lsp-s-swiftpm-support/81025)).

### 1.2 Actor Reentrancy, Cancellation & Telemetry
- **Reentrant `SemanticIndexManager` Actor (Alex Hoppen, Aug 2025):** `SemanticIndexManager` is implemented as a Swift `actor` that is **reentrant across `await` points**: while awaiting a slow BSP `buildTarget/prepare`, the actor remains free to service incoming interactive methods instead of blocking the whole server ([Swift Forums #81673](https://forums.swift.org/t/any-advice-for-a-sourcekit-lsp-bottleneck-using-the-build-server-protocol/81673)).
- **Signpost Tracing & Cancellation Stress Testing:** Performance profiling uses macOS signpost tracing (`log stream --predicate 'subsystem CONTAINS "sourcekit-lsp"' --signpost`), paired with dedicated cancellation stress tests (`PR #1678`) ([Swift Package Index](https://swiftpackageindex.com/swiftlang/sourcekit-lsp)).

### 1.3 Background Indexing & Critical On-Disk Trade-Off
- Configured via `backgroundIndexing` and `backgroundPreparationMode` (`"build"` | `"noLazy"` | `"enabled"`).
- **Confirmed May 2026 Trade-Off ([Swift Forums #86671](https://forums.swift.org/t/question-on-background-indexing/86671)):** `IndexStoreDB` only indexes **on-disk contents** (`didSave` + `didChangeWatchedFiles`). Unsaved editor buffers do *not* update cross-file `references`. `workspace/synchronize` lets clients block until indexing catches up, but VS Code deliberately accepts stale index data to avoid multi-second UI freezes.
- *Telos Advantage:* Telos's `SemanticWorkspaceSession` already overlays live unsaved buffers directly into `WorkspaceModuleSession` — preserve this invariant so unsaved cross-file navigation and references stay live.

### 1.4 Scale & Lifecycle Traps Observed in 2026
- Exhaustive mtime polling in `scheduleBuildGraphGenerationAndBackgroundIndexAllFiles` caused an ~8-minute startup bottleneck on huge workspaces ([Issue #2455](https://github.com/swiftlang/sourcekit-lsp/issues/2455)).
- `sourcekit-lsp` 6.4.2 on WSL2 exhibited ~2-core idle spin (`DispatchWorker` `do_epoll_wait`) and shutdown timeouts ([Issue #2893](https://github.com/swiftlang/sourcekit-lsp/issues/2893)).

---

## 2. Message-Send / Labeled-Argument Autocomplete & Wire Formats

### 2.1 Real LSP Wire Format for Labeled-Argument Snippets & `sortText`
- **Labeled-argument snippet wire format ([eglot#341](https://github.com/joaotavora/eglot/issues/341)):**
  ```json
  {
    "label": "readLine(strippingNewline:)",
    "filterText": "readLine(strippingNewline:)",
    "insertText": "readLine(strippingNewline: ${1:Bool})",
    "insertTextFormat": 2,
    "kind": 3
  }
  ```
  - Notice how `label` and `filterText` carry the full selector shape (`readLine(strippingNewline:)`) while `insertText` supplies LSP snippet tab-stops (`${1:Bool}`) for each argument.
  - Full argument placeholders (`move(to: <#Int#>, duration: <#Float#>)`) are ergonomic in VS Code when snippet tab-stops work, but painful in editors lacking snippet support ([Swift Forums #56649](https://forums.swift.org/t/additions-to-codecompletion/56649)) — always gate snippet insertion on client `snippetSupport`.
- **`sortText` score encoding (Aug 2026):** `sourcekit-lsp` encodes `sourcekitd`'s internal `key.semantic_score` + `key.text_match_score` directly into lexicographic `sortText` values such as `"sortText": "4985.26681591-struct"`, relying on client-side sorting per the LSP spec ([Swift Forums #89266](https://forums.swift.org/t/errors-when-using-sourcekit-lsp-with-kate-editor/89266), [Swift Forums #82756](https://forums.swift.org/t/code-suggestions-are-not-as-good-as-they-used-to-be/82756)).
- **`isIncomplete: true` for dot-member shorthand:** Returning `CompletionList { isIncomplete: true }` stops VS Code from client-side resequencing server-ranked items like `.min` ([vscode#79516](https://github.com/microsoft/vscode/issues/79516)).

### 2.2 Lazy Full Documentation via Round-Trippable Symbol IDs (GSoC 2025)
- Historically, `sourcekit-lsp` only returned a brief first-paragraph summary during completion because computing full docs for every candidate was too slow and memory-heavy ([Swift Forums #78224](https://forums.swift.org/t/gsoc-2025-improvement-of-code-completion-documentation-in-sourcekit-lsp/78224), [Swift Forums #81976](https://forums.swift.org/t/gsoc-2025-improve-the-display-of-documentation-during-code-completion-in-sourcekit-lsp/81976)).
- **Solution (`swift#82464` + `sourcekit-lsp#2207`):** Made declarations round-trippable from their canonical USR (`demangle USR -> decl context + name -> lookup -> full doc comment`) for lazy resolution on `completionItem/resolve`.
- **Edge case caught:** Compatibility type aliases collided with underlying declarations on identical USRs — fixed by mangling compatibility aliases with their Swift-exposed name. *For Telos:* Keep `SemanticTargetId` distinct for `TypeAlias` vs target `Declaration`.

### 2.3 Automatic Completion -> SignatureHelp Handoff (`vscode-swift#1802`)
- Accepting a function-like completion item automatically triggers `textDocument/signatureHelp` (`editor.action.triggerParameterHints`) so users immediately see labeled-parameter guidance without pressing `Ctrl+Shift+Space` ([Swift Forums #81976](https://forums.swift.org/t/gsoc-2025-improve-the-display-of-documentation-during-code-completion-in-sourcekit-lsp/81976)).

---

## 3. Go-to-Definition, Shared `cursorInfo` & Virtual/Generated Interfaces

### 3.1 Shared `cursorInfo` Infrastructure & Overload Navigation Edge Cases
- `sourcekit-lsp` shares a unified `cursorInfo` pipeline across navigation (definition, declaration, type definition) and refactoring (2026 PRs including `#2627` move-members-to-extension) ([sourcekit-lsp PRs](https://github.com/swiftlang/sourcekit-lsp/pulls)).
- **Known overload navigation edge case:** Overloaded calls with defaulted parameters and trailing closures can mis-resolve target declarations if argument labels and trailing-closure desugaring aren't checked together ([merl#1052](https://github.com/Maksim-Burtsev/merl/issues/1052)) — directly relevant to Telos's labeled-selector overloads and trailing block/lambda arguments.

### 3.2 Virtual Document Protocol (`sourcekit-lsp://`, GSoC 2024)
- Renamed from "Swift Interface" to **Generated Interface** (`#878`, `#1460`) to distinguish IDE-synthesized interfaces from `.swiftinterface` files.
- URI schema: `sourcekit-lsp://<document-type>/<display-name>?<parameters>` (e.g., `sourcekit-lsp://generated-swift-interface/...` and `sourcekit-lsp://swift-macro-expansion/...?...&parent=<uri>`) ([Swift Forums #74163](https://forums.swift.org/t/gsoc-2024-expansion-of-swift-macros-in-visual-studio-code-detailed-post-lokesh-t-r-alex-hoppen-adam-fowler/74163), [LSP Extensions.md](https://github.com/swiftlang/sourcekit-lsp/blob/main/Contributor%20Documentation/LSP%20Extensions.md)).
- Custom requests: `workspace/getReferenceDocument` (planned migration to LSP 3.18 `workspace/textDocumentContent`) and `workspace/peekDocuments` (triggers `editor.action.peekLocations` in VS Code).
- **Full Semantic Features *Inside* Virtual Documents:** Passing `parent=` lets `sourcekit-lsp` inherit the parent document's build/module context when hovering or jumping to definitions *inside* an opened virtual interface or macro expansion.
- **Critical Real-World Virtual URI Trap (`sourcekit-lsp#1636`, `vscode-swift#1026`):** VS Code re-encoded `sourcekit-lsp://` URIs differently on round-trip, silently breaking hover and go-to-definition inside virtual tabs until double percent-encoding and URI round-trip fixes landed! Non-VS Code fallback stitches virtual content into a temp file on disk and sends `window/showDocument`.
- Additional 2025–2026 pitfalls: empty `.swiftinterface` tabs (`#2693`) and wrong line 0 col 0 jumps (`#2792`) when interface text drifts from index offsets — directly validating Telos's `P1-11` rule (always serve `telos/sourceText` from active `SemanticSnapshot::presentation_sources`).

---

## 4. Hover & Server-Owned DocC Rendering

- `sourcekit-lsp` exposes `sourcekit/textDocument/doccDocumentation` for live side-by-side DocC previews ([LSP Extensions.md](https://github.com/swiftlang/sourcekit-lsp/blob/main/Contributor%20Documentation/LSP%20Extensions.md)).
- GSoC 2025 & 2026 moved DocC directive parsing, hover, semantic tokens, and go-to-definition directly into `sourcekit-lsp` rather than duplicating doc logic in `vscode-swift` ([Swift Forums #78539](https://forums.swift.org/t/gsoc-2025-docc-language-features-in-sourcekit-lsp/78539), [Swift Forums #85314](https://forums.swift.org/t/gsoc-2026-proposal-review-docc-language-features-in-sourcekit-lsp/85314)). *Matches Telos's architecture (`telos-doc` + `telos-semantic/src/documentation.rs`).*

---

## 5. Signature Help, Inlay Hints & Semantic Tokens

- **Shared Signature Builder (`swift#83646`, `swift#83378`, `sourcekit-lsp#2250` — GSoC 2025):**
  - Extracted `CodeCompletionStringBuilder` to share label & `[start, end]` `LabelOffsets` construction between completion items and `textDocument/signatureHelp` across **functions, subscripts, initializers, and enum cases with associated values** ([Swift Forums #81976](https://forums.swift.org/t/gsoc-2025-improve-the-display-of-documentation-during-code-completion-in-sourcekit-lsp/81976)).
  - Generalized archetype erasure (`swift#83652`) so calling returned closures / bare function types also gets signature help.
  - *Remaining gaps in Swift 2025 that Telos should beat from day one:* active parameter doc isolation (showing only the active `@param` doc) and dynamic `activeSignature` overload ranking as labeled arguments are typed.
- **Inlay Hints Flicker Warning (`Issue #2468`, 2026):** Slow inlay hint recomputation causes visible soft-wrap line jumping in VS Code because VS Code has **no client-side inlay-hint cache** ([Issue #2468](https://github.com/swiftlang/sourcekit-lsp/issues/2468)) — directly motivating Telos's server-side `ByteEditDelta` stale-hint remapping (`05-inlay-hints-and-semantic-tokens.md`).
- **Semantic Tokens:** Advertises `delta: true` and custom `mutable` modifier (for distinguishing `var` / `let mut`).

---

## 6. VS Code Extension Middleware & Critical 2026 Protocol Post-Mortem

- **`vscode-swift` Ergonomics & Contributions:**
  - Targets VS Code `^1.91.0` ([vscode-swift package.json](https://github.com/swift-server/vscode-swift/blob/main/package.json)); built-in `vscode.swift` contributes `semanticTokenScopes`, `configurationDefaults`, and `snippets` ([coder/code-server#5972](https://github.com/coder/code-server/issues/5972), [vscode#115818](https://github.com/microsoft/vscode/issues/115818)).
  - Middleware intercepts `documentSymbol` for UI outline, enriches CodeLens with icons/executable names, auto-triggers parameter hints after function completions (`#1802`), integrates Test Explorer (Swift Testing + XCTest, parallel & repeat runs), and uses `lldb-dap` for Swift >= 6.0 ([vscode-swift](https://github.com/swiftlang/vscode-swift), [RFC #77396](https://forums.swift.org/t/rfc-improvements-to-swift-debugging-in-vs-code/77396)).
  - Workaround (`vscode-swift#1019`): VS Code closes an existing peek editor instead of updating it if `peekLocations` is re-invoked at the exact same position.
- **Critical Sept 2026 Protocol Race Post-Mortem ([Swift Forums #89657](https://forums.swift.org/t/swift-6-4-vscode-syntax-highlighting-post-mortem/89657)):**
  - In Swift 6.4, `sourcekit-lsp` sent dynamic `client/registerCapability` (~700 ms into startup) **before** `initialize` finished (1.5–3.0 s on cold multi-root workspaces).
  - `vscode-languageclient` strictly waits for `InitializeResult` before hooking `RegistrationRequest.type`, so it returned `-32601 MethodNotFound` in 0 ms — **silently killing semantic tokens, completion, signature help, inlay hints, and folding ranges** while leaving hover and diagnostics working!
  - **Hard Rule for `telos-lsp`:** Never emit `client/registerCapability` (or any dynamic registration) before receiving the client's `initialized` notification.

---

## 7. Concrete Telos Design Blueprint & Verification Tests

| Pattern Adopted | Target Telos Crate / File | Concrete Implementation Spec | Verification Test |
|---|---|---|---|
| Shared `CodeCompletionStringBuilder` | `telos-lsp/src/format.rs` (new), `completion.rs`, `signature_help.rs`, `hover.rs` | Single canonical `format_callable_signature` returning label string + `[start, end]` `LabelOffsets` for functions, selectors, subscripts, initializers, and `data` variants. | `shared_signature_builder_offsets_match_labels` |
| Labeled-arg snippet wire format + `snippetSupport` gate | `telos-lsp/src/completion.rs` | Emit `filterText: "move(to:duration:)"`, `insertText: "move(to: ${1:Int}, duration: ${2:Float})"` (`InsertTextFormat::SNIPPET`) when `snippetSupport == true`; plain text otherwise. | `labeled_selector_snippet_respects_client_capability` |
| Auto-trigger `SignatureHelp` on accept | `telos-lsp/src/completion.rs` | Attach `command: "editor.action.triggerParameterHints"` on callable/selector completion items that insert `(...)`. | `callable_completion_attaches_trigger_parameter_hints` |
| Round-trippable `SemanticTargetId` in `completionItem/resolve` | `telos-lsp/src/completion.rs`, `telos-semantic` | Keep `TypeAlias` target IDs distinct from underlying `Declaration` IDs; lazily render full TelosDoc on `completionItem/resolve`. | `type_alias_resolve_does_not_collide_with_target` |
| Virtual URI round-trip & `presentation_sources` | `telos-lsp/src/handlers.rs`, `tools/telos-vscode/src/extension.ts` | Serve `telos/sourceText` exclusively from active `SemanticSnapshot::presentation_sources`; assert percent-encoded `telos://universe/...` round-trips cleanly. | `virtual_universe_uri_round_trip_and_nested_goto_def` |
| Strict `initialized` ordering | `telos-lsp/src/server.rs` | Never emit `client/registerCapability` before `initialized` notification arrives. | `no_dynamic_registration_before_initialized` |
