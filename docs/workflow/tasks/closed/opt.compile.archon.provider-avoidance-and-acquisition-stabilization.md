---
ticket_code: T0193
legacy_id: ACQ-039
---

# opt.compile.archon.provider-avoidance-and-acquisition-stabilization — Provider avoidance and acquisition stabilization

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

| Field | Value |
|---|---|
| Priority | P0 checked value |
| Status | Complete — query-boundary provider avoidance and fail-closed fallback verified |
| Global tasks | T0094 and T0095 remain open for broader persistence and qualification work. |

## Objective

Prove that a valid detached `CallableBody` candidate returns before semantic body analysis, then keep invalid, missing, or stale candidates on the ordinary provider path. Preserve the ACQ-038 reconstruction and dependency-authority checks. Keep the acquisition mechanism diagnostic and opt-in.

## Implementation

- Added `CallableBodyProviderInvocations` to `PerfCounter`. The `perf-observability` build increments it immediately before the common expression/block body-analysis dispatch, after reuse and acquisition opportunities.
- Extended the focused acquisition tests to cover provider avoidance, invalid product fingerprints, absent authority, changed query input, current aggregate-only fingerprints, and stale aggregate-only authority. Candidate-store tests share a lock so process-local diagnostic state cannot leak between parallel tests.
- Strengthened the fresh-store roundtrip regression to recompute the completed recovered body fingerprint and compare it with both the stored and producer fingerprints.

## Provider-boundary results

Missing counter entries represent zero invocations.

| Case | Acquired prior value | Provider calls | Recomputed | Partial acquisition publication |
|---|---:|---:|---:|---:|
| Valid detached candidate | 1 | 0 | 0 | 0 |
| Invalid product fingerprint | 0 | 1 | 1 | 0 |
| Missing dependency authority | 0 | 1 | 1 | 0 |
| Stale source input | 0 | 1 | 1 | 0 |
| Current aggregate-only authority | 1 | 0 | 0 | 0 |
| Stale aggregate-only authority | 0 | 1 | 1 | 0 |

The changed-source fixture changes the query input fingerprint. Its literal-only edit leaves the resulting `CallableAnalysis` product fingerprint equal, so candidate rejection is established by input identity, not by an invented product difference. Rejected candidates may remain in the diagnostic store; they do not become receiving-query authority.

## Verification

- Focused detached acquisition tests: **7 passed, 0 failed**.
- Fresh `TypeStore` checked-body roundtrip: **1 passed, 0 failed**; stored fingerprint equals a fresh recomputation and the producer fingerprint.
- Feature-off `telos-semantic` check: passed.
- Feature-off Archon check: passed.
- Debug Archon build with `perf-observability`: passed; binary SHA-256 is recorded in the evidence directory.
- Ordinary isolated Ecom check with the three acquisition diagnostic variables unset: passed.
- Selected W1/E1 Ecom reconstruction probes after instrumentation: **6/6 passed**.
- Full `telos-semantic` library suite with `perf-observability`: **811 passed, 0 failed**.
- Scoped `git diff --check`: passed.
- Repository and retained Universe hashes match their pre-run values.

See [ACQ-039 evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-039-20261208/README.md) for logs, reports, checksums, and the initial corrected test attempt.

## Existing real-Ecom qualification and limits

The selected W1 and E1 probes retained exact frontiers of 55, 95, and 69 rows, with fingerprint-only authority counts of 45, 51, and 33. Body fingerprints, source and formal attachments, expression and binding identities, frontier parity, and reconstructed publication passed for all six probes. The diagnostic shadow receiver still uses producer dependency authority. Whole-process provider totals are not evidence that those shadow-installed bodies skipped the provider; provider avoidance is proved by the actual focused query-lifecycle tests above.

This ticket does not establish receiving-generation dependency reconstruction, persistent storage, cross-process transport, positive acquisition economics, release speedup, or production cache policy. Those gates are planned in ACQ-040 through ACQ-044. T0094 and T0095 remain open.

## Plan ownership

[Archon qualification plan](../../plans/optimization/compiler/archon/README.md) · [Ticket register](../../plans/optimization/compiler/archon/tickets/README.md)

## Related planning proposal

[07-schedule-bodies-by-observed-producers.md](../../plans/optimization/compiler/incremental/07-schedule-bodies-by-observed-producers.md) is the supporting planning record. [Current scope and acceptance](../open/opt.semantic.body-value-reuse.md) belong to T0095.


## Residual scope

- Proposal 07 follow-up and qualification are owned by [T0095](../open/opt.semantic.body-value-reuse.md). The closed scope above remains unchanged.
