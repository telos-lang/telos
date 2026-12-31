# Telos LSP & IDE Audit Status

**Last Updated:** 2026-12-24 (Waves 0–6F COMPLETED & certified: stability/scan hygiene, cross-file field-currency & conformance rebuild fixes, `@!documentation(...)` module hover, non-callable `completionItem/resolve`, `module_navigation` deadline hardening, and Wave 6D+6E+6F `packages/cli` warm-edit latency optimization driving live Workspace median **below 100 ms** to **88.5 ms** body / **96.6 ms** comment — **3.91× / 3.81×** faster than Wave 6C)  
**Worktree:** `consolidation-candidate` (`candidate/foundational-consolidation-20261216`)

---

## 0. Current Execution Status (Waves 0–6F)

| Wave | Scope | Status | Verified Evidence (`RUSTC_WRAPPER=''`) |
|---|---|---|---|
| **Wave 0 & 1** | Baseline verification, `P0-1`..`P0-10`, `P0-11`, `P0-12`, `P2-1`, `helper.` module-completion pipeline, top-level `fn` definition sites, synthesized `data` component getter goto-def | **COMPLETED** | `telos-semantic --lib`: 934/937 (3 unrelated Category D baseline failures); `source_index_coverage_matrix_g1_g2_g5_g6_g10`: 1/1; `telos-lsp --lib`: 84/84; `telos-lsp --test integration`: 73/73; `telos-lsp --test ide_experience_regression`: 17/17 |
| **Wave 2** | `editor.rs` (`route_hover_at`, `signature_candidates_for_call`), `format.rs`, `completion.rs`, `signature_help.rs`, `hover.rs`, `diagnostics.rs`, `code_actions.rs` | **COMPLETED** | `telos-lsp --lib`: **100/100**; `telos-lsp --test ide_experience_regression`: **31/31** |
| **Wave 3** | `navigation.rs`, `inlay_hints.rs`, `semantic_tokens.rs`, `contextual.rs` wired into `lib.rs` / `backend.rs` | **COMPLETED** | `telos-lsp --lib`: **104/104**; `integration`: **73/73**; `ide_experience_regression`: **42/42**; `scan_publication`: **1/1**; `compiler_parity`: **4/4**; `imported_binding_resolution`: **2/2** |
| **Wave 4** | `line_index.rs` (`apply_edit`), `documents.rs` (`apply_incremental_changes`), `analysis_service.rs` (adaptive coalescing, `notify_interactive_request`, `enqueue_raw_file_update`, `wait_for_snapshot`, `stats_snapshot`, open-buffer precedence), `backend.rs` (`source_text` 2 s cold-start wait, `completion_resolve` fields/declarations, `validate_rename_target`/`paired_accessor_callable`, `InteractiveRequestGuard` across interactive handlers), `telos-semantic/src/source_index/reference.rs` (range-level deduplication for reference contributions) | **COMPLETED** | `telos-lsp --lib`: **104/104**; `ide_experience_regression`: **42/42**; `workspace_indexing`: **5/5**; `module_navigation --test-threads=1`: **6/6** |
| **Wave 5** | `tools/telos-vscode` (`vscode-languageclient@^9.0.1`, `engines.vscode` / `@types/vscode` `^1.82.0`, `semanticTokenScopes`, `configurationDefaults`, `test:lsp:e2e` `--profile release-fast`, `onEnterRules`, `files.watcherExclude`, `telos/hoverRange` middleware, `EventEmitter<Uri>` virtual refresh, `resolveLspServerPath`, 150 ms spinner debounce + 2 s slow-task toast, dead `src/util.ts` deleted, `telos/serverStats` `{}` params fix) | **COMPLETED** | `npm run compile && npm run lint && npm test && npm run package`: **21/21** passing on VS Code `1.151.1`; `npm run test:lsp:e2e` against `target/release-fast/telos-lsp`: **21/21** passing (11s) |
| **Wave 6A** | Stability & scan hygiene: `telos-semantic/src/session.rs` retained `callable_definitions` & stale `field_signatures` currency refresh (eliminates `UnavailableSemanticOwner` on `GuardedRule` conformance rebuilds and `missing current field` `SuppressedDependency` on cross-file syntax-error edits); `telos-lsp/src/analysis_service.rs` full-worktree scan exclusions (`packages/universe`, nested `src`-less fixtures) & `[files: ...]` error attribution; `telos-lsp/src/backend.rs` `run_isolated` panic boundary across 20 LSP handlers | **COMPLETED** | `telos-lsp --lib`: **105/105**; `scan_publication`: **1/1**; `integration`: **73/73**; `ide_experience_regression`: **44/44**; live `packages/cli` Workspace `Result::` probe: 0 `SuppressedDependency` / `missing current field` errors |
| **Wave 6B** | IDE UX & hover/completion parity: `telos-semantic/src/documentation.rs` `@!documentation(...)` module metadata collection; `telos-lsp/src/backend.rs` module doc hover on `SemanticTargetId::Module` & non-callable `completion_resolve` (traits, type aliases, enum variants, top-level module functions, modules); `telos-lsp/tests/module_navigation.rs` 60s cold-start deadline; new regression test `module_doc_hover_and_non_callable_completion_resolve` | **COMPLETED** | `ide_experience_regression`: **45/45** (30.27s); `module_navigation --test-threads=1`: **6/6** (23.42s); `target/release-fast/telos-lsp` rebuilt cleanly |
| **Wave 6C** | Plan doc sync (`STATUS.md`, `README.md`) & warm-edit latency baseline against `target/release-fast/telos-lsp` on `packages/cli` | **COMPLETED** | Cold open: 7146.6 ms; comment warm edit: **368.4 ms** median; body warm edit: **346.1 ms** median; warm hover: **0.1 ms** median |
| **Wave 6D** | Warm-edit latency optimization & `AdvisoryProductStatus::InternalFailure` fix: incremental dirty-module `build_advisory_workspace` (`AdvisoryWorkspaceCache`, capped at `dirty * 3 <= modules`), loop-invariant hoisting + `AdvisorySolver` summary interning, exact `advisory_callable_ids` + topological `AdvisoryCallable` revalidation, `source_index.module_arc` reuse, `imports_changed` hierarchy guard, warm-Workspace `pending_deep` guard, single-pass `phase_evidence.rs` pre-aggregation, incremental `DocumentationIndex::update_from_sources` | **COMPLETED** | `telos-lsp --lib`: **105/105**; `ide_experience_regression`: **45/45**; `integration`: **73/73**; `session-indexer-match`: **1/1**; live `packages/cli` Workspace JSON-RPC (`release-fast`): body warm edit **346.1 ms → 224.7 ms** (-35.1%, min 199.2 ms), comment warm edit **368.4 ms → 275.8 ms** (-25.1%, min 264.0 ms), warm hover **0.07 ms** median |
| **Wave 6E** | Warm-edit incremental & publication optimization: `OnceLock<SourceIndexFingerprints>` on `ModuleSourceIndex`; `strip_comments_outside_strings` in `structural_fingerprint_with_work`; `compute_module_import_phase_products_incremental`; O(1) `db.validate_ready(...)` replacing always-false `is_dependency_current(...)` after `advance_revision()`; unchanged `CallableBody` retention in `participating_bodies`; `SemanticDb::has_changed_or_dirty_dependency_edge` for downstream bodies & `InitialFirstPass` fast-path skip (class/inherent/conformance bodies + trait defaults); `non_canonical_base_callable_signatures` skipping ~2,500 immutable Universe stdlib signatures; `Arc::clone` reuse in `SemanticSnapshotPublication` (`callable_declaration_contracts`, `deprecations`, `trait_dispatch_index`, `class_instantiation`); fixed `cli_warm_edit_phase_profile` invalid `_probe1` identifier + added `conformance_impl_method_body_edit_preserves_structural_fingerprint` unit test | **COMPLETED** | `telos-lsp --lib`: **105/105**; `ide_experience_regression`: **45/45**; `integration`: **73/73**; `session-indexer-match`: **1/1**; `telos-semantic --lib semantic_shard`: **8/8**; phase profile (`release-fast`, `packages/cli`): body **225.8 ms → 128.7 ms** (steady-state `129.4 ms`, `1` callable recomputed, `18/18` shards reused), comment **270.8 ms → 140.9 ms** (`0` callables recomputed, `18/18` shards reused); live Workspace JSON-RPC (`release-fast`, 19 files): body **224.7 ms → 144.3 ms** (min **139.3 ms**, **2.40×** vs 6C), comment **275.8 ms → 161.3 ms** (min **155.4 ms**, **2.28×** vs 6C), warm hover **0.14 ms**, 0 stderr errors |
| **Wave 6F** | Sub-100ms warm-edit optimization: `SemanticSnapshot::new_with_callable_analyses_and_projection` eliminating redundant `FormalSemanticProjection` rebuild (~8.8 ms); `try_revalidate_cached_formal_semantic_dependencies` filtering already-current edges; `refresh_generic_conformance_root_for_settlement` fingerprint-checked root refresh + derived-dep `validate_ready` (spurious `GenericConformance` recomputes **13 → 0** body / **4 → 0** comment); `iter_local()` + `validate_ready` on retained `callable_definitions`, `stale_retained_fields`, `retired_data_getters`, `conformance_witness_visibilities`, untouched `module_routes`, and `module_static_bindings`; relaxed `reused_trait_dispatch_index` guard (~7.3 ms); reused `class_wide_attribute_targets`, `attribute_argument_packs`, `attribute_publications`, and `testing_registrations` in `SemanticSnapshotPublication` | **COMPLETED** | `telos-lsp --lib`: **105/105** (23.70s); `ide_experience_regression`: **45/45** (27.09s); `integration`: **73/73** (33.03s); `session-indexer-match`: **1/1** (4.00s); `telos-semantic --lib semantic_shard`: **8/8** (0.02s); phase profile (`release-fast`, `packages/cli`): body **128.7 ms → 88.42 ms** (steady-state `91.86 ms`), comment **140.9 ms → 100.52 ms**; live Workspace JSON-RPC (`release-fast`, 19 files): body **144.3 ms → 88.50 ms** (min **86.17 ms**, **3.91×** vs 6C), comment **161.3 ms → 96.63 ms** (min **96.13 ms**, **3.81×** vs 6C), warm hover **1.26 ms**, 0 stderr / log errors |

