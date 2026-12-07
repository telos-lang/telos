# SBUD-006 — Enforce the resource contract across inference, relation, projection and proof optimizations

Priority: **P1**  
State: OPEN / integration ticket  
Depends on: SBUD-002, SBUD-003  
Implementation owners: SCO-001, SCO-003, SCO-004, SCO-007, SCO-017, OPT-006

## Purpose

The earlier version of this ticket duplicated algorithm work already planned elsewhere. This revised ticket is a **resource integration contract**.

It closes only when the solver/proof optimizations:

- inherit the root hard authority;
- preserve local search caps;
- attribute work;
- preserve terminal states;
- bound memo/scratch memory;
- behave consistently in loop probes and cold/incremental analysis.

## Inference — SCO-001/SCO-017 contract

SCO-001 owns the dirty-constraint worklist. SCO-017 owns making inference provenance merge local rather than rebuilding whole provenance maps.

SBUD requirements:

- every processed constraint debits/records `InferenceConstraint`;
- relevant variable/bound/provenance scans are attributable;
- `begin_scc_round` semantics remain local to one solve/fixed point;
- requeue/alias merge does not mint new hard capacity;
- cancellation is checked at bounded intervals;
- BudgetExceeded terminates the inference outcome, never becomes underconstraint/conflict;
- provenance-local optimization cannot suppress diagnostic support required by a terminal result.

Metrics:

- unique constraints;
- evaluations;
- requeues;
- max queue;
- SCC rounds;
- provenance entries examined/moved;
- hard/query work.

## Relation — SCO-003/004 contract

SCO owns relation context memoization and borrowed traversal.

SBUD requirements:

- authoritative relation requests receive caller control;
- relation-pair counter resets once per top-level relation;
- recursive memo lookup cannot bypass type-depth/pair safety semantics;
- definitive memo hits preserve outcome class;
- BudgetExceeded/Cancelled are not memoized as refutations;
- relation memo has a bounded per-query lifecycle.

SBUD-011 separately removes unbounded production wrappers.

## Projection/substitution — SCO-007 contract

SBUD requirements:

- normalization work uses caller query control where it performs bounded semantic reasoning;
- no fresh default budget inside a child projection/proof;
- memo key includes normalization authority;
- recursive/cancel/budget outcomes remain distinct;
- unchanged-subtree fast paths do not skip required cancellation/resource checkpoints for unbounded host work.

## Generic/conformance proof — OPT-006 contract

SBUD requirements:

- proof context inherits root hard authority/cancellation when invoked transitively;
- proof memo scope and authority are explicit;
- candidate enumeration/search has local safety caps;
- missing/refuted is published only after complete search;
- ambiguity, blocked, recursive, cancelled and budget remain distinct.

## Allocation/scratch policy

SCO tickets own representation changes. SBUD qualification records:

- memo peak entries;
- temporary constraint/proof structures;
- provenance entries moved;
- relation scratch;
- projection/substitution temporary nodes.

A speedup that makes root hard work smaller but creates unbounded per-query memory does not satisfy this ticket.

## Probe interaction

When these algorithms run under SBUD-004 stabilization:

- they receive the same root authority;
- query-local memo scope can be shared across probes when exact keys permit;
- algorithm-local counters reset according to their semantic scope, not every AST revisit;
- final authoritative pass may reuse definitive results.

## Verification

For each algorithm force:

- ordinary success;
- semantic refutation;
- blocked/unknown;
- cancellation;
- tiny-budget exhaustion;
- memo hit;
- changed-authority memo miss.

Then run scaling families from `../verification/budget-verification-matrix.md`.

## Acceptance

This ticket does not close merely because SCO code lands. It closes when all relevant algorithms satisfy the shared SBUD resource/terminal contract and their counters demonstrate bounded work under the scanner/stress suite.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../../../plans/semantic-compilation-next-wave/README.md) owns the concrete residual execution slices: [SCN-009](../../closed/semantic-compilation-next-wave/SCN-009-definitive-relation-scope.md), [SCN-011](../semantic-compilation-next-wave/SCN-011-remaining-budget-coverage.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
