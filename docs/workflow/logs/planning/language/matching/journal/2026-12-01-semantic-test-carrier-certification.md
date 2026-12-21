# C1 — semantic TestCarrier import certification (2026-12-01)

## Implementation

- Extracted the static evaluator's total-testability proof into
  `telos-semantic/src/static_value/testability.rs`. Exact values are read
  from the paired type store; Pack labeled lanes are checked without copying.
  Static evaluation retains its memo table and maps typed certification
  errors back to the original terminal outcomes.
- The production semantic-world importer verifies every TestCarrier wire row
  in the paired and ordinary static-value graphs after type relocation and
  structural contract admission, before ordinary value reconstruction and
  publication. It validates only the new artifact's carrier rows.
- For nominal targets, import requires the declaration's actual class-object
  projection and hierarchy authority, and rejects type-only declaration kinds.
  Foreign declarations and exact variant owners use the authenticated upstream
  `StaticValueContractLookup` supplied by core's admitted prefix.
- All roots share a finite traversal budget bounded by validation limits
  and a depth ceiling of 64. The import lane deliberately does not allocate
  a HashSet outside the artifact ledger; repeated DAG paths consume shared
  budget. The test-only compatibility staging transaction invokes the same
  gate, reconstructing structural contracts when a carrier is present.
- Public raw type/static graph relocation APIs now refuse TestCarrier rows
  because they cannot prove complete structural runtime authority. Internal
  relocation remains available to the gated semantic-world transaction.
- Added a negative regression that transports valid Unit and forged proper
  Type classifier carriers through both graphs, and a nested unsupported
  tuple target through shared-store import. It verifies rejection of
  graph-only API bypasses, zero committed allocation charges, and unchanged
  receiving stores after rejection.

## Verified so far

- Combined source-denied integration with certification enabled: 1/1 passed.
- Production importer valid/forged paired and ordinary carrier regression,
  nested shared-store rollback, and public raw graph rejection: 1/1 passed.
- Shared static admission exact-value and terminal-budget regression: 1/1.
- Static membership: 17/17.
- Semantic/core cargo check passed after raw graph guards.
- Prior applied-origin class-root regression completed successfully (1/1,
  132.60s); this test was pending at the previous handoff.
- All 17 existing staged entries preserved. No commit.

## Remaining

- Full-Universe semantic overlay fixture still has SuppressedDependency.
- Test-only staging path is wired to the same gate; targeted standalone
  transaction fixtures and a tampered full-container package chain remain
  additional coverage rather than independently completed verification.
- Direct applied bounds containing explicit Dynamic and broader reification,
  static-callable operational type forms and static matching portability,
  expanded generic/behavioral membership, TASK-0457 remain open.
- No change to runtime strict ground carrier-bound instantiation in this
  increment. No claim that all source-level carrier types are implemented.

## Final focused verification

After the public graph-only guards, combined source-denied integration
passed again (1/1, 12.96s) and static-value artifact regressions passed
(5/5, 3.44s). All scoped diff checks passed. Existing compiler/linker
warnings remain; no new errors.

Logs:
- /tmp/telos-c1-import-cert-final-combined.log
- /tmp/telos-c1-import-cert-raw-negative.log
- /tmp/telos-c1-import-cert-static-artifact.log
- /tmp/telos-c1-shared-testability-budget.log
- /tmp/telos-c1-import-membership.log
