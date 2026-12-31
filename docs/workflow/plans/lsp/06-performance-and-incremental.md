# 06 — Performance, Incremental Engine & Latency Budgets

**Priority:** M1 (`P0-8`, `P0-9`, `P0-10`) / M5 (incremental sync & worker parsing) / M6 (sub-50 ms SLOs)  
**Primary Files:** `telos-lsp/src/analysis_service.rs`, `telos-lsp/src/backend.rs`, `telos-lsp/src/documents.rs`, `telos-lsp/src/line_index.rs`, `telos-lsp/src/perf.rs`, `telos-semantic/src/snapshot.rs`, `telos-semantic/src/editor.rs`  
**Aligned Campaign:** [`../optimization/ide/inference/README.md`](../optimization/ide/inference/README.md) (`LSPX002`)

---

## 1. Measured Baseline & End-to-End Latency Budgets (`LSPX002`)

### 1.1 Warm-Edit Type-Hint Refresh (Stdio Release Benchmarks)

| Workload | Original Median | Current Median | Current p95 | Target Median | Target p95 | Remaining Gap |
|---|---:|---:|---:|---:|---:|---:|
| One method warm edit | 310 ms | 142 ms | 148 ms | **50 ms** | **100 ms** | 92 ms |
| Same edit w/ 64 sibling methods | 341 ms | 168 ms | 196 ms | **60 ms** | **110 ms** | 108 ms |
| Isolated `Rational.gcd` | 344 ms | 173 ms | 234 ms | **75 ms** | **130 ms** | 98 ms |
| Semver package | 413 ms | 251 ms | 345 ms | **100 ms** | **180 ms** | 151 ms |

Current phase breakdown on the one-method warm edit:
- **Pre-batch wait (`INTERACTIVE_DELAY` + transport):** ~15 ms
- **Semantic analysis -> publication -> refresh:** ~127 ms *(primary bottleneck — `LSPX002` focus)*
- **Post-refresh `inlayHint` query:** 0.19 ms

### 1.2 Interactive Request Budgets (p95 Target)

| Request | Target p95 | Execution Constraint |
|---|---:|---|
| `didChange` handler | **< 2 ms** | Incremental text apply + cancel + enqueue only (zero full parse on async thread) |
| `hover` / `gotoDefinition` / `documentSymbol` | **< 10 ms** | Strictly non-blocking read of pinned `Arc<SemanticSnapshot>` |
| `completion` (`.` / `::` / lexical) | **< 25 ms** | Bounded `wait_for_exact_source` (<= 250 ms cap) + zero `TypeStore::clone()` |
| `signatureHelp` | **< 15 ms** | Cached lexer/AST call-site scan + direct route lookup |
| `semanticTokens/range` | **< 5 ms** | Viewport slice of cached `(revision, generation)` tokens |

---

## 2. Immediate Hot-Path Fixes (M1 — Zero Soundness Risk)

### 2.1 `P0-8` — Eliminate O(callables x expressions) Linear Scan in `formal_fact_for_site`
- **Location:** `telos-semantic/src/snapshot.rs` (`formal_fact_for_site`).
- **Problem:** Every invocation iterates linearly over `module.attachments.values()` scanning `formal_bindings` and `formal_expressions` for a matching `SourceSiteId`. Called per binding in `type_hints` and on every hover/receiver query, turning a 200-binding file into O(N^2) work.
- **Concrete Fix:**
  - Add a compact reverse index on `ModuleSourceIndex` (built once inside `ModuleSourceIndex::from_structure_and_attachments` during shard publication):
    ```rust
    pub enum FormalSiteRef {
        Binding(BindingId),
        Expression(ExpressionId),
    }
    // Sorted Vec/Arc slice binary-searched by SourceSiteId in O(log N),
    // avoiding HashMap per-module heap overhead.
    site_to_formal: Arc<[(SourceSiteId, CallableId, FormalSiteRef)]>,
    ```
  - `formal_fact_for_site` becomes a single `binary_search_by_key(&site, |(s, _, _)| s)` + direct `BTreeMap` lookup in `CallableAnalysis` — O(log N) instead of O(callables x expressions).

### 2.2 `P0-9` — Eliminate `TypeStore::clone()` on Every Completion Request
- **Location:** `telos-semantic/src/editor.rs` (`trait_members_for_alternative`, `conditional_members_for_alternative`).
- **Problem:** Calls `self.snapshot.store.as_ref().clone()` on every completion request just to test trait/conditional member applicability. For a workspace with Universe + package types, cloning the entire `TypeStore` allocates megabytes on every `.` keystroke.
- **Concrete Fix:**
  - Refactor applicability checking to borrow `&TypeStore` read-only (using a tiny local substitution/unification overlay `SmallVec`/`HashMap<TypeVarId, TypeId>` for transient generic instantiation rather than mutating/cloning the global interner).
  - Assert zero `TypeStore` clones in completion microbenchmarks.

### 2.3 `P0-10` — Fix `line_index_cache` Memory Leak, ABA Hazard & Redundant `String` Copy
- **Locations:** `telos-lsp/src/backend.rs` (`line_index_cache`), `telos-lsp/src/line_index.rs` (`LineIndex`).
- **Problems:**
  1. `line_index_cache` is an unbounded `BTreeMap<(ModuleId, usize, usize), Arc<LineIndex>>` keyed by `(module, text.as_ptr() as usize, text.len())` — it never evicts old revisions (unbounded memory growth over a session) and suffers an **ABA hazard** if a freed `Arc<str>` address is reused by a new string of equal length.
  2. `LineIndex` owns a full `text: String` copy of the file instead of sharing `Arc<str>`, doubling memory for every cached module.
