# Telos LSP & IDE Architecture

**Last Updated:** 2026-12-23 (Phase 2 — Cross-Language Synthesis, Four-Tier Request SLAs, and Formal Safety Contracts)

---

## 1. System Topology

```
VS Code Extension (tools/telos-vscode)  [and any standard LSP 3.17 client: Neovim, Helix, Zed]
  ├── LanguageClient (stdio JSON-RPC, LSP 3.17, UTF-16 positionEncoding)
  ├── Virtual Document Provider (telos://universe/... -> telos/sourceText)
  ├── Analysis Status Bar (telos/analysisStatus, monotonic session/sequence reducer)
  ├── TextMate Grammar + Language Config (instant lexical fallback + /// onEnterRules)
  └── CLI Runner (telos.runFile -> `telos dev run`, intentionally decoupled from LSP)
          │
          ▼
telos-lsp (tower-lsp async transport + single analyzer worker)
  ├── DocumentStore (incremental open buffers, SourceRevision, shared-Arc LineIndex, edit deltas)
  ├── RequestContext (pins open doc + immutable Arc<SemanticSnapshot> + Exact/Stale/Missing)
  ├── AnalysisService (telos-lsp-analyzer worker, epoch cancellation, publication_notify, ScanBudget)
  ├── Protocol Caches (semanticTokens keyed by (revision, generation); bounded Arc::ptr_eq LineIndex)
  └── Tiered Protocol Handlers (Tier 0 transport -> Tier 1 syntactic -> Tier 2 warm semantic -> Tier 3 workspace)
          │
          ▼
telos-semantic (compiler-owned immutable SemanticSnapshot — single source of semantic truth)
  ├── SemanticWorkspaceSession (incremental query DB + cancellation + early cutoff)
  ├── SourceSemanticIndex (ModuleSourceIndex w/ O(1) site lookup, OccurrenceIndex, ReferenceIndex, WorkspaceSymbolIndex)
  ├── ModuleRoutes (DeclaredRouteSet, EffectiveRouteSet, RouteArm, RouteApplication::{Static, Residual})
  ├── DocumentationIndex (TelosDoc summary, body_markdown, directives, examples, resolved references, doc diagnostics)
  ├── DiagnosticPresenter (PresentedDiagnostic w/ causal explanation trace, guidance, role labels, DiagnosticFix)
  └── EditorQueryFacade (type_hints, completions, hover facts, route/signature candidates, zero TypeStore::clone)
```

---

## 2. Non-Negotiable Architectural Invariants

1. **Compiler-Owned Semantics (Zero Dual-Truth):** `telos-lsp` never invents types, dispatch rules, overload selection, or name resolution. All semantic authority lives in `telos-semantic` (`SemanticSnapshot`, `SourceSemanticIndex`, `ModuleRoutes`, `DocumentationIndex`, `DiagnosticPresenter`, `EditorQueryFacade`). The LSP owns only protocol framing, UTF-16 conversion, presentation formatting, and bounded recovery heuristics (such as incomplete-dot blanking fed back into `telos-ast`).
2. **In-Tree Compiler/LSP Lockstep:** `telos-lsp` compiles directly against `telos-semantic`, `telos-modules`, and `telos-ast` in the same workspace. We never maintain a separate shadow parser or shadow typechecker (avoiding the compiler-vs-LSP drift seen when external servers lag behind compiler changes).
3. **Immutable Snapshot Reads:** Every LSP read request pins an `Arc<SemanticSnapshot>` via `RequestContext` without holding any write lock on the analyzer worker. Edits cancel in-flight worker batches cleanly and publish a new immutable snapshot atomically through `SemanticPublication`.
4. **Honesty Under Load (Never Lie to Beat a Deadline):** If exact facts are unavailable, the server never fabricates a substitute type or silently records a timeout as a "fast empty" metric. Ordinary type labels carry **no epistemic decoration** (`≈`, `Confidence:`, `"Observed type"` are forbidden per `telos-lsp/src/presentation.rs`).
5. **Non-Blocking Transport Thread:** The Tokio LSP handler thread never runs heavy parsing, recovery re-parsing, full-workspace scans, or `TypeStore` clones. All heavy work belongs on the analyzer worker or precomputed O(1)/O(log N) indices inside `SemanticSnapshot`.
6. **Proof & Soundness Preservation:** Every incremental optimization must preserve bit-for-bit fresh-session equivalence on types, diagnostics, source sites, and route selections (`LSPX002` rule).

