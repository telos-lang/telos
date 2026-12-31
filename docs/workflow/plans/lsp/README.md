# Telos LSP & IDE Experience Plan

**Branch / Baseline:** `candidate/foundational-consolidation-20261216` (`consolidation-candidate`)  
**Scope:** `telos-lsp`, `telos-semantic` editor/route/doc/source-index/session surfaces, `telos-modules` symbolic link publication, and `tools/telos-vscode`  
**Status:** Waves 0–6C COMPLETED & certified (see [`STATUS.md`](STATUS.md) for verified test counts, warm-edit latency baseline, and remaining deferred items)

---

## Vision

Deliver a **fluid, fluent, flawless, fast** Telos IDE experience with full first-class support for Telos's language model:

1. **Full Telos Capability Coverage:** Zero CLI/LSP parity drift on cross-module imports (`P0-11`), complete AST definition/hover coverage (`P0-12`, `G1`–`G11`), type hints, dot and `::` autocomplete, selector overloads and typed-route selection (`DeclaredRouteSet` / `EffectiveRouteSet` / `RouteApplication`), rich hover popovers with fenced Telos signatures, complete TelosDoc rendering, and quick-fix code actions.
2. **Fast Incremental Feedback:** A small body edit triggers fast incremental type-hint, hover, diagnostic, and completion updates (targeting <= 50 ms median warm-edit latency for single-method edits and <= 100 ms for package-scale edits, aligned with [`../optimization/ide/inference/README.md`](../optimization/ide/inference/README.md)).
3. **Zero-Friction Editing:** No completion races on `.`, no inlay-hint flicker during typing, no dead navigation links into `telos://universe/...`, accurate active-parameter highlighting on labeled and positional calls, and clean VS Code integration out of the box.

---

## Plan Index

