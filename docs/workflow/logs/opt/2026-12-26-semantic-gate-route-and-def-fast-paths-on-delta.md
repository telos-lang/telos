# Gate untouched module routes and retained definitions on `contribution_delta`

- **Date**: 2026-12-26
- **Status**: `MEASURED_VERIFIED`
- **Subsystem**: `telos-semantic` (`src/session.rs`)
- **Build configuration**: `cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture`

## Summary

Inside `SemanticUpdateCallableSignatures`, both `can_skip_untouched_module_routes` (`telos-semantic/src/session.rs:7646`) and `fast_validate_retained_defs` (`telos-semantic/src/session.rs:7751`) previously required `callable_signature_work.is_empty()`.

On body-only edits such as `method_body_command_2`, `callable_signature_work` is populated with read-prerequisites of edited callable bodies (63–76 entries on `packages/cli`) even when zero signatures actually changed, disabling both fast paths.

Relaxed both guards to check `contribution_delta.callable_signatures.is_empty() && contribution_delta.callable_signatures_removed.is_empty()` instead of `callable_signature_work.is_empty()`, while keeping `!rebuilding_inherent_definitions.contains(&definition.callable)` and `self.db.validate_ready(&def_key)` checks on retained definitions.

## Measured Results (`packages/cli`, 19 files, 18 modules, 253 callables)

| Scenario | Before | After (`task-356`) | Delta |
| --- | ---: | ---: | ---: |
| `method_body_command` `SemanticUpdateCallableSignatures` | `9.38–10.04 ms` | **`8.03 ms`** | `-1.35–2.01 ms` |
| `method_body_command_2` `SemanticUpdateCallableSignatures` | `9.22–10.34 ms` | **`7.78 ms`** | `-1.44–2.56 ms` |
| `method_body_command_2` total | `79.99 ms` | **`76.70 ms`** | `-3.29 ms` |
| `warmup_comment` total | `48.68 ms` | `50.27 ms` | Noise |
| `comment_only_cli` total | `50.07 ms` | `50.83 ms` | Noise |
| `span_shift_comment_cli` total | `272.66 ms` | `274.87 ms` | Noise |

## Verification

- `cli_warm_edit_phase_profile`: `1 passed; 0 failed` (`task-356`).
- Rebuilt `target/release-fast/telos-lsp` (sha256: `f8a7b305f9baf050fb1b833921b9833e1cef393f5174987d5bcf53480525ba79`).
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