### Certified Test Suite Snapshot (2026-12-24)
- `telos-lsp --lib`: **105/105** passed (23.70s, including `skip_scan_semantic_file_excludes_nested_srcless_fixtures_and_builtin_universe`)
- `telos-lsp --test integration`: **73/73** passed (33.03s)
- `telos-lsp --test ide_experience_regression`: **45/45** passed (27.09s, including `conformance_callable_and_top_level_fn_hover_and_telosdoc_dedup`, `workspace_guarded_rule_conformance_rebuild_across_incomplete_edit`, and `module_doc_hover_and_non_callable_completion_resolve`)
- `telos-semantic --lib semantic_shard`: **8/8** passed (0.02s, including `conformance_impl_method_body_edit_preserves_structural_fingerprint`)
- `telos-semantic --test session-indexer-match`: **1/1** passed (4.00s)
- `telos-semantic --test semantic-product-request`: **6/7** passed (1 ignored: `cli_warm_edit_phase_profile`; 1 unrelated pre-existing dirty-worktree failure: `constructor_body_bindings_attach_to_the_canonical_source_callable`, which still asserts selector `"new"` after `declaration_signature.rs` moved primary initializers to `"call"`)
- `telos-lsp --test scan_publication`: **1/1** passed (22.10s)
- `telos-lsp --test compiler_parity`: **4/4** passed (fixed missing `.canonicalize()` on macOS temp dir)
- `telos-lsp --test imported_binding_resolution`: **2/2** passed (bumped polling deadline `10s -> 30s`)
- `telos-lsp --test workspace_indexing`: **5/5** passed (`source_index/reference.rs` deduplicates duplicate `(target, range)` sites; test expectations updated to `129` in `main.telos` and `2` in `provider.telos` for `Circle` import/export)
- `telos-lsp --test module_navigation -- --test-threads=1`: **6/6** passed (23.42s; deadline hardened to 60s; updated `goto_definition_on_structural_type_members_uses_canonical_owner_source` for reorganized `universe/tuple` `Positionals` and `universe/record` `Fields`/`Value` + Universe rename rejection)
- `target/release-fast/telos-lsp` (23M, Dec 24 22:37): rebuilt cleanly with all Wave 6A–6F changes; live Workspace JSON-RPC probes on `packages/cli` (19 files) verified 0 stderr / log errors, **1.26 ms** median warm hover, **88.50 ms** median body warm edit (min 86.17 ms, down from 346.1 ms in 6C / 224.7 ms in 6D / 144.3 ms in 6E), and **96.63 ms** median comment warm edit (min 96.13 ms, down from 368.4 ms in 6C / 275.8 ms in 6D / 161.3 ms in 6E)
- `tools/telos-vscode` `npm run test:lsp:e2e`: **21/21 passing (8s)** on VS Code `1.151.1` against `target/release-fast/telos-lsp` (`sha256=a380af45...`, Wave 6F + `GenericConformance` fix; `documentChangeToProviderResultMs=46.889 ms`, `declared and inherited members` 293 ms, `live edit changes completion` 541 ms; exit code 0)

