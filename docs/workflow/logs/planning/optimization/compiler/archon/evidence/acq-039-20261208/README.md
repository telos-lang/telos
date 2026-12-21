# ACQ-039 provider-avoidance and stabilization evidence

## Scope

This evidence covers actual `CallableBody` provider bypass and fail-closed fallback, the ACQ-038 reconstruction invariant, and branch stability. It does not qualify persistent or cross-process acquisition.

## Query-boundary evidence

`acquisition-tests.log` records seven passing detached-candidate tests. A valid candidate records one `CallableBodyAcquiredPriorValue` event, no provider invocation, and no recompute. Invalid product, missing authority, stale input, and stale aggregate-only authority each fall back to one provider invocation and one recompute without partial acquisition publication. Current aggregate-only authority acquires successfully with no provider call.

`acquisition-tests-first-attempt.log` retains the initial stale-source test failure. That assertion expected the semantic product fingerprint to change when the source literal changed. The corrected test checks that the query input fingerprint changed while the product may remain equal; `acquisition-tests.log` contains the passing rerun.

## Reconstruction invariant

`roundtrip-test-final.log` records the final 1/1 fresh-store roundtrip pass. After restoring source-only fields, the recovered body's stored dependency fingerprint equals a fresh product-fingerprint recomputation and the producer fingerprint.

## Ecom W1/E1 results

`ecom-w1-e1-validation.json` summarizes six passing probes with detailed reports. W1 and E1 each preserve exact frontiers of 55, 95, and 69 rows and fingerprint-only authority counts of 45, 51, and 33. Body fingerprints, frontier, source and formal attachments, expression and binding identities, and shadow publication all match.

The reports contain whole-process provider invocation totals of 1183 for W1 and 329 for E1. These are calls made by each complete build; they do not show that a shadow-installed candidate skipped the provider. The query-boundary tests establish provider avoidance directly.

## Stability checks

- `feature-off-semantic-check.log`: passed.
- `feature-off-archon-check.log`: passed.
- `perf-observability-archon-build.log`: passed.
- `debug-binary.sha256`: final debug Archon SHA-256.
- `ordinary-ecom.json` and its stdout/stderr logs: isolated Ecom check passed with all three diagnostic environment variables unset.
- `telos-semantic-lib-suite.log`: 811 passed, 0 failed.
- `git-diff-check-final.log`: scoped whitespace check passed.
- `universe-before.sha256`, `universe-after-builds.sha256`, `retained-universe-before.sha256`, and `retained-universe-after.sha256`: repository and retained Universe hashes are unchanged.
- `status-after.txt`: worktree snapshot at the end of the ACQ-039 qualification run, before commits `626f25011616379a8d161a4b21bd8d47f01e6470` and `8a6f3070267a750cb7d5448fd75d1e62504b2790` were created.

No release build or release performance measurement was run.

## Explicit limits

ACQ-038 still relies on copied producer dependency authority in its shadow receiver. These checks do not establish receiving-generation dependency reconstruction, persistent storage, cross-process transport, acquisition economics, or production cache policy. See planned tickets ACQ-040 through ACQ-044.
