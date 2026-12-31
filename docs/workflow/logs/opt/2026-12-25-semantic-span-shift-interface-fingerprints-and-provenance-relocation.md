# Semantic incrementality — span-free linked-interface diffing and expanded provenance relocation

Date: 2026-12-25
Status: MEASURED_VERIFIED (initial span-shift slice on `packages/cli`; linker span-input short-circuit and remaining provenance bailouts remain open)
Source: `consolidation-candidate` worktree (`candidate/foundational-consolidation-20261216`), HEAD `201284b75064508405a0c8715d63218a615f0d39` plus uncommitted implementation.

## Problem and implemented change

Inserting a comment before a top-level declaration (such as `class Cli<+T> {` in `packages/cli/src/cli.telos`) shifts byte offsets across all subsequent declarations and callable bodies. Two semantic-layer checks treated these span shifts as semantic changes:

1. `linked_interface_changed` in `telos-semantic/src/session.rs` compared `LinkedModuleInterface` values with raw `PartialEq`, which includes route and metadata `SourceRange`s.
2. `relocate_with_mapping` in `telos-semantic/src/checker/provenance.rs` bailed out whenever a cached callable analysis recorded non-empty `observed_import_phases`, `for_iteration_lanes`, or `positional_expansions`, forcing full body re-checks on offset-shifted bodies.

Implemented changes:
- `telos-semantic/src/session.rs`: Switched `linked_interface_changed` to compare span-free `crate::db::fingerprint::linked_interface_product_fingerprint` values rather than raw `LinkedModuleInterface` equality.
- `telos-semantic/src/checker/provenance.rs`: Removed bailouts in `relocate_with_mapping` for `observed_import_phases` (`SourceImportBindingId` stores only `ImportSiteId` + `ImportBindingLocalId`, with no byte offsets), `for_iteration_lanes`, and `positional_expansions`, relocating `source_range` on `for_iteration_lanes` and `positional_expansions` through `map_index`.
- `telos-semantic/tests/semantic_product_request.rs`: Added the `span_shift_comment_cli` scenario (inserting `"// span shift probe\n"` immediately before `"class Cli<+T> {"` in `packages/cli/src/cli.telos`) to `cli_warm_edit_phase_profile`.

## Verification and measurements

Measured on `packages/cli` using `--profile release-fast --features perf-observability` via `cli_warm_edit_phase_profile`.

| Metric | Before | After | Delta |
|---|---:|---:|---:|
| `span_shift_comment_cli` total (ms) | 490.96 | 471.08 | -19.88 ms (-4.0%) |
| `span_shift_comment_cli` `SemanticSnapshotPublication` (ms) | 34.13 | 17.33 | -16.80 ms (-49.2%) |

Reproduce:

```bash
cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture
```

## Remaining gates

`span_shift_comment_cli` still triggers `modules_relinked: 1`, `project_graph_rebuilt: true`, 42 `exact_name_products_recomputed`, 14 `CallableSignature`, and 26 `CallableBody` recomputations due to:
- `same_link_inputs` in `telos-modules/src/session.rs` comparing `old.declarations == next.declarations` and `old.imports == next.imports` (which include `SourceRange`s), bypassing the linker's body-only short-circuit.
- Remaining bailouts in `relocate_with_mapping` (`telos-semantic/src/checker/provenance.rs`) for `!flow.fields.is_empty()`, `interpolation_site.is_some()`, and `trait_dispatch.is_some()`.
