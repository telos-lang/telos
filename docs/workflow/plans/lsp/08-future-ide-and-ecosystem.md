# 08 — Future IDE Capabilities & Ecosystem Roadmap (M7+)

**Priority:** M7+ (Post-Core Flawless Baseline)  
**Scope:** Forward-looking LSP 3.17+ features, developer tooling, multi-editor distribution, and AI/agent-native semantic interfaces.

---

## 1. Advanced LSP 3.17+ Structural & Navigation Capabilities

Once M1–M6 establish a rock-solid, sub-50 ms core experience, `telos-lsp` can leverage the compiler's existing `SourceSemanticIndex`, `ReferenceIndex`, and `EffectiveRouteSet` to unlock tier-1 IDE features with minimal new semantic machinery:

### 1.1 Call Hierarchy (`textDocument/prepareCallHierarchy`, `callHierarchy/incomingCalls`, `outgoingCalls`)
- **Backing Data:** `ReferenceIndex` already tracks every `SemanticTargetId::Callable` occurrence with its enclosing `SourceOwner::Callable(caller)`!
- **Telos-Native Value:**
  - **Incoming calls** on a method or typed-route arm show every caller — distinguishing **statically resolved calls** vs **residual/dynamic route dispatches** that could enter that arm.
  - **Outgoing calls** trace through selector calls, getter/setter accesses, and trait dispatches.

### 1.2 Type Hierarchy (`textDocument/prepareTypeHierarchy`, `typeHierarchy/supertypes`, `subtypes`)
- **Backing Data:** Class inheritance graph, `trait` supertrait chains, and `impl Trait for Type` conformance table in `SemanticSnapshot`.
- **Telos-Native Value:** Inspect the full `class` superclass/subclass tree AND `trait` <-> conforming `impl` lattice from any type or trait declaration.

### 1.3 CodeLens (`textDocument/codeLens` & `codeLens/resolve`)
- **Run / Debug Test Lenses:** Emit `▶ Run Test` / `▶ Run All Tests` above `#[test]` functions and test suites (invoking `telos test --filter ...`).
- **Implementation & Route Arm Counts:** Optional muted lenses on `trait` definitions (`4 implementations`), `class` definitions (`12 references`), and multi-arm typed routes (`3 route arms — 2 static, 1 residual`) that open VS Code's peek view on click.

### 1.4 Pull Diagnostics (`textDocument/diagnostic` & `workspace/diagnostic`, LSP 3.17)
- Migrate from push-only `publishDiagnostics` to hybrid/pull diagnostics when `vscode-languageclient@9` is active:
  - Eliminates stale diagnostic flashes during rapid branch switches (`git checkout`).
  - Supports `resultId` unchanged responses (`UnchangedDocumentDiagnosticReport`) to avoid resending unchanged diagnostic payloads.
  - Supports `relatedDocuments` so editing a header/trait file automatically refreshes diagnostics in open dependent files.

---

## 2. Semantic Assist & Refactoring Engine (`textDocument/codeAction`)

Extend M3's diagnostic Quick Fixes (`PresentedDiagnostic.fixes`) into a full **Compiler-Backed Assist Engine** (matching `rust-analyzer` assists), strictly grounded in `SemanticSnapshot` so assists never generate invalid Telos syntax:

| Assist / Refactoring | Trigger Context | Behavior |
|---|---|---|
| **Fill Match Arms** | `match expr { }` (missing variants or non-exhaustive) | Generates all missing `Enum::Variant(...) => todo()` arms from the scrutinee's formal sum type. |
| **Generate Trait `impl` Stubs** | `impl SomeTrait for MyType { }` (missing requirements) | Inserts exact method, getter, setter, and associated-type skeletons from the trait definition with substituted `Self` / generic parameters. |
| **Add Explicit Type Annotation** | Any `let` binding or unannotated `fn`/method return | Materializes the exact `TypePresenter` type into source (e.g., `let x = ...` -> `let x: Result<Bool, String> = ...`). |
| **Toggle Label Punning** | `foo(name: name)` <-> `foo(_: name)` | Converts cleanly between explicit labeled arguments and Telos label punning. |
| **Extract Variable / Extract Function** | Selected expression or statement block | Computes free variables, their formal types, and mutability from `SourceScopeIndex` + `FormalFact` to synthesize a valid `let` or `fn` with exact parameter/return types. |
| **Auto-Import & Organize Imports** | Unresolved symbol or `source.organizeImports` | Inserts/merges `from .mod import Symbol` (including selector-arity syntax `fn(_, label:_)`) and sorts/deduplicates import groups. |
| **Route Arm Reorder / Disambiguate** | Overlapping or shadowed typed-route arms | Offers targeted rewrites or type-refinement suggestions from `EffectiveRouteSet` overlap diagnostics. |

