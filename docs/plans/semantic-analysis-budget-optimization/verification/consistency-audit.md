# Consistency and source-verification audit

Date: 2026-12-03  
Branch: `feat/const-data`

## Source verification boundary

Original SBUD source audit: `101106a3cfcef7a262f364a8bb674a501611ae40`.

The plan was revalidated against `d505ef4f44935d0c05d6db693bd9029f4f41431a`. The branch subsequently advanced to `39ca40ee14ec04ee667f58692b56f1d3bfaa2326` through documentation-only changes in the CLI/SCO planning workspaces.

Git comparison showed no relevant Rust/Telos production-source changes across this interval. The source findings remain current at the commit boundary used to create this planning revision.

## Corrections to the first SBUD draft

### Exact Steps failure semantics

Initial text treated the observed `used:10000` too literally.

Verified correction:

- `charge_step` fails only when usage exceeds max;
- callable query reconstruction emits `used == max`;
- the observed number is normalized, not exact terminal usage.

### Callable terminal propagation

The first plan focused on report loss but understated status loss.

Verified correction:

- expression AnalysisStatus preserves BudgetReport;
- `record_terminal_status` can retain budget/cancel;
- callable finalization does not have complete budget/cancel promotion;
- unsettled publication can turn non-internal operational terminal into Blocked;
- DB then fabricates a Steps report.

SBUD-001 now owns full expression → callable → query propagation.

### Flow-state accounting

Initial wording said joins/widening were simply unmetered.

Verified correction:

- structural traversal/cloning is outside parent Steps;
- contract reconciliation invokes an unbounded relation wrapper that creates a separate budget/cancellation token.

SBUD-008 now models both defects.

### Authoritative relation wrappers

The first draft did not isolate production `is_subtype` usage.

Verified correction:

- `is_subtype` creates fresh default control and returns only `.is_proven()`;
- production semantic decisions use it;
- resource/blocked terminals can become boolean false and source-level rejection.

New P0 ticket SBUD-011 owns this migration.

### Finite grant behavior

Initial draft treated repeated grants as a policy risk.

Verified correction:

- current finite exact `for` grant is inside `evaluate_step`;
- the callback is replayed by fixed-point analysis;
- repeated grant is a concrete current defect.

SBUD-009 now requires idempotent site-scoped grants and a non-increasable hard ledger.

### DiagnosticNotes dimension

New verification found `max_diagnostic_notes` configured but not read/charged in production source.

New SBUD-012 owns budget-dimension inventory and cleanup.

### CFG capability

Initial SBUD-004 could be read as though existing FlowGraph were ready to execute semantic transfers.

Verified correction:

- graph topology is strong;
- nodes do not contain complete reusable transfer/source payload;
- SBUD-004 now requires a FlowNodeId-to-transfer/source attachment layer.

### SCO ownership

The first draft duplicated some inference/relation/row algorithm recommendations.

Resolved boundary:

- SBUD owns resource semantics, loop replay, terminal correctness and budget qualification;
- SCO owns concrete solver/data-structure optimization.
- New SCO-017 and SCO-018 are included in SBUD coordination.

## Workspace structure verification

This revision conforms to the recommended `docs/plans/` shape with:

- `README.md`
- `STATUS.md`
- `DECISIONS.md`
- `QUESTIONS.md`
- `analysis/`
- `architecture/`
- `tickets/`
- `verification/`

The workspace intentionally does not create empty probes/scripts/evidence/journal directories.

## Ticket verification

Ticket sequence is contiguous:

~~~text
SBUD-001 .. SBUD-012
~~~

P0 correctness tickets are separated from measurement and algorithmic work.

Every ticket states:

- priority/state;
- dependencies/coordination;
- concrete problem/source context;
- implementation direction;
- correctness/resource constraints;
- verification;
- acceptance.

## Planning authority

`docs/plans/` remains research/planning authority only. When implementation is accepted, execution plans should be promoted/linked into the canonical `docs/implementation/` hierarchy.

## Remaining runtime verification

No compiler/test execution was possible from this GitHub-only planning session.

Implementation-time verification must still include:

- Rust/Telos compilation;
- focused unit/integration tests;
- CLI package check using unsplit scanner fixture;
- instrumented semantic traces;
- cold-vs-incremental parity;
- release-mode timing/memory where performance claims are made.