---

## 3. Four-Tier Request SLA Architecture

Drawing from `gopls` (syntactic vs semantic separation), `clangd` (`TUScheduler` preamble vs AST reads), and `rust-analyzer` (`ide` layering), every LSP method is assigned to an explicit latency and freshness tier:

| Tier | Latency Target | Authority | Methods | Staleness / Cancellation Policy |
|---|---|---|---|---|
| **Tier 0 — Transport & Buffer** | **< 2 ms** | Open buffer + incremental `LineIndex` | `didOpen`, `didChange`, `didClose`, `didChangeConfiguration`, `didChangeWatchedFiles` | Applies incremental UTF-16 edits, bumps `SourceRevision`, records edit delta, cancels in-flight worker epoch, enqueues dirty module. Zero synchronous recovery parsing. |
| **Tier 1 — Syntactic / Structural** | **< 5 ms** | Latest parsed AST / lexer | `documentSymbol`, `foldingRange`, `selectionRange`, lexical fallback `semanticTokens/range` | Never waits for semantic snapshot; always responsive even mid-edit or on cold startup. |
| **Tier 2 — Interactive Warm Semantic** | **< 10–50 ms** | Pinned `Arc<SemanticSnapshot>` (O(1)/O(log N) lookups) | `completion` (< 20 ms), `completionItem/resolve` (< 10 ms), `signatureHelp` (< 15 ms), `hover` (< 10 ms), `inlayHint` (< 5 ms), `gotoDefinition` (< 10 ms), `typeDefinition` (< 10 ms), `documentHighlight` (< 5 ms), `codeAction` (< 10 ms), `semanticTokens/full/delta` (< 10 ms) | `completion` (250 ms cap) and `signatureHelp` (150 ms cap) wait briefly for `Exact` source with prior-snapshot receiver fallback. `inlayHint` remaps prior exact hints across unchanged lines (zero blank-frame flicker). `hover`/`gotoDefinition` are strictly non-blocking. |
| **Tier 3 — Cross-Workspace & Background** | **Async / preemptible** | Full workspace `ReferenceIndex` / `WorkspaceSymbolIndex` / `WorkspaceScanState` | `references`, `rename`, `prepareRename`, `implementation`, `workspace/symbol`, background workspace scan, non-active-file deep diagnostics | Yieldable via `ScanBudget`; active open document edits always preempt background scanning and non-active diagnostics. |

---

## 4. Comparative Cross-Language Research & Pattern-to-Telos Mapping

Each major design decision in this plan is grounded in proven patterns from production language servers:

| Reference Server | Proven Pattern | Concrete Telos Application |
|---|---|---|
| **`rust-analyzer`** (Rust) | **Salsa early cutoff:** body-only edits keep item-tree/signature fingerprints unchanged, preventing sibling & downstream recomputation. **Clickable `InlayHintLabelPart`** with `location`. **Unwind cancellation** + per-handler **`catch_unwind`** isolation. **Internal debug views** (`syntaxTree`, `viewItemTree`). | Aligns with `LSPX002` baseline-signature & body-invalidation early cutoff (`06`); upgrade inlay hints to clickable `InlayHintLabelPart` (`05`); add panic isolation on request handlers; add `telos/serverStats` & future route/proof inspection (`07`, `08`). |
| **`SourceKit-LSP`** (Swift) | **Labeled-argument `SignatureHelp`** with UTF-16 `LabelOffsets` and label-to-parameter matching. **Labeled-argument completion** inside calls. **DocC Markdown** rendering with clickable symbol links. **Lazy `completionItem/resolve`**. **Virtual generated interfaces** (`getReferenceDocument`). | Directly shapes Telos's labeled-selector `SignatureHelp` (`03`), labeled-arg completion + `completionItem/resolve` (`02`), TelosDoc `body_markdown` + clickable `@see`/`@raises` (`04`), and `telos://universe/...` + future `telos://generated/...` (`01`, `08`). |
| **`gopls`** (Go) | **`Cache` / `Session` / `View` separation**. **Immediate active-file diagnostics vs delayed workspace diagnostics** (`diagnosticsDelay`). **Syntactic-first outline/folding**. **`workspace/executeCommand` continuations** for complex code actions. **Single-request CLI subcommands** for debugging. | Keep Universe/disk cache distinct from open overlays (`DocumentStore`); publish active-file hints/diagnostics before slow cross-module passes (`06`); serve `documentSymbol`/`foldingRange` from AST (`01`); wire `PresentedDiagnostic.fixes` to `codeAction` (`04`). |
| **`clangd`** (C++) | **`TUScheduler` & `PreambleConsistency`:** keep frozen headers/preambles resident across edits; **implicit cancellation (`ASTActionInvalidation`)** of client-generated requests superseded by newer edits; **skip intermediate versions** under typing bursts so only the latest version builds. | Keep `ProjectIdentity::Universe` permanently frozen (0 ms re-validation on edits); coalesce typing bursts and cancel superseded batches cleanly (`analysis_service.rs`); avoid redundant `workspace/inlayHint/refresh` when hint fingerprints are unchanged (`05`, `06`). |
| **`pyright` / `basedpyright`** (Python) | **`openFilesOnly` vs `workspace` diagnostic mode**. **Flow-narrowing hover** showing narrowed types inside guards. **Open-source LSP parity** (inlay hints, semantic tokens, docstrings work in every LSP editor, not just VS Code). **Baseline mode** for incremental adoption. | Maps cleanly to Telos's `AnalysisMode::{Local, Workspace}`; surface flow-narrowed binding types in hover (`04`, `08`); keep all core intelligence in standard LSP 3.17 so Neovim/Helix/Zed get full parity (`08`). |
| **`tsserver` / `tsgo`** (TypeScript) | **Multi-overload `SignatureHelp`** returning all overloads with `activeSignature` tracking the best match for typed arguments. **Hover showing resolved overload + `(+N overloads)`**. **Tiered `sortText` + `CompletionItemLabelDetails`**. **Dedicated IPC/API layer (`tsgo --api`)** alongside `--lsp`. | Directly models Telos's multi-arm `EffectiveRouteSet` and selector overloads in `SignatureHelp` and hover (`03`), tiered completion ranking (`02`), and future shared semantic query API for CLI/AI tooling (`08`). |
| **`hls` / `ghcide`** (Haskell) | **Persistent cross-restart index (`hiedb`)**. **Auto-extend imports** on out-of-scope completion. **ADT exhaustiveness & type-hole code actions**. **Type lenses** for top-level bindings. | Aligns with Telos's canonical `.telosc` evidence persistence (`telos-semantic/src/incremental/policy.rs`); inspires auto-import quick fixes and missing `match`-arm code actions (`04`). |
| **`zls` (Zig) & `expert` (Elixir)** | **Minimal-allocation `TextDocumentSyncKind::INCREMENTAL`** buffer updates. **Self-contained binary distribution** (`expert`). **Cautionary lesson (Zig 0.17 / ZLS):** out-of-tree LSPs break whenever compiler/build internals shift. | Validates Telos's in-tree `telos-lsp` + `telos-semantic` architecture; motivates switching `DocumentStore` to `TextDocumentSyncKind::INCREMENTAL` (`06`) and shipping self-contained `telos-lsp` binaries (`07`). |

---

## 5. Formal Cancellation, Isolation & Memory-Safety Contracts

### A. Cancellation & Freshness Discipline
- Every `didChange` increments the document's `SourceRevision` and the service's monotonic epoch, immediately signaling the active worker cancellation token.
- Completed batches whose epoch was superseded are discarded before entering `SemanticPublication` (`stale_batches_discarded` counter).
- **Cache-Key Soundness Invariant:** Any cache derived from semantic analysis (e.g., `Backend::semantic_tokens`) **must** include both `(SourceRevision, Option<SemanticGeneration>)` in its key — never `SourceRevision` alone (fixes `P0-7`).