---

## 3. Formatting, Testing & Debugging Integration

### 3.1 Formatting (`textDocument/formatting`, `rangeFormatting`, `onTypeFormatting`)
- Wire a canonical `telos-fmt` formatter crate directly into `telos-lsp` (in-process, zero subprocess spawn overhead) so `Format Document` (`Shift+Alt+F`), `Format Selection`, and `editor.formatOnSave` work out of the box with minimal `TextEdit` diffs.

### 3.2 VS Code Testing API (`vscode.tests.createTestController`)
- Discover `#[test]` items via LSP (`telos/workspaceTests` or `documentSymbol` + attributes) and populate VS Code's native **Test Explorer** sidebar with gutter play icons, inline failure diffs, and click-to-jump stack traces — backed by `telos test --format json`.

### 3.3 Debug Adapter Protocol (DAP)
- Once the Telos runtime/VM exposes breakpoint, stepping, and frame-inspection hooks, ship a thin DAP adapter (`telos debug --dap` or bundled in `telos-vscode`) supporting:
  - Breakpoints & conditional breakpoints in `.telos` and `telos://universe/...` files.
  - Variable inspection formatted with `TypePresenter` (showing `data` components, `Option`/`Result` payloads, and `List`/`Map` previews).
  - Seamless `"Debug File"` / `"Debug Test"` launch configurations.

---

## 4. Multi-Editor & Distribution Ecosystem

Because all semantic intelligence lives in the single Rust `telos-lsp` binary (zero VS Code-specific semantic logic), supporting every major editor requires only thin client wrappers:

1. **Automated Multi-Platform Release Artifacts:**
   - CI builds precompiled `telos-lsp` binaries for `darwin-arm64`, `darwin-x64`, `linux-x64`, `linux-arm64`, and `win32-x64`.
   - Ship platform-specific VSIXs (`vsce package --target ...`) to both the **VS Code Marketplace** and **Open VSX** (Cursor, Windsurf, VSCodium, Gitpod).
2. **First-Class Non-VS Code Editor Integrations:**
   - **Neovim (`nvim-lspconfig`):** Upstream `telos_lsp` config + `telos://` `BufReadCmd` handler for Universe virtual sources + Tree-sitter grammar (`tree-sitter-telos`).
   - **Zed:** Native Zed extension (`telos` language + `telos-lsp` adapter + Tree-sitter queries).
   - **Helix & Sublime Text (`LSP`):** Official `languages.toml` / `LSP-telos` snippets referencing `telos-lsp`.
3. **Web Playground / Browser LSP (WASM):**
   - Long-term: compile `telos-semantic` + `telos-lsp` core to `wasm32` (using a pure-in-memory `WorkspaceModuleSession`) to power an interactive Telos web playground with live hover, completion, inlay hints, and typed-route inspection right in the browser.

---

## 5. AI & Agent-Native Semantic Interfaces

Modern editors and coding agents benefit dramatically when an LSP exposes structured, token-efficient semantic queries alongside human-facing Markdown:

- **`telos/symbolSummary`:** Compact JSON summary of a module or declaration (exports, signatures, conformances, typed-route tables, TelosDoc summaries) so coding agents can inspect APIs without grepping raw files.
- **`telos/routeTable`:** Returns the certified `EffectiveRouteSet` (arm order, discriminating slots, specificity proof, static vs residual status) for any selector — consumable by both a future VS Code **"Route Inspector" TreeView** and automated tooling.
- **`telos/serverStats`:** Structured JSON snapshot of `PerfCounters` + `SourceIndexUpdateStats` + warm-edit latency percentiles for continuous telemetry and local performance debugging.
- **MCP Bridge (Optional):** A thin read-only Model Context Protocol wrapper over the same `SemanticWorkspaceSession` queries (`diagnostics`, `definition`, `references`, `hover`, `routeTable`) so external AI assistants get compiler-verified Telos facts instead of regex approximations.