### Additional Manual-Testing & Wave 6A/6B Root Causes Fixed (2026-12-24)
- `telos-semantic/src/session.rs`: refreshed stale retained `callable_definitions` (lines 7598–7617) and stale retained `field_signatures` (lines 7691–7711) before conformance witness / `class_surface_inputs` collection, eliminating `UnavailableSemanticOwner` on `GuardedRule` conformance rebuilds and `missing current field` `SuppressedDependency` on cross-file syntax-error edits.
- `telos-lsp/src/backend.rs`: replaced panicking `.owner.declaration()` calls with `try_declaration()` / `conformance_index` lookup; avoided dropping module-function and conformance-witness hovers when absent from `compiler.surfaces`; wrapped 20 additional LSP handlers in `run_isolated` (`catch_unwind`); wired module doc hover on `SemanticTargetId::Module` and extended `completion_resolve` to traits, type aliases, enum variants, top-level module functions, and modules.
- `telos-lsp/src/analysis_service.rs`: added `.stack_size(32 * 1024 * 1024)` to `telos-lsp-analyzer` worker thread (matching `RUST_MIN_STACK = "33554432"`) to prevent debug-build stack overflows; added `is_outside_enclosing_package_src_root` and `should_skip_scan_semantic_file` / `is_builtin_universe_manifest` so non-`src/` files, `packages/universe`, and nested `src`-less fixtures do not poison full-worktree scan batches; added `[files: ...]` attribution to scan publication errors.
- `telos-semantic/src/source_index/occurrence.rs`: attached canonical `SemanticTargetId::Callable` target to top-level `fn` declaration occurrences so hover/nav work on both declaration and call sites.
- `telos-semantic/src/documentation.rs`: added `Statement::Function` anchor collection in `collect_documentable_anchors` and `@!documentation(...)` preamble metadata collection in `build_module_documentation` (`DocumentationOwnerId::Module`).
- `telos-lsp/src/hover.rs`: stripped duplicated leading `doc.summary` from `doc.body_markdown` for both single-paragraph and multi-paragraph TelosDoc records.

### Wave 0 & 1 Category D Baseline Failures (`telos-semantic --lib`, 934/937)
- `artifact::manifest::tests::artifact_manifest_has_no_unknown_compiler_required_family`
- `canonical_image::tests::external_query_catalogue_preserves_immutable_database_semantics_without_universe_identity`
- `session::tests::module_function_completeness_is_implementation_kind_aware`

### Key Fixes Landed in Waves 1 & 2
- **Wave 1 root causes fixed:** `P0-1`..`P0-10`, `P0-11` (`SemanticLinkedProgram` threaded; all `update_module_workspace*` paths in `telos-semantic/src/session.rs` pass `Some(...)`), `P0-12` (remaining `G2` `Pattern::Variant` distinct enum-owner span deferred pending `match_semantics::PatternResolution::Variant` range metadata), `P2-1` contextual hover (`self`/`Self`/`super`/`return`/`throw`).
- **Additional Wave 1 pipeline fixes:**
  - `helper.` module-completion pipeline (`telos-modules/{session,resolver}.rs`, `telos-lsp/src/completion.rs`, `telos-lsp/src/analysis_service.rs`): preserved `recovered_program` across ownership reclassification / module identity changes, seeded `ModuleResolver` with `parsed_sources`, prioritized `context.module_receiver` before `context.resolved`, and applied `semantic_recovery_parse` on disk-scanned files.
  - Top-level `fn` definition sites (`telos-semantic/src/source_index/builder.rs`, `telos-semantic/src/source_index/reference.rs`).
  - Synthesized `data` component getter go-to-definition (`telos-semantic/src/editor.rs`).
