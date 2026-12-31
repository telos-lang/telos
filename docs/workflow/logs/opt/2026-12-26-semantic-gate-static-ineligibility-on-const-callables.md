# Gate `static_ineligibility` on `declares_const_callable`

- **Date**: 2026-12-26
- **Status**: `MEASURED_VERIFIED`
- **Subsystem**: `telos-semantic` (`src/session.rs`, `src/static_callable.rs`)
- **Build configuration**: `cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture`

## Summary

Inside `SemanticUpdateStaticDefinitions`, `telos-semantic/src/session.rs:14818` previously called `crate::static_callable::static_ineligibility(&static_callable_programs, ...)` unconditionally on every warm edit. That function runs a fixed-point loop over the entire `StaticCallableProgramTable` (including Universe and package entries), even when `declares_const_callable` is `false` and the surrounding loop immediately skips every entry whose contract is not `StaticCallContract::DeclaredConst`.

Wrapping the call and loop in `if declares_const_callable { ... }` skips the full-table fixed-point traversal whenever no analyzed source callable is declared `const`.

## Measured Results (`packages/cli`, 19 files, 18 modules, 253 callables)

| Scenario | Before (task-233) | After (task-270) | Delta |
| --- | ---: | ---: | ---: |
| `warmup_comment` total | `77.24 ms` | `69.34 ms` | `-7.90 ms` (`-10.2%`) |
| `warmup_comment` `SemanticUpdateStaticDefinitions` | `7.70 ms` | `3.58 ms` | `-4.12 ms` (`-53.5%`) |
| `comment_only_cli` total | `78.30 ms` | `71.45 ms` | `-6.85 ms` (`-8.7%`) |
| `comment_only_cli` `SemanticUpdateStaticDefinitions` | `7.71 ms` | `3.59 ms` | `-4.12 ms` (`-53.4%`) |
| `method_body_command_2` total | `93.90 ms` | `76.48 ms` | `-17.42 ms` (`-18.6%`) |
| `method_body_command_2` `SemanticUpdateStaticDefinitions` | `8.38 ms` (task-183) | `4.01 ms` | `-4.37 ms` (`-52.1%`) |
| `span_shift_comment_cli` total | `286.99 ms` | `268.87 ms` | `-18.12 ms` (`-6.3%`) |
| `span_shift_comment_cli` `SemanticUpdateStaticDefinitions` | `10.74 ms` | `6.55 ms` | `-4.19 ms` (`-39.0%`) |

## Verification

- `cli_warm_edit_phase_profile`: `1 passed; 0 failed` (`task-270`).
- Rebuilt `target/release-fast/telos-lsp` (sha256: `48c44ddb316cd22e766416183916e4c3426f822af76c71cfd1e206484e592f5e`).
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