| Document | Focus | Primary Code Owners |
|---|---|---|
| [`STATUS.md`](STATUS.md) | Baseline audit, uncommitted consolidation fixes, live manual-testing triage (`P0-11`, `P0-12`), prioritized defect matrix (`P0-1`..`P0-12`, `P1-1`..`P1-13`, `P2-1`..`P2-5`), and M0 verification checklist | `telos-lsp`, `telos-semantic`, `telos-modules`, `tools/telos-vscode` |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | End-to-end LSP/editor architecture, invariants, and cross-language research (`rust-analyzer`, `SourceKit-LSP`, `gopls`, `tsserver`, `pyright`, `clangd`, `zls`, `HLS`, `K2`) | `telos-lsp`, `telos-semantic` |
| [`01-correctness-and-navigation.md`](01-correctness-and-navigation.md) | `P0-11` cross-module function import parity (`SemanticLinkedProgram`), `P0-12` 11-gap Systemic Definition Coverage Matrix (`G1`–`G11`), Universe virtual docs (`telos://universe/...`), `documentSymbol`, `typeDefinition`, `implementation`, `documentHighlight`, `foldingRange`, `selectionRange`, Rename hardening | `telos-semantic/src/{session,resolver}.rs`, `telos-semantic/src/source_index/`, `telos-modules/src/session.rs`, `telos-lsp/src/backend.rs` |
| [`02-completion-and-selectors.md`](02-completion-and-selectors.md) | Dot-autocomplete ergonomics, operator ranking (`P0-5`), `::` associated/variant completion, labeled-argument completion, `"\(name.)"` string interpolation, `completionItem/resolve`, snippets, import completion | `telos-lsp/src/completion.rs`, `telos-lsp/src/backend.rs`, `telos-semantic/src/editor.rs` |
| [`03-typed-routes-and-overloads.md`](03-typed-routes-and-overloads.md) | Selector overload & typed-route IDE support: multi-signature `SignatureHelp` (`P0-1`), active-parameter `LabelOffsets` (`P0-2`) + Markdown docs (`P0-3`), labeled-argument tracking, hover route-arm tables & static-vs-residual arm selection, route-aware navigation | `telos-lsp/src/signature_help.rs`, `telos-lsp/src/hover.rs`, `telos-semantic/src/routes.rs` |
| [`04-hover-telosdoc-and-diagnostics.md`](04-hover-telosdoc-and-diagnostics.md) | Rich hover formatting (fenced `telos` signatures, generics, conformances, deprecation), full TelosDoc rendering (`body_markdown` `P0-4`, clickable `@see`/`@raises`), TelosDoc diagnostics, `textDocument/codeAction` backed by `PresentedDiagnostic.fixes` | `telos-lsp/src/hover.rs`, `telos-lsp/src/diagnostics.rs`, `telos-semantic/src/documentation.rs` |
| [`05-inlay-hints-and-semantic-tokens.md`](05-inlay-hints-and-semantic-tokens.md) | Flicker-free `ByteEditDelta` stale-hint remapping (`P0-6`), clickable `InlayHintLabelPart` + `inlayHint/resolve`, AST-backed obvious-initializer suppression, config alignment (`P1-10`), semantic-token cache key fix (`P0-7`), 5-`u32` chunked `full/delta`, `range`, and 7 token modifiers | `telos-lsp/src/inlay_hints.rs`, `telos-lsp/src/semantic_tokens.rs`, `telos-semantic/src/editor.rs` |
| [`06-performance-and-incremental.md`](06-performance-and-incremental.md) | Sub-50 ms warm-edit budget (`LSPX002`), O(log N) `formal_fact_for_site` (`P0-8`), zero-clone `&TypeStore` (`P0-9`), bounded `Arc::ptr_eq` `LineIndex` cache (`P0-10`), `TextDocumentSyncKind::INCREMENTAL`, offloaded `did_change` recovery parse, early cutoff, zero-scan CI guardrails | `telos-lsp/src/analysis_service.rs`, `telos-lsp/src/documents.rs`, `telos-lsp/src/line_index.rs`, `telos-semantic/src/snapshot.rs` |
| [`07-vscode-extension-and-polish.md`](07-vscode-extension-and-polish.md) | `tools/telos-vscode` upgrades (`vscode-languageclient` v9, `semanticTokenScopes`, `///` `onEnterRules`, `test:lsp:e2e` release-fast fix, virtual doc `EventEmitter` refresh, 150 ms spinner debounce, `telos/serverStats`, VSIX smoke checklist) | `tools/telos-vscode/` |
| [`08-future-ide-and-ecosystem.md`](08-future-ide-and-ecosystem.md) | M7+ roadmap: Call & Type Hierarchy, CodeLens & Test Explorer, Pull Diagnostics, Semantic Assist & Refactoring Engine, `telos-fmt` LSP formatting, DAP debugging, multi-editor packaging (Neovim/Zed/Helix/OpenVSX/WASM), AI/agent-native LSP extensions | `telos-lsp`, `telos-fmt`, `tools/` |
| [`09-comparative-lsp-ergonomics-report.md`](09-comparative-lsp-ergonomics-report.md) | Master comparative synthesis & prioritized Telos implementation plan across all 5 researched language ecosystems | `telos-lsp`, `telos-semantic`, `tools/telos-vscode` |
| [`research/`](research/) | Dedicated per-language deep-dive reports: [`rust-analyzer.md`](research/rust-analyzer.md), [`swift-sourcekit-lsp.md`](research/swift-sourcekit-lsp.md), [`scala-metals.md`](research/scala-metals.md), [`typescript-vscode.md`](research/typescript-vscode.md), [`gleam-lsp.md`](research/gleam-lsp.md) | Reference Architecture |

---

## Milestone Roadmap