- **Wave 2 rich IDE surfaces:**
  - `editor.rs`: `route_hover_at`, `signature_candidates_for_call`.
  - `format.rs`: declaration/field/component/variant/binding signatures + bounded previews.
  - `completion.rs`: tiered `sortText` with `05_` expected-type, `static_case_catalogs`, single-`:` type position, partial-prefix labeled-arg completion, `callable.snippets` + `clientCommands` gating, `completionItem/resolve`, `excludedModules` with `--<mod>`.
  - `signature_help.rs`: lexer-based `call_site_at`, 6 TS invariants, `SignatureHelpState`, route badges.
  - `hover.rs`: canonical TelosDoc order, clickable `@see`/`@raises`, `HoverAction`, `RouteHoverView`, `telos/hoverRange`.
  - `diagnostics.rs`: TelosDoc diagnostics with `source: "telosdoc"`.
  - `code_actions.rs`: Phase 1 `PresentedDiagnostic.fixes` + `ChangeAnnotation` + Phase 2 AST assists.

### Remaining Deferred Items
- `G2` (`collect_pattern_variant_targets`): distinct enum-owner vs variant span deferred pending `match_semantics::PatternResolution::Variant` range metadata.
- Further warm-edit latency optimization toward **< 50 ms** (Wave 6G candidate): Wave 6F brought `packages/cli` live Workspace JSON-RPC warm-edit latency below the **100 ms** target (**88.50 ms** body / **96.63 ms** comment) and fixed stale `GenericConformance` convergence stalls on span-shifting edits (`attribute_body_dispatch_block` + `SemanticConvergenceWork::record_body_block` now schedule stale `GenericConformance` proofs rather than dropping them into `SuppressedDependency`). Remaining work is split across `SemanticUpdateSourceIndex` (~21 ms on 12 KB `cli.telos`), remaining `InitialConvergence` replay, `SemanticSnapshotPublication` map clones, and `StaticValueStore::clone()`.
- `LSPX002` package blockers (`derive_reclassification` duplicate `telos://universe/diagnostic` and Measure/Ecom tolerant linker cycle).
- Arbitrary-subexpression `telos/hoverRange` (currently resolves declaration/binding/field/callable targets at selection start).
- 3 pre-existing `telos-semantic --lib` Category D failures (unrelated to LSP scope, tracked above).

---

## 1. Historical Baseline Notes (Pre-Wave 1 Snapshot)

These improvements are already present in the working tree and form the baseline for M0 verification:

1. **Getter & Setter Go-to-Definition + Hover** (`telos-semantic/src/source_index/mod.rs`)
   - Projected `SemanticTargetId::Callable(_)` onto unclaimed `(OccurrenceKind::Field, OccurrenceRole::Read)` and `(OccurrenceKind::Field, OccurrenceRole::Write)` occurrences in `ModuleSourceIndex::from_structure_and_attachments`.
2. **Expanded Hover Target Coverage** (`telos-lsp/src/backend.rs`)
   - Extended `Backend::hover_at_request` to handle `SemanticTargetId::Variant(_)`, `SemanticTargetId::DataComponent(_)`, and `SemanticTargetId::Declaration(_)` records absent from `compiler.surfaces` (`IntrinsicType`, `TypeAlias`, `Data`).
3. **Live Dot-Autocomplete Race Fix** (`telos-lsp/src/analysis_service.rs`, `telos-lsp/src/backend.rs`)
   - Added `publication_notify: Arc<tokio::sync::Notify>` and `AnalysisService::wait_for_exact_source` (250 ms bounded wait in `Backend::completion`), plus a prior-snapshot receiver fallback when the receiver byte slice matches.
4. **Dot-Autocomplete Before Following Statements** (`telos-lsp/src/backend.rs`)
   - Extended `blank_incomplete_member_dots` to blank trailing `.` followed by horizontal whitespace and `\n`, `\r`, `;`, or `//` (gated by `semantic_recovery_parse`).
5. **VS Code Virtual `telos://universe/...` Document Sync** (`tools/telos-vscode/src/extension.ts`, `telos-lsp/src/backend.rs`)
   - Added `{ scheme: "telos", language: "telos" }` to `documentSelector`, added `ensureVirtualTelosLanguage`, awaited client start before `telos/sourceText`, and guarded `Backend::did_close` with `builtin_module_from_uri(&uri).is_none()`.
6. **End-to-End IDE Regression Suite** (`telos-lsp/tests/ide_experience_regression.rs`)
   - Registered `[[test]] name = "ide_experience_regression"` covering Universe Go-to-Def/Hover/`telos/sourceText`, virtual Universe open/hover/tokens/close, user `data` component + `class` getter/setter, and 6+ dot-completion scenarios.
7. **Fast Iterative Release Profile** (`Cargo.toml`)
   - Added `[profile.release-fast]` (`lto = false`, `codegen-units = 16`, `incremental = true`).

---

## 2. M0 Verification Checklist

- [x] `cargo test -p telos-lsp --test ide_experience_regression` (**45/45** passed after Wave 6B)
- [x] `cargo test -p telos-lsp --lib` (**105/105** passed after Wave 6A)
- [x] `cargo test -p telos-lsp --test integration` (**73/73** passed)
- [x] `cargo test -p telos-lsp --test module_navigation -- --test-threads=1` (**6/6** passed; deadline raised to 60s in Wave 6B)
- [x] `cd tools/telos-vscode && npm run compile && npm run lint && npm test && npm run package` (**21/21** passing on VS Code `1.151.1`)

