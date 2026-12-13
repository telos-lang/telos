# Ticket 14 — T1 canonical owner lookup

Baseline 2419e4ca6 in perf/compiler-optimization, with earlier optimization tickets in the dirty worktree. Debug only. Actual checked-in Universe artifact (SHA-256 recorded in ticket-13.md). No semantic import, wire schema, authority or allocation-budget changes.

## Implementation

1. SemanticWorldValidationView::invocation_signature uses the existing strictly ordered unique callable signature table after its order/shape check. Both behavioral callable presence and rest capture use this exact table. The union with enum, trait and dispatch facts remains unchanged. A test-only scan switch preserves the old comparator.
2. StructuralValidationAuthority::V2Ordered is constructed in validate_inner only after the existing structural validator succeeds. It reuses the proven order of declaration_shells for exact declaration membership, project membership (project is the first ordering component of the stable module, which is the first ordering component of the stable declaration), and shell generic-signature retrieval. All remaining data/enum/signature fallbacks preserve original ordering and predicate semantics. V1 and raw V2 remain scan based; the standalone V1 proof-authority entry is unchanged. No additional heap scratch or ledger charge. Explicit scoped upstream callbacks remain unchanged.
3. Independent test-only scan flags isolate the two optimizations. The full old traversal remains the oracle. The comparison uses validate_inner, not the entire V4 wrapper or import. It includes structural validation and semantic view traversal; excludes decode, module execution authority preamble, class-instantiation validation and native import.

## Measurements

Five alternating pairs in opt14-shell-scale.log: original median 81.437791 ms, combined 31.109583 ms (2.62x); all pairs win. 425 actual shell lookups: 0.889792 vs 0.106959 ms. 2953 actual signature lookups: 38.298958 vs 1.015791 ms. The earlier signature-only run had noisy whole-view measurements and should not be used to claim a whole-stage speedup.

Eight rotating four-arm trials in opt14-attribution.log (medians):

| Arm | Validation view ms |
|---|---:|
| Original scans | 85.718375 |
| Signature binary search only | 84.980125 |
| Declaration-shell binary search only | 31.995375 |
| Both | 32.101896 |

The dominant real-work win is the shell lookup change; isolated signature lookup-all is deliberately a dense workload, not the actual invocation count. Combined vs baseline about 2.67x in the attribution run. Shell-only and both are within noise. No whole-command speedup claimed.

Every successful arm used exactly 3,427,124 logical allocation bytes. One-byte-short direct validation-view budget failed with identical error and consumed charge. Swapped shell rows failed before the ordered view with identical first error and charge. Exact and absent declaration lookup, generic signatures, existing and absent project predicates were compared against scan for the real world. Signature lookup of every actual key matched the scan.

First-slice hostile_matrix_test 11/11 and semantic_world_callable_analysis_test 32/32 passed. Current combined regression results recorded separately when confirmed.

## Reproduction

    export CARGO_TARGET_DIR="$HOME/telos-perf-targets/archon-perf-observability-debug"
    cargo test -p telos-compiler-artifact --lib invocation_signature_index_universe_debug -- --ignored --nocapture
    cargo test -p telos-compiler-artifact --test semantic_world_callable_analysis_test --test hostile_matrix_test --test query_allocation_test --test module_world_allocation_test

Remaining: profile actual remaining fallback family lookups, mixed-project scoped callback/error parity, wider allocation tests and observer-off release. T2 scope-independent validation proof is not implemented. Ticket 05 shared decode is deferred: consuming world APIs, immutable shared ownership, exact cumulative budget replay and per-prefix relocation require separate architectural qualification. Do not trade away authority for speed.

## Current combined regression

Final build and the ignored real-artifact attribution test passed. All 45 integration regressions passed: hostile_matrix_test 11/11, semantic_world_callable_analysis_test 32/32, module_world_allocation_test 1/1, query_allocation_test 1/1. The combined run exited 0. See opt14-current-regression.log. No temporary semantic compile shim was needed for this artifact-only work. Git diff --check passes.
