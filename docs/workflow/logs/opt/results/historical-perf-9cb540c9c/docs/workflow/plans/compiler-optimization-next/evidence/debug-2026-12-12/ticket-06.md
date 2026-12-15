# Ticket 06 — Retained structural selection and contribution diff

Baseline: 2419e4ca6 in perf/compiler-optimization; earlier tickets 03, 08 and 09 present in the same dirty worktree. Debug only. Five alternating paired runs compare the old selection/diff control flow and candidate in the same test process, excluding parsing, initial shard construction and downstream semantic update. The old path is reconstructed with the original full traversal and public constructors; both arms use the same ticket 08 implementation.

| Untouched modules | Body padding per function | Original ms | Candidate ms | Hash calls | Copied bytes | Range deletions | Compared pairs | Fingerprint entry visits |
|---:|---:|---:|---:|---|---|---|---|---|
| 1 | 16 | 0.082667 | 0.038084 | 3 -> 1 | 336 -> 20 | 10 -> 1 | 2 -> 1 | 54 -> 6 |
| 32 | 16 | 1.698417 | 0.090041 | 34 -> 1 | 9512 -> 20 | 258 -> 1 | 33 -> 1 | 1542 -> 6 |
| 256 | 16 | 13.207916 | 0.694125 | 258 -> 1 | 75816 -> 20 | 2050 -> 1 | 257 -> 1 | 12294 -> 6 |
| 256 | 256 | 21.311625 | 0.675417 | 258 -> 1 | 567336 -> 20 | 2050 -> 1 | 257 -> 1 | 12294 -> 6 |

Each unchanged module has eight function declarations. One edited function is fixed across runs. Map selection and retirement discovery each still visit 257 keys in the largest case. The counter for fingerprint entries counts visits by the changed/removed-key passes; it does not count route comparisons, BTreeMap comparison operations or allocator activity. Copied bytes describe the initial structural hash source copy, not total memory traffic. Do not interpret these as total retained update latency or allocations.

## Authority

- The complete merged production delta remains the unchanged-shard reuse authority. Complete-input callers retain the old whole-source hash equality check.
- Fingerprint computation is bound to the exact parsed unit and private constructor; no new fingerprint algorithm or externally supplied authority.
- Selection records every replacement and addition; retirement discovery uses actual current and previous keys. Shared immutable shard pairs are skipped. Replacements with unchanged structural hash still enter the contribution diff.
- Full traversal is retained as test-only differential oracle; catalog root refresh and query currentness checks are unchanged.
- No persistent-map migration.

## Qualification

Passed: structural_selection_delta_matches_full_diff; structural_selection_delta_debug_scale; failed_module_update_retains_its_pending_semantic_delta; removed_module_is_not_resurrected_after_failed_remove_and_readd; repeated_failed_module_updates_retry_to_cold_equivalent_publication; budget_exhaustion_retains_all_module_changes_for_retry.

The test-only compile shim for the two missing data_semantics arguments was applied only in the optimization worktree, restored by a shell EXIT trap after each build. Unit test build 67s. No release build. The production module-delta integration test includes exact counter assertions; see its separate log if present.

## Reproduction on a buildable baseline

    export CARGO_TARGET_DIR="$HOME/telos-perf-targets/archon-perf-observability-debug"
    cargo test -p telos-semantic --lib --features perf-observability structural_selection_delta_matches
    cargo test -p telos-semantic --lib --features perf-observability structural_selection_delta_debug_scale -- --ignored --nocapture
    cargo test -p telos-semantic --lib --features perf-observability session::publication_tests
    cargo test -p telos-semantic --test semantic --features perf-observability production_module_delta_body_edit_reuses_structural_world

Remaining: whole retained-update scaling with actual workspace mutations, allocation measurements, wider source/provenance and recovery matrix, reconciled buildable baseline and observer-off release qualification.

## Production module-delta regression

PASS: semantic::incremental::recomputation_metrics::production_module_delta_body_edit_reuses_structural_world (3.80s; 78s debug build). Its original assertions on linked work, retained shard pointer identity and untouched callable computation revisions remain intact. New assertions require exactly one hash, one compared shard pair, only the changed source's bytes copied, and a nonzero body-range deletion count. The original export file was confirmed byte-identical to HEAD after the shim was restored.