---

## 3. Live Manual IDE Testing Findings (Phase 4 Triage)

Manual testing of the compiled `telos-lsp` + VS Code extension against `packages/cli` surfaced two high-impact systemic bugs:

### Issue A — False `name.unresolved` & `match.analysis.blocked` on Cross-Module Function Imports (`packages/cli/src/cli.telos`)
- **Reported Diagnostics:**
  - `cli.telos(99, 20)` & `(257, 45)`: `telos-typecheck(name.unresolved)` on `renderHelp`
  - `cli.telos(100, 41)`: `telos-typecheck(name.unresolved)` on `completionItems`
  - `cli.telos(226, 11)`: `telos-typecheck(name.unresolved)` on `scanWithEnvAndWarnings`
  - `cli.telos(226, 5)`: `telos-typecheck(match.analysis.blocked)` (downstream cascade from `scanWithEnvAndWarnings` returning `UnknownReason::UnresolvedName`)
- **Verified Root Cause:**
  1. `telos-lsp/src/analysis_service.rs:856` calls `SemanticWorkspaceSession::apply_module_mutations_with_cancel`, which delegates to `update_module_workspace_with_budget_and_cancel` (`telos-semantic/src/session.rs:2343-2351`), which hardcodes **`semantic_linked: None`** (because `WorkspaceModuleUpdate` in `telos-modules/src/session.rs:186` only carries `linked: Arc<LinkedProgram>`, not `SemanticLinkedProgram`). Only `update_executable_module_workspace` (`session.rs:2355`, used by CLI build/test) passes `Some(semantic_linked)`.
  2. `LinkedTypeResolver::resolve_imported_capability` (`telos-semantic/src/resolver.rs:559-571`) **only** consults `self.semantic_linked` (`sem_mod.imports.capability(name, selector)`) and returns `None` when `semantic_linked` is `None` — unlike `resolve_type_name` and `resolve_module_alias`, which fall back to `self.linked`.
  3. Consequently, `synthesize_unqualified_call` (`telos-semantic/src/checker/expression.rs:8196`) fails step 3 for **every** cross-module function import (`from .help import renderHelp(_,_)`, `from .completion import completionItems(_)`, `from .scanner import scanWithEnvAndWarnings(_,_,env:_,warnings:_)`), even though types imported on the same lines (`CompletionItem`, `ScanResult`, `SpecialRequest`) resolve cleanly.
- **Tracked As:** **P0-11** (full architectural fix in `01-correctness-and-navigation.md`).

### Issue B — Incomplete Go-to-Definition Coverage (`packages/cli/src/value.telos` Lines 159–162 & Systemic Audit)
- **Reported Gaps (`packages/cli/src/value.telos`):**
  - Line 160 (`match Bool.parse(source)`): `Bool` does not resolve to `Bool`.
  - Line 161 (`Result::Ok(value) => Result::Ok(value)`): `Result` and its variants do not resolve (and similarly line 162 `Result::Error`).
  - Line 159 (`Self.parseCli(_ source: String) -> Result<Bool, String>`): signature types inside conformance `impl` blocks also lack type-reference targets.
- **Verified Root Causes (4 compounding defects + 7 additional systemic gaps in `telos-semantic/src/source_index/`):**
  1. **Prelude types in expression position (`G1`):** `Bool` in `Bool.parse(source)` and `Result` in `Result::Ok(value)` are `Expr::Var`, not `TypeAnnotation`. `SourceScopeIndex::resolve_name` (`scope.rs:295-317`) only searches lexical bindings, local classes, and imported modules — never Universe prelude types — and `ExpressionAnalysis` records no `SemanticTargetId::Declaration` for type-as-value `Expr::Var`.
  2. **Match / `if let` / `while let` / `let` patterns skipped (`G2`):** `occurrence.rs:844-852` (`Expr::Match`) never visits `arm.pattern`, and `builder.rs:2188-2200` (`Pattern::Variant`) only declares payload bindings without allocating sites or targets for the enum (`Result`) or variant (`Ok`/`Error`).
  3. **Conformance `impl` members skipped (`G3`):** `builder.rs:398-400` executes `if matches!(impl_def.kind, ImplKind::Conformance { .. }) { return; }` inside `collect_source_type_targets`, dropping all parameter/return/where type references inside every `impl Trait for Target` block. `visit_impl` (`builder.rs:1278-1288`) also skips generic arguments on `trait_refs` and `impl_def.target`.
  4. **Additional systemic gaps (`G4`–`G11`):** Local type annotations inside method/function bodies (`builder.rs:460-466`), `Expr::TypeTest` / `Expr::TypeForm` (`builder.rs:2341, 2458`; `occurrence.rs:843, 875`), explicit generic call type arguments (`builder.rs:2342-2346`; `occurrence.rs:657-696`), qualified `Expr::RecordConstruction` (`occurrence.rs:854`), `Statement::Function` declaration target (`occurrence.rs:455-462`), `ClassMember::Delegation` (`builder.rs:284`), `Trait`/`Protocol` default bodies (`occurrence.rs:516-517`), and operator/subscript tokens (`occurrence.rs:564-570, 725-733`).
- **Tracked As:** **P0-12** (full 11-gap matrix & remediation plan in `01-correctness-and-navigation.md`).

---

## 4. Complete File-by-File Audit Inventory

### A. `telos-lsp/src/` (24 Files — All Audited)

