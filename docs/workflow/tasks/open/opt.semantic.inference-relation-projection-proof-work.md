---
ticket_code: T0083
---

# opt.semantic.inference-relation-projection-proof-work — Enforce the resource contract across inference, relation, projection and proof optimizations

Priority: **P1**  
State: OPEN / integration ticket  
Depends on: opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes, opt.semantic.work-attribution-and-budget-diagnostics  
Implementation owners: opt.semantic.inference-worklist-solver, opt.semantic.relation-context-memoization, opt.semantic.borrowed-relation-views-and-scratch-elision, opt.semantic.substitution-and-projection-rewrite-memoization, opt.semantic.inference-provenance-local-merge, opt.compile.inference-and-proof-work

## Purpose

The earlier version of this ticket duplicated algorithm work already planned elsewhere. This revised ticket is a **resource integration contract**.

It closes only when the solver/proof optimizations:

- inherit the root hard authority;
- preserve local search caps;
- attribute work;
- preserve terminal states;
- bound memo/scratch memory;
- behave consistently in loop probes and cold/incremental analysis.

## Inference — opt.semantic.inference-worklist-solver/opt.semantic.inference-provenance-local-merge contract

opt.semantic.inference-worklist-solver owns the dirty-constraint worklist. opt.semantic.inference-provenance-local-merge owns making inference provenance merge local rather than rebuilding whole provenance maps.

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

## Relation — opt.semantic.relation-context-memoization/004 contract

SCO owns relation context memoization and borrowed traversal.

SBUD requirements:

- authoritative relation requests receive caller control;
- relation-pair counter resets once per top-level relation;
- recursive memo lookup cannot bypass type-depth/pair safety semantics;
- definitive memo hits preserve outcome class;
- BudgetExceeded/Cancelled are not memoized as refutations;
- relation memo has a bounded per-query lifecycle.

opt.semantic.bounded-authoritative-relation-calls separately removes unbounded production wrappers.

## Projection/substitution — opt.semantic.substitution-and-projection-rewrite-memoization contract

SBUD requirements:

- normalization work uses caller query control where it performs bounded semantic reasoning;
- no fresh default budget inside a child projection/proof;
- memo key includes normalization authority;
- recursive/cancel/budget outcomes remain distinct;
- unchanged-subtree fast paths do not skip required cancellation/resource checkpoints for unbounded host work.

## Generic/conformance proof — opt.compile.inference-and-proof-work contract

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

When these algorithms run under opt.semantic.cfg-worklist-loop-fixed-point-analysis stabilization:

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

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.semantic.definitive-relation-scope](../closed/opt.semantic.definitive-relation-scope.md), [opt.semantic.remaining-budget-coverage](opt.semantic.remaining-budget-coverage.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/checker/inference.rs::solve_with_control and types/relation.rs::ScopedRelationCache are existing resource-aware owners. types/substitution.rs distinguishes metered traversal from summary fast paths.

Verify the integration contract across inference, relation, projection and proof terminal outcomes; preserve the root budget and local limits when adding reuse. No tests or builds were run for this review.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
