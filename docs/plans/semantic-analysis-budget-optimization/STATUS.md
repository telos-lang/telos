# Status — semantic-analysis budget optimization

Date: 2026-12-03  
State: **PARTIALLY IMPLEMENTED — current residual execution in next-wave program**  
Branch: `feat/const-data`  
Source audit base: `101106a3cfcef7a262f364a8bb674a501611ae40`  
Revalidation snapshot: `d505ef4f44935d0c05d6db693bd9029f4f41431a`

A Git comparison from the original SBUD planning commit to the revalidation snapshot showed only documentation changes. The compiler/package source anchors below therefore remain current for this audit.

## Incident evidence

The user-supplied local-worktree result reports that the helper-split CLI scanner passes:

~~~text
target/release/archon check --toolchain .   --manifest-path packages/cli/Archon.toml --offline

checked cli 0.1.0: no errors
~~~

Before that split, semantic analysis failed with a callable-level report equivalent to:

~~~text
BudgetReport { kind: Steps, limit: 10000, used: 10000 }
~~~

**Interpretation correction:** this `used: 10000` value is normalized at the callable DB boundary. `QueryBudget::charge_step` fails only when usage exceeds the limit, so the original low-level report is not recoverable from the current callable-level output. Do not use 10,000 as the measured number of actual charged operations.

Replay tracing identified `scanner.scan(_,_)` and the positional-rest area as the terminal source neighborhood. That identifies a useful source region, not the dominant primitive operation. Current telemetry cannot yet say whether relation, inference, coverage, projection, flow reconciliation or another category consumed most work.

## Branch fixture state

The current GitHub branch still contains the monolithic `packages/cli/src/scanner.telos::scan`:

~~~text
outer while index < args.size
  long option branch + matches
  grouped short branch
    while offset < body.byteCount
  positional branch
    PositionalMode::Rest
      while index < args.size
~~~

This source is the canonical real-program regression for SBUD-010. The local helper split remains a mitigation/evidence point and should not replace the stress fixture.

## Newly verified inconsistencies

| Finding | Classification | Ticket |
|---|---|---|
| Callable DB reconstructs `BudgetReport(Steps,max,max)` | Proven provenance loss | SBUD-001 |
| Nested expression terminal state is not generally promoted as exact callable budget/cancel terminal | Proven status-loss risk | SBUD-001 |
| `RecordRowSolver<TypeId>::unify` maps cancellation/budget to `KindMismatch` | Proven semantic misclassification | SBUD-001 |
| `QueryBudget` is `Copy` while checker control is shared | Proven authority-shape mismatch | SBUD-002 |
| Flow join/widen invokes fresh-budget `check_knowledge_against_type` | Proven parent-budget/cancellation escape | SBUD-002, SBUD-008, SBUD-011 |
| `is_subtype` mints fresh budget/token and collapses terminal outcomes to false | Proven authoritative-relation hazard | SBUD-011 |
| Production checker/conformance paths still call `is_subtype` | Proven | SBUD-011 |
| finite exact `for` grants steps inside replayed `evaluate_step` | Proven repeated-grant defect | SBUD-009 |
| `max_diagnostic_notes` has no audited charge/read path | Proven inert configured dimension | SBUD-012 |
| Flow join/widen/fixpoint structural work is not represented by parent Steps | Proven measurement/resource gap | SBUD-008 |
| Existing FlowGraph lacks reusable semantic transfer payload | Proven architectural gap | SBUD-004 |

## Existing mechanisms to preserve

- `CheckerControl` sharing across ordinary flow probes.
- `QueryBudget::begin_relation_query` per-relation pair reset.
- `QueryBudget::begin_scc_round` per-fixed-point iteration reset.
- `FlowState::fixpoint_key` exclusion of incidental versions/explanation IDs.
- `FlowState` conservative join/widen semantics.
- fail-closed query publication and last-known-good behavior.
- SemanticDb dependency/fingerprint authority.
- SEMA010 `StaticEvalBudget` guest resource model.
- existing SCO optimization plans for inference, relation, row solving and rewrite reuse.

## Implementation readiness

The plan is now decomposed around explicit source defects rather than one broad “raise or optimize budget” task. The first patch should **not** be the CFG solver rewrite. The safest sequence is:

1. preserve terminal outcomes/reports;
2. eliminate unbounded relation authority escapes;
3. establish explicit resource scope semantics;
4. make finite grants non-multiplicative;
5. add attribution;
6. measure scanner;
7. remove fixed-point replay and measured hot work.

## Exit criteria

The workspace is ready for implementation handoff when all of the following are represented in accepted implementation records:

- exact resource terminal propagation;
- hard-vs-local resource scope contract;
- bounded authoritative relation API migration;
- idempotent finite grant policy;
- budget-dimension inventory;
- scanner and synthetic scaling verification matrix;
- clear ownership split with SCO/OPT/SEMA010.

The optimization program is complete only when the original scanner-shaped fixture passes under normal policy, resource exhaustion is attributable and semantically non-authoritative, and equivalent source structure does not obtain materially different hard resource authority merely by being split into helper callables.

## 2026-12-05 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../semantic-compilation-next-wave/README.md) records the residual tasks at audit baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. SBUD-004 is PARTIAL: transfer attachments exist but source callback replay remains. SBUD-005 is REOPENED: under-keyed region cache disabled. SBUD-009 keyed finite grant exists, certification remains; SBUD-006/007/012 resource integration and final scaling gates remain open. Historical findings and evidence below/above retain their original date and scope; neither historical OPEN nor CLOSED labels alone establish current acceptance. See the next-wave status and verification matrix for exact ownership and gates. No fresh release benchmark or production implementation is claimed by this documentation update.

### Next-wave follow-up review

SCN-012 confirmed ledger insertion-before-quota-failure issue; SCN-008 preserves eight-round loop widening semantics and exact resource terminals. SCN-009/010 must replay dependency reads. See [26-task register](../semantic-compilation-next-wave/README.md) and [review record](../semantic-compilation-next-wave/verification/plan-review-2026-12-05.md). No compiler tests or measurements performed by this planning batch.