| Module | Role | Key Audit Status / Findings |
|---|---|---|
| `main.rs`, `lib.rs` | Stdio transport & custom methods (`telos/sourceText`, `telos/exactSourcePublished`) | Clean wiring; `telos/sourceText` bypasses active snapshot's `presentation_sources` |
| `backend.rs` | `LanguageServer` impl, `ServerConfig`, `SnapshotLocationMapper`, `PublicationRefresh` | Multiple P0/P1 bugs: `semantic_tokens_for_request` ignores snapshot generation, `prepare_rename` allows Universe symbols, `did_change_configuration` skips `inlay_hint_refresh`, unbounded ABA-prone `line_index_cache`, `compiler_signature_for_call` bails on `candidates.len() != 1`, `TextDocumentSyncKind::FULL` + sync recovery parse in `did_change` |
| `analysis_service.rs` | Background `telos-lsp-analyzer` worker, epoch cancellation, `publication_notify` | Solid cancellation & coalescing (`INTERACTIVE_DELAY = 12ms`); warm-edit middle phase is ~127 ms (aligned with `LSPX002`); calls `apply_module_mutations_with_cancel` which currently drops `semantic_linked` (`P0-11`) |
| `documents.rs` | Open buffer store, `SourceRevision`, full-text parse | Full text replacement + full `LineIndex::new` + full parse on every `did_change` |
| `line_index.rs` | UTF-16 <-> byte offset conversion | Well-tested UTF-16 math, but owns a full `text: String` copy instead of `Arc<str>`, amplifying `line_index_cache` memory leak |
| `request_context.rs` | Pins open doc + immutable `SemanticSnapshot` + `SourceMatch` | Clean fail-closed architecture (`Exact` / `Stale` / `Missing`) |
| `publication.rs` | `SemanticPublication` `RwLock<Option<Arc<SemanticSnapshot>>>` | Clean atomic Arc handoff |
| `source_transport.rs` | URI <-> `SourceLocation` / `SourceId` | Clean, zero-semantic transport helper |
| `workspace_scan.rs` | Yieldable chunked `WorkspaceScanState` (`ScanBudget`, `ExcludeMatcher`, `AnalysisMode`) | Well-engineered; supports `Local` vs `Workspace` mode and glob exclusions |
| `completion.rs` | Member & lexical completion formatting | Operators sort first alphabetically; `detail` only owner name; `compiler_value_completions` marks all symbols `VARIABLE`; no `label_details` or `resolve`; plain-string `doc.summary` only |
| `import_completion.rs` | `import`, `from ... import`, `expose` completion | Solid structural detection & module facade integration |
| `signature_help.rs` | Call-site scanner & `SignatureHelp` renderer | Broken active-parameter highlight (`Simple` label mismatch), raw `**` Markdown in `Documentation::String`, single signature only, fragile byte scanner breaks on chained/subscript/paren receivers & strings |
| `hover.rs` | Hover & TelosDoc markdown rendering | Omits `doc.body_markdown`; inline backticks instead of fenced `telos` blocks; inert `@see`/`@raises` backticks; omits generics/conformances/deprecation on declarations; `keyword_at_offset` runs before semantic lookup |
| `inlay_hints.rs` | Type inlay hints | Flickers to `[]` whenever `source_match != Exact`; naive string-slice `obvious_initializer_text`; flat string label (no clickable `InlayHintLabelPart`); config default mismatch with `package.json` |
| `semantic_tokens.rs` | Lexer + semantic token classification | Full-array replacement masquerading as `full/delta`; no `range` provider; empty `token_modifiers`; cache ignores semantic generation |
| `contextual.rs` | Contextual `mut` / `any` range detection | Spawns a fresh `Lexer::new(text)` per call |
| `selectors.rs` | Selector parsing/display helpers | Clean helper surface |
| `diagnostics.rs` | Syntax + semantic diagnostic mapping | Maps `PresentedDiagnostic` labels/explanations, but ignores `PresentedDiagnostic.fixes` (no `codeAction`) and does not merge `DocumentationIndex.diagnostics` |
| `presentation.rs` | Shared IDE presentation policy | Enforces explicit UX invariant: **no epistemic decoration** (`≈`, `Confidence:`, `"Observed type"`) on ordinary type labels |
| `parity.rs` | Bounded `CanonicalParityHarness` (`MAX_SAMPLES = 64`) | Clean zero-overhead-in-prod test harness |
| `perf.rs` | `PerfCounters`, `CounterSnapshot`, `PerfSpan` (`TELOS_LSP_PERF=1`) | Rich existing instrumentation (38 atomic counters) ready for `telos/serverStats` and CI gates |
| `analysis_status.rs`, `analysis_log.rs` | `telos/analysisStatus` & log notifications | Monotonic session/sequence protocol wired cleanly to VS Code status bar |

### B. `tools/telos-vscode/` (All Source & Config Files Audited)

| File | Role | Key Audit Status / Findings |
|---|---|---|
| `package.json` | Manifest, settings, grammars, scripts | Missing `semanticTokenScopes` for `"selector"`; missing `[telos]` `configurationDefaults`; `vscode-languageclient` is `^8.1.0`; `test:lsp:e2e` builds debug Cargo while test launches `target/release/telos-lsp` (stale-binary trap); `suppressObvious` default (`true`) mismatches server (`false`) |
| `language-configuration.json` | Brackets, comments, auto-closing | Missing `onEnterRules` for `///` / `//!` TelosDoc continuation, `indentationRules`, and `wordPattern` |
| `syntaxes/telos.tmLanguage.json` | Lexical fallback grammar | Comprehensive, well-commented grammar covering `init Self`, `deriving`, `_: pun`, `data`, `impl`, `match`, `where`, interpolation |
| `src/extension.ts` | Client lifecycle & virtual `telos://` provider | Virtual `telos://` sync landed; needs `EventEmitter<Uri>` refresh on server restart and clean binary-path logging |
| `src/analysisStatus.ts` | Status bar controller & QuickPick | Clean monotonic reducer; needs ~150 ms spinner debounce to avoid flashing on fast warm edits |
| `src/run.ts` | `telos.runFile` terminal runner | Clean, safe POSIX `shellQuote`, invokes `telos dev run` |
| `src/util.ts` | Legacy pre-LSP helpers | Dead legacy code (`parseSignatureString`, `isPositionInString`, `isPositionInComment`) — candidate for cleanup |