| Milestone | Goal | Key Deliverables |
|---|---|---|
| **M0 — Baseline Verification** | Lock in uncommitted consolidation fixes cleanly | Pass `ide_experience_regression`, `telos-lsp` lib/integration suites, and `tools/telos-vscode` compile + test |
| **M1 — P0 Correctness, Bug Fixes & Hot-Path Relief** | Eliminate all 12 P0 defects (`P0-1`..`P0-12`) | Fix `P0-11` (`SemanticLinkedProgram` parity in `SemanticWorkspaceSession`), fix `P0-12` (`G1`–`G11` definition coverage matrix), fix `SignatureHelp` (`P0-1`..`P0-3`), render TelosDoc `body_markdown` (`P0-4`), rank operators last (`P0-5`), fix flicker (`P0-6`) & semantic token cache key (`P0-7`), remove `formal_fact_for_site` scan (`P0-8`), `TypeStore::clone()` (`P0-9`), and `line_index_cache` leak (`P0-10`) |
| **M2 — Typed Routes & Selector Overloads** | Make Telos's dispatch model shine in the IDE | Multi-signature `SignatureHelp` for overloaded selectors and typed routes, labeled-argument active parameter tracking (`:`), hover route-arm breakdown with static-vs-residual indicator, route-aware Go-to-Def & `implementation` |
| **M3 — Rich Hover, TelosDoc & Code Actions** | Complete documentation and actionable diagnostics | Fenced `telos` hover signatures, full `Field`/`DataComponent`/`Variant`/`Declaration` hover, clickable `@see`/`@raises` links, `textDocument/codeAction` backed by `PresentedDiagnostic.fixes`, TelosDoc diagnostics |
| **M4 — Completion & Navigation Completeness** | Close remaining editing and navigation gaps | `::` trigger & variant/associated completion, labeled-argument completion, `"\(name.)"` interpolation completion, `completionItem/resolve`, `documentSymbol`, `typeDefinition`, `implementation`, `documentHighlight`, `foldingRange`, `selectionRange`, Universe `presentation_sources` sync, Rename safety |
| **M5 — Flicker-Free Hints, Semantic Tokens & Incremental Sync** | Achieve fluid typing with zero visual jitter | Clickable `InlayHintLabelPart` + `inlayHint/resolve`, AST-backed obvious-initializer suppression, `TextDocumentSyncKind::INCREMENTAL`, offloaded `did_change` recovery parse, real 5-`u32` `full/delta` + `range` + 7 token modifiers |
| **M6 — Latency SLOs & VS Code Polish** | Hit sub-50 ms warm-edit targets and ship polished extension | Align with `LSPX002` signature/body early-cutoff budgets & package blockers, upgrade `vscode-languageclient` v9, add `semanticTokenScopes` + `///` `onEnterRules`, fix `test:lsp:e2e`, run pinned VS Code extension-host latency & VSIX smoke suite |
| **M7+ — Future IDE & Ecosystem** | Expand beyond core editing | Call/Type Hierarchy, CodeLens & Test Explorer, Pull Diagnostics, Semantic Refactoring & Assist Engine, `telos-fmt` LSP formatting, DAP debugging, multi-editor & AI/agent extensions |

---

## Related Plans & Governance

- **IDE Inference Optimization:** [`../optimization/ide/inference/README.md`](../optimization/ide/inference/README.md) (`LSPX002`)
- **TelosDoc Specification & Status:** [`../documentation/telosdoc/STATUS.md`](../documentation/telosdoc/STATUS.md)
- **CLI / Tooling Status:** [`../tooling/cli/STATUS.md`](../tooling/cli/STATUS.md)
- **Build & Testing Conventions:**
  - Always use `consolidation-candidate/target` and `.cargo/config.toml` defaults (`rustflags = ["-Zunstable-options", "-Ctarget-cpu=native", "-Awarnings"]`, `sccache`).
  - Never override `RUSTFLAGS=''` or `CARGO_INCREMENTAL=0`.
  - Use `--profile release-fast` for iterative release builds of `telos-lsp`, copying to `target/release/telos-lsp` when VS Code points there.
  - Never weaken semantic assertions, proofs, or validation checks to hit a latency target.
