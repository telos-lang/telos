# Status — semantic-analysis budget optimization

Date: 2026-12-06\
State: **ACTIVE RESIDUALS — opt.semantic.cfg-worklist-loop-fixed-point-analysis/005/009 remain partial; opt.semantic.inference-relation-projection-proof-work/007/010/012 remain open**\
Branch: `feat/const-data`  
Source audit base: `101106a3cfcef7a262f364a8bb674a501611ae40`  
Revalidation snapshot: `d505ef4f44935d0c05d6db693bd9029f4f41431a`

The original source audit below records the defects found at its revalidation snapshot. Post-Weave ranks have since changed several implementations; current dispositions are summarized at the end and detailed in each ticket.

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

This source is the canonical real-program regression for opt.semantic.scaling-regression-and-qualification. The local helper split remains a mitigation/evidence point and should not replace the stress fixture.

## Source-audit findings (historical baseline)

These findings were established at the source-audit snapshot. They are retained as audit history and should not be read as a list of current unresolved defects; consult the ticket states and current reconciliation below.

| Finding | Classification | Ticket |
|---|---|---|
| Callable DB reconstructs `BudgetReport(Steps,max,max)` | Proven provenance loss | opt.semantic.preserve-resource-outcomes-and-budget-provenance |
| Nested expression terminal state is not generally promoted as exact callable budget/cancel terminal | Proven status-loss risk | opt.semantic.preserve-resource-outcomes-and-budget-provenance |
| `RecordRowSolver<TypeId>::unify` maps cancellation/budget to `KindMismatch` | Proven semantic misclassification | opt.semantic.preserve-resource-outcomes-and-budget-provenance |
| `QueryBudget` is `Copy` while checker control is shared | Proven authority-shape mismatch | opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes |
| Flow join/widen invokes fresh-budget `check_knowledge_against_type` | Proven parent-budget/cancellation escape | opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes, opt.semantic.flow-state-work-and-memory-accounting, opt.semantic.bounded-authoritative-relation-calls |
| `is_subtype` mints fresh budget/token and collapses terminal outcomes to false | Proven authoritative-relation hazard | opt.semantic.bounded-authoritative-relation-calls |
| Production checker/conformance paths still call `is_subtype` | Proven | opt.semantic.bounded-authoritative-relation-calls |
| finite exact `for` grants steps inside replayed `evaluate_step` | Proven repeated-grant defect | opt.semantic.finite-grant-certification |
| `max_diagnostic_notes` has no audited charge/read path | Proven inert configured dimension | opt.semantic.remaining-budget-coverage |
| Flow join/widen/fixpoint structural work is not represented by parent Steps | Proven measurement/resource gap | opt.semantic.flow-state-work-and-memory-accounting |
| Existing FlowGraph lacked reusable semantic transfer payload | Proven architectural gap at the audit baseline | opt.semantic.cfg-worklist-loop-fixed-point-analysis |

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

## Original implementation sequence

This sequence is retained as planning history. Several correctness, instrumentation, and worklist slices now have focused implementation evidence.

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

## 2026-12-06 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../../compiler/coordination/README.md) records the current focused slices. Rank 13 provides transfer attachments and worklist machinery, but opt.semantic.cfg-worklist-loop-fixed-point-analysis remains partial because the production loop still replays its source callback and the scanner/publication/parity gates remain. Rank 12 and Rank 14 provide exact relation and helper caches, so opt.semantic.probe-local-semantic-reuse is now partial rather than wholly reopened; broader call, coverage, transfer, and scanner qualification remain. Rank 1 fixes finite-grant publication ordering and focused tests pass, while opt.semantic.finite-grant-certification remains partial pending the full probe and StaticEvalBudget boundary matrix. opt.semantic.inference-relation-projection-proof-work/007/010/012 remain open. The tickets and [next-wave verification matrix](../../compiler/coordination/verification/README.md) record exact scope. No release benchmark is claimed here.

### Next-wave follow-up review

opt.semantic.finite-grant-certification now inserts the grant ledger entry only after the checked budget update succeeds, and propagates cancellation, budget, and extent-mismatch terminals exactly. opt.semantic.definitive-relation-scope/010 record exact dependency reads on cache hits and misses. Their focused evidence does not complete the larger opt.semantic.probe-local-semantic-reuse or opt.semantic.finite-grant-certification acceptance matrices. See the [26-task register](../../compiler/coordination/README.md), [Rank 1](../../../../logs/planning/optimization/program/evidence/post-weave/rank-01-opt.semantic.finite-grant-certification.md), [Rank 12](../../../../logs/planning/optimization/program/evidence/post-weave/rank-12-opt.semantic.definitive-relation-scope.md), and [Rank 14](../../../../logs/planning/optimization/program/evidence/post-weave/rank-14-opt.semantic.probe-local-exact-reuse.md).