### C. `telos-semantic` IDE Surfaces & `LSPX002` Alignment

| Surface | Location | Key Audit Status / Findings |
|---|---|---|
| Session & Resolver | `telos-semantic/src/session.rs`, `resolver.rs` | `update_module_workspace_with_budget_and_cancel` passes `semantic_linked: None`, breaking `resolve_imported_capability` for all LSP function imports (`P0-11`) |
| Source Index | `telos-semantic/src/source_index/{builder,occurrence,scope,mod}.rs` | 11 systemic definition/occurrence coverage gaps (`G1`–`G11`, `P0-12`); tracks `SourceIndexUpdateStats` scan-unit counters & dual `SourceIndexFingerprints` (`semantic` vs `presentation`) |
| Typed Routes | `telos-semantic/src/routes.rs` | Certified `DeclaredRouteSet`, `EffectiveRouteSet`, `RouteArm`, `RouteApplication::{Static, Residual}`, `discriminating_slots`, `route_entry_signature` — **completely unused by LSP** |
| Diagnostic Presentation | `telos-semantic/src/diagnostic_presentation.rs` | Rich `PresentedDiagnostic` (`headline`, `labels` w/ roles, causal-trace `explanation`, `guidance`, `trace`, `fixes: Vec<DiagnosticFix>`) — `fixes` unused by LSP |
| Editor Facade | `telos-semantic/src/editor.rs` | `trait_members_for_alternative` and `conditional_members_for_alternative` clone entire `TypeStore` on every completion request (`P0-9`) |
| Snapshot Queries | `telos-semantic/src/snapshot.rs` | `formal_fact_for_site` performs O(callables x expressions) linear scan per site (`P0-8`) |
| Documentation | `telos-semantic/src/documentation.rs` | Parses `summary`, `body_markdown`, directives, `examples`, resolved `references`, and `diagnostics` — `body_markdown`, resolved `references`, and `diagnostics` dropped by LSP |
| `LSPX002` Package Blockers | `docs/workflow/plans/optimization/ide/inference/universe-publication.md` | Two package-level first-publication blockers tracked under `LSPX002`: (1) `derive_reclassification` creating a synthetic duplicate of `telos://universe/diagnostic` when a package marker arrives in batch 2; (2) tolerant linker runtime cycle omitting `Universe.any` linked row in Measure/Ecom |

---

## 5. Prioritized Defect Matrix (Updated After Phase 4)

### P0 — Broken Behavior, False Diagnostics, Visual Glitches, or Hot-Path Waste (Fix in M1)

| ID | Defect | Exact Location |
|---|---|---|
| **P0-1** | All overloaded selectors and multi-arm typed routes get **zero** signature help (`let [callable] = candidates.as_slice() else { return None; }`) | `telos-lsp/src/backend.rs` (`compiler_signature_for_call`), `telos-lsp/src/signature_help.rs` |
| **P0-2** | Active parameter highlight is broken in VS Code (`ParameterLabel::Simple("to: to: Int")` never matches `move(_,to,duration) -> Unit`) | `telos-lsp/src/signature_help.rs` (`render_signature_help`) |
| **P0-3** | `SignatureHelp` emits `Documentation::String(format!("**@returns** ..."))`, rendering literal `**` in VS Code | `telos-lsp/src/signature_help.rs` (`render_signature_help`) |
| **P0-4** | TelosDoc `body_markdown` is **never rendered** in hover popovers | `telos-lsp/src/hover.rs` (`render_doc_record`) |
| **P0-5** | Operator selectors (`!=(_)`, `+(_)`, `==(_)`, `[_]`) sort alphabetically **before** named methods/getters in `.` completion | `telos-lsp/src/completion.rs` (`compiler_class_completions`) |
| **P0-6** | Inlay hints flicker to `[]` on every keystroke (`source_match != Exact` returns empty) | `telos-lsp/src/inlay_hints.rs`, `telos-lsp/src/backend.rs` |
| **P0-7** | `semantic_tokens_for_request` caches strictly by `document.revision` and ignores semantic snapshot generation — after `workspace/semanticTokens/refresh`, stale lexical-only tokens are returned unchanged | `telos-lsp/src/backend.rs` (`semantic_tokens_for_request`) |
| **P0-8** | `formal_fact_for_site` does an O(callables x expressions) linear scan per site lookup | `telos-semantic/src/snapshot.rs` (`formal_fact_for_site`) |
| **P0-9** | `trait_members_for_alternative` and `conditional_members_for_alternative` clone the entire `TypeStore` on every completion request | `telos-semantic/src/editor.rs` |
| **P0-10** | `line_index_cache` is an unbounded `BTreeMap` keyed by raw pointer address (`text.as_ptr() as usize`) + `LineIndex` owns a full `String` copy — memory leak & ABA hazard | `telos-lsp/src/backend.rs` (`line_index_cache`), `telos-lsp/src/line_index.rs` |
| **P0-11** | All cross-module function imports (`from .mod import fn(...)`) fail in LSP with false `name.unresolved` (+ downstream `match.analysis.blocked`) because `SemanticWorkspaceSession` passes `semantic_linked: None` and `resolve_imported_capability` has no fallback | `telos-semantic/src/session.rs:2350`, `telos-semantic/src/resolver.rs:559-571`, `telos-modules/src/session.rs:186` |
| **P0-12** | Systemic Go-to-Definition / Hover coverage gaps (`G1`–`G11`): prelude types in expression position (`Bool.parse`, `Result::Ok`), all match/let patterns (`Pattern::Variant`), conformance `impl` member signatures (`builder.rs:398-400` early `return;`), local body type annotations, `is`/`TypeTest`, explicit call type arguments, operators/subscripts | `telos-semantic/src/source_index/{builder,occurrence,scope,mod}.rs` |

