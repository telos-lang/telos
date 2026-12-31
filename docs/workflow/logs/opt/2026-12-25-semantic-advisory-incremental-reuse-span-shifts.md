# Semantic advisory incremental reuse across span-only relinks

- **Date**: 2026-12-25
- **Status**: `MEASURED_VERIFIED`
- **Subsystem**: `telos-semantic` (`src/session.rs`)
- **Build configuration**: `cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture`

## Summary

Two issues forced `SemanticUpdateAdvisory` to fall back to a full 18-module fixed-point solve (`162.84 ms`) on `span_shift_comment_cli`:

1. **`QueryKey::LinkedInterface(m)` bailout (`telos-semantic/src/session.rs:13999`)**:
   - Any `QueryKey::LinkedInterface(_)` recompute unconditionally set `allow_incremental_advisory = false`, even when `linked_interface_changed.is_empty()` (i.e., only source spans shifted during relink).
   - Guarded it with `if linked_interface_changed.is_empty() { incremental_dirty_modules.insert(m.clone()); } else { allow_incremental_advisory = false; break; }`.
2. **Over-strict `interprocedural_unchanged` check (`telos-semantic/src/session.rs:21890`)**:
   - Comparing `local_param_facts == cache.parameter_facts` directly failed on a 4-entry `provenance` cap tie-break (`shape`, `literal`, and `confidence` were identical across all 86 parameter facts).
   - Comparing `per_module_contributions` rejected incremental reuse when `CliGroupBuilder::build` emitted a redundant `String` contribution slot for `IndexedDict::insert(_, for:)[1]` even though the joined workspace `local_param_facts` stayed semantically identical (`Union([String, Symbol])`).
   - Updated the gate to compare `(shape, literal, confidence)` on joined `local_param_facts` alongside `local_converged` and `per_module_pre_solver_summaries`, and stored the dirty modules' updated `per_module_contributions` into `updated_cache` so future edits remain exact.

## Measured Results (`packages/cli`, 19 files, 18 modules, 253 callables)

| Scenario | Before advisory fix (task-183) | After advisory fix (task-233) | Delta |
| --- | ---: | ---: | ---: |
| `span_shift_comment_cli` total | `403.97 ms` | `286.99 ms` | `-116.98 ms` (`-29.0%`) |
| `span_shift_comment_cli` `SemanticUpdateAdvisory` | `163.32 ms` | `35.90 ms` | `-127.42 ms` (`-78.0%`) |
| `warmup_comment` | `74.98 ms` | `77.24 ms` | Noise |
| `comment_only_cli` | `76.02 ms` | `78.30 ms` | Noise |

Cumulative `span_shift_comment_cli` delta across the session: `471.08 ms` → `286.99 ms` (`-184.09 ms`, `-39.1%`).

## Verification

- Rebuilt `target/release-fast/telos-lsp` (sha256: `ca9944efb19b99002872f85235b08e07427aeab5f84f9f4ae4063f2ea87aa08c`).
- Serial regression suite passed (`251/251`, `0` failed):
  - `telos-semantic --lib semantic_shard`: 8 passed
  - `telos-semantic --lib body_dispatch_block_attribution_preserves_other_terminal_reasons`: 1 passed
  - `telos-semantic --test session-indexer-match`: 1 passed
  - `telos-lsp --lib`: 105 passed
  - `telos-lsp --test ide_experience_regression`: 45 passed
  - `telos-lsp --test integration`: 73 passed
  - `telos-lsp --test module_navigation -- --test-threads=1`: 6 passed
  - `telos-lsp --test workspace_indexing`: 5 passed
  - `telos-lsp --test compiler_parity`: 4 passed
  - `telos-lsp --test imported_binding_resolution`: 2 passed
  - `telos-lsp --test scan_publication`: 1 passed
