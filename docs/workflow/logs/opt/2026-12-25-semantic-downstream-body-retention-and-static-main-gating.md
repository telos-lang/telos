# Semantic downstream body retention and static-`<main>` gating

- **Date**: 2026-12-25
- **Status**: `MEASURED_VERIFIED`
- **Subsystem**: `telos-semantic` (`src/session.rs`)
- **Build configuration**: `cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture`

## Summary

1. **Downstream `participating_bodies` retention (`telos-semantic/src/session.rs:13166`)**:
   - Previously, `participating_bodies` excluded every callable in `semantic_work_modules`, forcing all unchanged callables in `cli.telos` through `module_body_callables.difference(&participating_bodies)` and `SemanticBodySessionRevalidation` even on comment-only edits.
   - Added `can_retain_semantic_work_module_bodies` (`structural_work_modules`, `removed_modules`, `callable_body_work`, `contribution_delta.callable_bodies`, and `contribution_delta.callable_signatures` all empty) combined with `!module_static_bindings_changed_modules.contains(callable.module())`, so unchanged complete bodies stay in `participating_bodies` and are skipped when their dependency edges remain clean.
2. **Static-`<main>` refresh gating (`telos-semantic/src/session.rs:14389, 15538`)**:
   - Gated the second `<main>` check loop inside `SemanticUpdateStaticDefinitions` behind `needs_main_static_refresh` (cold load, structural edits, removals, `static_values` Arc mutation, or any `QueryKey::StaticConstant(_)` product change recorded during the phase).

## Measured Results (`packages/cli`, 19 files, 18 modules, 253 callables)

| Scenario | Without `can_retain` (task-83) | With both edits (task-67) | Delta |
| --- | ---: | ---: | ---: |
| `warmup_comment` | `803.46 ms` (`recomputed_queries=528`) | `74.53 ms` (`recomputed_queries=3`) | `-728.93 ms` |
| `comment_only_cli` | `93.69 ms` (`Downstream=19.39 ms`) | `76.98 ms` (`Downstream=3.12 ms`) | `-16.71 ms` (`-17.8%`) |
| `method_body_command` | `112.74 ms` (post-warmup) | `767.78 ms` (`recomputed_queries=320`) | Deferred cold-load catch-up |
| `method_body_command_2` | `81.14 ms` (`StaticDefs=8.55 ms`) | `82.68 ms` (`StaticDefs=8.15 ms`) | Noise (`+1.54 ms`) |
| `span_shift_comment_cli` | `472.10 ms` | `372.65 ms` | `-99.45 ms` (`-21.1%`) |

### Trade-off / Observation

- Retaining `semantic_work_module` bodies during `warmup_comment` and `comment_only_cli` avoids the redundant cold-load revalidation cascade during comment-only edits, deferring a smaller one-time catch-up (`320` queries vs. `528`) to the first real body edit (`method_body_command`). Steady-state `method_body_command_2` remains ~`81–83 ms`.
- `needs_main_static_refresh` did not materially change `SemanticUpdateStaticDefinitions` (`8.55 ms` vs. `8.15 ms`), indicating the remaining ~`8 ms` in that phase originates earlier than line `15522` (before the second `<main>` check).

## Verification

- Rebuilt `target/release-fast/telos-lsp` (sha256: `7b066d2e216f13dd78bded8c478aac8698b243e35f1f6d5002096d78ad39c844`).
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
