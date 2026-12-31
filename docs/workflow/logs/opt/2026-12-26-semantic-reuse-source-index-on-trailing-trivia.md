# Reuse `ModuleSourceIndex` on trailing trivia/comment edits

- **Date**: 2026-12-26
- **Status**: `MEASURED_VERIFIED`
- **Subsystem**: `telos-semantic` (`src/session.rs`)
- **Build configuration**: `cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture`

## Summary

Previously, `source_index_rebuild_modules` (`telos-semantic/src/session.rs:13797`) unconditionally included every module in `changed_modules`, causing trailing comment/whitespace edits on `cli.telos` (12 KB) to spend `~17 ms` rebuilding `ModuleSourceIndex` and re-running its `query_source_structure` / `query_source_formal_attachment` DB updates even when zero tokens or source ranges changed.

Added `same_tokens_up_to_trivia_tail(old, new)`:
- Walks both inputs with `telos_ast::Lexer` skipping `Token::Newline` / `Token::Eof`.
- Verifies every non-trivia token matches `(start, end, discriminant)` with no lexer errors.
- Confirms `old.get(..last_end) == new.get(..last_end)` so every interior byte (including strings, block comments, inline comments, and newlines) is identical and only the trailing suffix after the final token differs.
- Guards reuse with `structural_work_modules.is_empty() && removed_modules.is_empty() && !recomputed_modules.contains(module) && linked_interface_changed.is_empty()`.
- `DocumentationIndex` remains independently gated on `changed_modules`, so doc-comment updates are unaffected.

## Measured Results (`packages/cli`, 19 files, 18 modules, 253 callables)

| Scenario | Before (task-270) | After (task-323) | Delta |
| --- | ---: | ---: | ---: |
| `warmup_comment` total | `69.34 ms` | **`48.68 ms`** | `-20.66 ms` (`-29.8%`) |
| `warmup_comment` `SemanticUpdateSourceIndex` | `17.15 ms` | `< 0.5 ms` | Dropped out of top 25 |
| `comment_only_cli` total | `71.45 ms` | **`50.07 ms`** | `-21.38 ms` (`-29.9%`) |
| `comment_only_cli` `SemanticUpdateSourceIndex` | `17+ ms` | `< 0.5 ms` | Dropped out of top 25 |
| `method_body_command_2` total | `76.48 ms` | `79.99 ms` | Noise (code edit rebuilds index) |
| `span_shift_comment_cli` total | `268.87 ms` | `272.66 ms` | Noise (shifted spans rebuild index) |

Cumulative session totals vs. pre-session baseline:
- `comment_only_cli`: `103.59 ms` → **`50.07 ms`** (`-53.52 ms`, `-51.7%`)
- `method_body_command_2`: `92.64 ms` → **`76.48–79.99 ms`**
- `span_shift_comment_cli`: `490.96 ms` → **`268.87–272.66 ms`** (`-44.5%`)

## Verification

- `cli_warm_edit_phase_profile`: `1 passed; 0 failed` (`task-323`).
- Rebuilt `target/release-fast/telos-lsp` (sha256: `4f49da5d147f97fb070aa5093fd4bede9383720e4963476d2cc9569014671a62`).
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
