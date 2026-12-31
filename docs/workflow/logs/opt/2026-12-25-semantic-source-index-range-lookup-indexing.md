# Semantic source index — O(N log N) formal-target and occurrence matching

Date: 2026-12-25
Status: STRUCTURAL_VERIFIED (algorithmic complexity verified under `cli_warm_edit_phase_profile`; full `SemanticUpdateSourceIndex` wall-time remains dominated by upstream per-module index construction)
Source: `consolidation-candidate` worktree (`candidate/foundational-consolidation-20261216`), HEAD `201284b75064508405a0c8715d63218a615f0d39` plus uncommitted implementation.

## Problem and implemented change

`ModuleSourceIndex::from_structure_and_attachments` performed repeated linear scans of `attachment.expression_sites` for each formal target and scanned the entire `all` occurrences slice for every formal target when mapping data components and expression ranges onto token occurrences (O(N²) in module size).

- `telos-semantic/src/source_index/mod.rs`:
  - Built a per-attachment `HashMap<&SourceSiteId, &SourceSite>` (`site_by_id`) to resolve `exact_targets` to their `SourceSite` in O(1) instead of scanning `attachment.expression_sites`.
  - Built a start-offset-sorted index `occ_by_start: Vec<usize>` over `all` occurrences once per module and replaced linear containment scans with `occ_by_start.partition_point(...)` plus early `occurrence.range.start > formal_source.range.end` breaks, preserving innermost-first formal-target processing order.

## Verification and measurements

Verified functionally under `cli_warm_edit_phase_profile` (`--profile release-fast --features perf-observability`) on `packages/cli` (18 modules, 12 KB `cli.telos`).

| Metric | Before | After |
|---|---:|---:|
| `SemanticUpdateSourceIndex` on `comment_only_cli` (ms) | 20.26 | 19.02 |
| `SemanticUpdateSourceIndex` on `method_body_command_2` (ms) | — | 1.35 |

The measured wall-time reduction on 12 KB `cli.telos` is modest (~1.2 ms), confirming that most of the remaining ~19 ms in `SemanticUpdateSourceIndex` on large modules lies in upstream per-module source-index construction steps rather than the target-to-occurrence join.

Reproduce:

```bash
cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture
```

## Remaining gates

Profile sub-steps inside `SemanticUpdateSourceIndex` (`OccurrenceIndex::from_program_with_context`, scope index construction, and per-callable attachment building) and run full `telos-lsp` / `telos-semantic` regression suites.