- **Concrete Fix:**
  1. Change `LineIndex` to store `text: Arc<str>` (zero-copy construction from `DocumentStore` and `SemanticSnapshot::presentation_sources`).
  2. For open documents, read `Arc<LineIndex>` directly from `DocumentStore` (already kept in sync with the open buffer).
  3. Replace the global `BTreeMap` with a bounded per-module single-slot cache `HashMap<ModuleId, (Arc<str>, Arc<LineIndex>)>` checked via `Arc::ptr_eq(&cached_text, &text)` — holding the `Arc<str>` makes ABA mathematically impossible and bounds memory strictly to `O(modules)`.

---

## 3. Transport, Buffer & Worker Scheduling Optimizations (M5)

### 3.1 Switch to `TextDocumentSyncKind::INCREMENTAL`
- **Current State (`P1-12`):** `TextDocumentSyncKind::FULL` sends the entire file over JSON-RPC on every keystroke, replaces the buffer wholesale, and rebuilds `LineIndex::new` from scratch.
- **Target Design:**
  - Advertise `TextDocumentSyncKind::INCREMENTAL`.
  - In `DocumentStore::apply_changes`, apply each `TextDocumentContentChangeEvent` UTF-16 range directly to the buffer, recording `ByteEditDelta { old_start, old_end, new_len }` (also feeding `05-inlay-hints-and-semantic-tokens.md`'s zero-flicker hint remapper).
  - Update `LineIndex` incrementally: only recompute `line_starts` from `edit.start_line` onward (O(lines_after_edit) integer additions on same-line edits, zero full-file UTF-8/UTF-16 rescan).

### 3.2 Offload `did_change` Recovery Parsing Off the Async Transport Thread
- **Current State:** `Backend::did_change` runs `parser::parse` + `semantic_recovery_parse` synchronously on the Tokio LSP handler thread before returning, which can parse a broken file twice per keystroke and stall concurrent `hover`/`completion` requests.
- **Target Design:**
  - `did_change` only: (1) applies incremental text edit, (2) bumps `SourceRevision`, (3) increments the cancellation epoch (`cancel_token`), and (4) enqueues the dirty `(uri, revision, Arc<str>)` onto the `telos-lsp-analyzer` worker — completing in **< 2 ms**.
  - Move `semantic_recovery_parse` onto the analyzer worker (and compute on-demand in `completion`/`signatureHelp` only if the worker hasn't parsed the latest revision yet).

### 3.3 Adaptive Coalescing & Focused-File Priority
- **First-Keystroke Responsiveness:** When the worker is idle, dispatch the first edit immediately (or after a minimal 4–6 ms burst check) instead of unconditionally sleeping `INTERACTIVE_DELAY` (12 ms); coalesce subsequent keystrokes arriving during an active burst.
- **Active-Document Priority:** Always analyze and publish the focused open document(s) ahead of background workspace scan batches (`WorkspaceScanState`) so hints and completions never wait behind cold workspace indexing.

---

## 4. Semantic Incremental Early Cutoff (M6 — Aligned with `LSPX002`)

Coordinate directly with [`../optimization/ide/inference/README.md`](../optimization/ide/inference/README.md) to close the ~127 ms analysis-to-refresh window down to **<= 35 ms**:

1. **Baseline Signature Stability (`baseline-signatures.md`):**
   - Measure which module/type/callable signatures `SemanticWorkspaceSession` currently rebuilds on a body-only edit.
   - Skip re-forming and re-hashing unchanged signatures when only a callable body token span changed.
2. **Body-Local Invalidation (`body-invalidation.md`):**
   - When an edit stays strictly inside one callable's body range and its declared signature + inferred return contract (if unannotated) are unchanged, re-check **only that callable** — zero sibling methods, zero downstream modules.
   - Verify with fresh-session equivalence tests (bit-for-bit identical types, diagnostics, source sites, and route selections).
3. **Two-Phase Publication (`hint-publication.md`):**
   - If tracing shows post-check workspace passes dominate the 127 ms window, publish the active module's updated `ModuleSourceIndex` + `CallableAnalysis` first (unblocking inlay hints, hover, and completion) before running slower cross-module workspace diagnostic passes.
4. **Universe Permanence & Package-Level Blockers (`universe-publication.md`):**
   - Guarantee Universe modules (`ProjectIdentity::Universe`) are frozen once at startup and incur 0 ms re-validation on user edits.
   - Resolve the two tracked `LSPX002` package-level first-publication blockers:
     1. `derive_reclassification` creating a synthetic duplicate of `telos://universe/diagnostic` when a package marker arrives in batch 2.
     2. Tolerant linker runtime cycle omitting the `Universe.any` linked row in Measure/Ecom.

---

## 5. Observability & CI Regression Guardrails

- **Expose `telos/serverStats`:** Surface `PerfCounters::snapshot()` (already tracking 38 atomic counters in `telos-lsp/src/perf.rs`) plus `SourceIndexUpdateStats` to the VS Code status bar / diagnostic dump command (`telos.showServerStats`).
- **Zero-Scan-Unit CI Invariants:** Assert on single-body warm edits:
  - `source_workspace_scan_units == 0`
  - `reference_workspace_scan_units == 0`
  - `formal_workspace_scan_units == 0`
- **Automated Latency Benchmarks:** Track the 4 `LSPX002` stdio warm-edit workloads plus completion/hover p95 microbenchmarks in CI so performance regressions are caught before merge.
- **Soundness Rule:** Never weaken semantic assertions, proofs, route specificity checks, or fresh-session equivalence to chase latency.