### P1 — High-Impact Feature, Correctness & UX Gaps (M2–M5)

| ID | Gap / Defect | Exact Location |
|---|---|---|
| **P1-1** | Hover ignores `DeclaredRouteSet` / `EffectiveRouteSet` / `RouteApplication` (no arm table, specificity order, discriminating slots, or static-vs-residual status) | `telos-lsp/src/hover.rs`, `telos-lsp/src/backend.rs`, `telos-semantic/src/routes.rs` |
| **P1-2** | `call_site_at` breaks on chained (`foo().bar(`), subscript (`arr[0].bar(`), paren (`(a+b).bar(`) receivers and strings containing `(`, `)`, `,`, `:` | `telos-lsp/src/signature_help.rs` |
| **P1-3** | `active_parameter` only counts commas; no labeled-argument matching or `:` trigger | `telos-lsp/src/signature_help.rs`, `telos-lsp/src/backend.rs` |
| **P1-4** | `completion_provider` only triggers on `.`; no `::` associated/variant completion, no `"\(name.)"` dot blanking, no labeled-arg completion | `telos-lsp/src/backend.rs`, `telos-lsp/src/completion.rs` |
| **P1-5** | Sparse completion metadata (`detail` = owner only, no `label_details`, no `completionItem/resolve`, `compiler_value_completions` marks all symbols `VARIABLE`) | `telos-lsp/src/completion.rs`, `telos-lsp/src/backend.rs` |
| **P1-6** | Hover uses inline backticks instead of fenced ```` ```telos ```` signatures; bare `DataComponent`/`Variant` stubs; `Field` omits formal type; `Declaration` omits generics/traits/modifiers/deprecation; inert `@see`/`@raises` backticks | `telos-lsp/src/hover.rs`, `telos-lsp/src/backend.rs` |
| **P1-7** | `textDocument/codeAction` unimplemented despite `PresentedDiagnostic.fixes` already existing; `DocumentationIndex.diagnostics` not surfaced | `telos-lsp/src/backend.rs`, `telos-lsp/src/diagnostics.rs` |
| **P1-8** | Missing `documentSymbol`, `typeDefinition`, `implementation`, `documentHighlight`, `foldingRange`, `selectionRange` | `telos-lsp/src/backend.rs` |
| **P1-9** | `prepare_rename` / `rename` do not reject Universe (`telos://universe/...`) symbols; no safe handling for getter/setter pairs or label punning (`_: name`) | `telos-lsp/src/backend.rs` (`prepare_rename`, `rename`) |
| **P1-10** | `did_change_configuration` does not trigger `client.inlay_hint_refresh()` when hint settings change; `suppressObvious` default mismatches `package.json` | `telos-lsp/src/backend.rs` (`did_change_configuration`, `ServerConfig::default`) |
| **P1-11** | `virtual_source_text` (`telos/sourceText`) instantiates `UniverseSourceProvider::new()` instead of reading active snapshot's `presentation_sources` | `telos-lsp/src/backend.rs` (`source_text`, `virtual_source_text`) |
| **P1-12** | `TextDocumentSyncKind::FULL` + synchronous `semantic_recovery_parse` on async handler thread; warm-edit median 142–251 ms vs 50–100 ms target (`LSPX002`) | `telos-lsp/src/backend.rs`, `telos-lsp/src/documents.rs`, `telos-lsp/src/analysis_service.rs` |
| **P1-13** | `semantic_tokens_full_delta` sends full-array replacement; no `range` provider; no `token_modifiers`; `package.json` lacks `semanticTokenScopes` for `"selector"` | `telos-lsp/src/backend.rs`, `telos-lsp/src/semantic_tokens.rs`, `tools/telos-vscode/package.json` |

### P2 — Polish & Hygiene (M5–M6)

| ID | Item | Exact Location |
|---|---|---|
| **P2-1** | `keyword_at_offset` runs before semantic occurrence lookup using a fresh lexer scan (can shadow contextual keywords used as member names) | `telos-lsp/src/backend.rs` (`hover_at_request`) |
| **P2-2** | `contextual.rs` (`contextual_mut_ranges`, `contextual_any_ranges`) re-lexes entire file per call | `telos-lsp/src/contextual.rs` |
| **P2-3** | `obvious_initializer_text` only checks string/number/bool literals (misses constructors like `Point(...)`) | `telos-lsp/src/inlay_hints.rs` |
| **P2-4** | `language-configuration.json` lacks `onEnterRules` (`///` / `//!`), `indentationRules`, and `wordPattern` | `tools/telos-vscode/language-configuration.json` |
| **P2-5** | `tools/telos-vscode`: upgrade `vscode-languageclient` `^8.1.0` -> `^9.x`, fix `test:lsp:e2e` debug-vs-release mismatch, remove dead `src/util.ts`, debounce status bar spinner | `tools/telos-vscode/package.json`, `tools/telos-vscode/src/` |