### B. Memory-Bound Contract
- `LineIndex` stores `Arc<str>` (shared with `DocumentStore` or `SemanticSnapshot.sources`), never an owned `String` duplicate (`P0-10`).
- Cross-request `LineIndex` caching is bounded to **at most 1 entry per module**, storing `(Arc<str>, Arc<LineIndex>)` and validated via `Arc::ptr_eq` (zero unbounded growth, zero ABA pointer-reuse hazard).
- `CanonicalParityHarness` remains disabled (`None`) in production and strictly bounded (`MAX_SAMPLES = 64`) in tests.
- `PerfCounters` uses lock-free `AtomicU64` counters with zero heap allocations on hot paths.

### C. Panic & Failure Isolation
- Wrap synchronous query entry points invoked by LSP handlers in a panic boundary (`catch_unwind` with `AssertUnwindSafe` over immutable `&SemanticSnapshot`) that logs the panic via `window/logMessage` (`MessageType::ERROR`) and returns an LSP `InternalError` instead of crashing the language server process.

### D. Explicit Non-Goals
- **No speculative LSP-side type inference:** The LSP never guesses types when `telos-semantic` has not certified them.
- **No epistemic decoration on ordinary labels:** Never add `≈`, `Confidence:`, or `"Observed type"` to inlay hints or standard hover (`telos-lsp/src/presentation.rs`).
- **No premature multi-worker semantic parallelism:** Per `LSPX002`, do not parallelize `SemanticWorkspaceSession` checking across threads until release traces establish independent work, deterministic merge order, and cancellation safety.
- **No VS Code-only semantic lock-in:** Custom protocol extensions (`telos/sourceText`, `telos/analysisStatus`, `telos/serverStats`) remain strictly additive; all core editing features speak standard LSP 3.17.

---

## 6. Target Latency & Quality Budgets

| Interaction | Current Baseline | Target Budget | Tracking Spec |
|---|---|---|---|
| `didChange` handler return (Tier 0) | Sync full parse + recovery parse | **< 2 ms** | `06-performance-and-incremental.md` |
| `documentSymbol` / `foldingRange` (Tier 1) | Unimplemented | **< 5 ms** | `01-correctness-and-navigation.md` |
| Warm-edit inlay hint update — 1 method (Tier 2) | 142 ms median (148 ms p95) | **<= 50 ms median** (<= 100 ms p95) | `06` + `LSPX002` |
| Warm-edit inlay hint update — 64 siblings (Tier 2) | 168 ms median (196 ms p95) | **<= 60 ms median** | `06` + `LSPX002` |
| Warm-edit inlay hint update — Semver pkg (Tier 2) | 251 ms median (345 ms p95) | **<= 100 ms median** | `06` + `LSPX002` |
| Dot / `::` completion (Tier 2) | ~15–40 ms (clones `TypeStore`) | **< 20 ms p95** | `02` + `06` |
| Hover popover (Tier 2) | O(N) site scan | **< 10 ms p95** | `04` + `06` |
| Signature help on routes/overloads (Tier 2) | Broken (`None` on >1 candidate) | **< 15 ms p95** | `03` |
| Inlay hint flicker during typing | Clears to `[]` every keystroke | **0 blank frames** | `05` |

---

## 7. Primary References

- `rust-analyzer` Architecture: `https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/architecture.md`
- Salsa Incremental Recomputation: `https://rustc-dev-guide.rust-lang.org/queries/salsa.html`
- SourceKit-LSP Extensions: `https://github.com/swiftlang/sourcekit-lsp/blob/main/Contributor%20Documentation/LSP%20Extensions.md`
- `gopls` Implementation & Settings: `https://github.com/golang/tools/blob/master/gopls/doc/design/implementation.md`, `https://github.com/golang/tools/blob/master/gopls/doc/settings.md`
- `clangd` `TUScheduler`: `https://clang.llvm.org/extra/doxygen/classclang_1_1clangd_1_1TUScheduler.html`
- `basedpyright` Language Server Settings: `https://docs.basedpyright.com/v1.23.1/configuration/language-server-settings/`
- `typescript-go` (`tsgo`) Progress: `https://devblogs.microsoft.com/typescript/progress-on-typescript-7-december-2025/`
- Haskell Language Server (`ghcide`): `https://haskell-language-server.readthedocs.io/en/latest/components/ghcide.html`
- LSP 3.17 Specification: `https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/`
- VS Code Semantic Highlight Guide: `https://code.visualstudio.com/api/language-extensions/semantic-highlight-guide`
