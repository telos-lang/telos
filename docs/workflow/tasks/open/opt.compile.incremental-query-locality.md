---
ticket_code: T0038
---

# opt.compile.incremental-query-locality — Make semantic compilation and replay dependency-local

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/incremental/green.rs::try_mark_green distinguishes value availability; db/query.rs::try_acquire_callable_body_candidate validates candidates.

**Remaining** Compare provider entries, evidence-only green and served values on no-op, edit and revert. Include corrupt/missing values and source-denied execution in the qualification matrix.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P0–P1 | Classification: historical scaling failures + source-backed replay complexity; current dominant cost unmeasured | Workstream: T40.1–T40.3, T40.7 | Depends on: opt.runtime.observability-and-performance-qualification instrumentation; coordinate opt.compile.inference-and-proof-work and opt.semantic.package-correctness-blockers.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

The compiler already has a persistent SemanticDb, frozen type/value prefixes, dependency tracking and parked convergence reads. The objective is to improve their use, not build another incremental compiler.

- `telos-semantic/src/session.rs` contains many separate replay and convergence sites (~9761–11510). `is_replayable_body_block`, `park_body_reads`, `parked_body_can_retry`, `revalidate_downstream_callable_body`, `revalidate_conformance_witness_body`, `refresh_cached_body_dependencies` are the audit anchors. Number of sites is not proof of redundant execution; measure which roots reexecute and why.
- Constructor lifecycle stabilization required invalidating instance body queries when settled owner facts change (`refresh_settled_instance_field_lifecycle`, ~18523). Performance fixes must preserve this correct dependency relationship. Do not suppress valid replay.
- Historical parser wide-enum query budget failure was mitigated by `checker/coverage/usefulness.rs::PlainEnumResidual` and targeted nominal variant decomposition in domain.rs. The 128-case regression passed. Broader shape and scaling behavior is not established.
- Snapshot retention, ParentMap sharing and TypeStore physical copy-on-write have existing counters. High retained memory or whole-graph replay is not yet quantified for current heavy packages; do not infer deep clone from an Arc or persistent-store clone.

## Existing evidence

[Finite-enum residual log](../../logs/opt/2026-12-02-semantic-coverage-incremental-finite-enum-residual.md), historical wide-enum result (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-typing-followup/wide-enum-test.log`), [current package status](../../plans/optimization/program/typing/STATUS.md). Existing perf-observability reports record query requests/reuse/recompute/invalidation, semantic callable initial/downstream/final pass work, store forks and physical COW.

## Implementation scope

- Record query execution trace and phase attribution for cold/warm parser, HTTP and Ecom dependency compile; Ecom failed publication remains a censored correctness case. Use per-query kind and callable/module identity attribution.
- Run retained-session no-change, comment-only, private body, public signature, conformance and layout edit fixtures. For each invalidation, identify changed input fingerprint and dependent output, not just total counts. Preserve source/diagnostic/editor products.
- Optimize measured repeated work: narrower input dependencies, reusable settled products, convergence queue deduplication, correct fingerprint/revalidation boundaries. Avoid broad replay of unchanged dependency closures.
- Extend finite-enum residual to a scaling regression (32/128/512) plus guard/or/redundant/uninhabited/nested payload/GADT fallback; use existing proof budgets and deterministic witnesses. Do not confuse artifact root collision correction with speedup.
- Measure retained generations, ParentMap materialization, store forks/COW and temporary analysis products; release obsolete products when safe. Query-local inference scratch belongs to opt.compile.inference-and-proof-work.

## Acceptance

- Identical update reuses completed products; comment edit changes only relevant presentation outputs; private body edit does not recompute unrelated bodies, public/constraint changes invalidate required dependants. Test missed-invalidation negatives including constructor facts and import evidence.
- Wide-enum work scales with actual cases/arms without original budget collapse; fallback remains semantically complete. Compare query counts, proof steps and memory across input sizes.
- Show matched counters for each actual improvement and pin source/artifact revisions. Retained-session latency target from ACCEPTANCE.md; release measurements with opt.runtime.observability-and-performance-qualification. No global budget increase as an optimization.

## Recommended design — dependency-local semantic products and convergence

### Baseline update and attribution

The newer isolated Universe build report records 211 modules, semantic analysis 90.520 s, encoding 15.899 s and 18,098 recomputed queries (see [phase report](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-universe-build.txt)). This is a useful absolute debug observation, not a matched baseline or proof that those recomputations were unnecessary. Universe construction is separate from heavy-package compile targets. Measure the distribution of query work, not just the aggregate count.

The semantic session already parks tentative reads and revalidates callable bodies. A sound incremental system has two independent properties: every result sees the actual inputs that justified it, and it does not rerun when those inputs have not changed. Optimize the first before the second. Do not replace SemanticDb or introduce a duplicate scheduler.

### Product boundaries and dependency keys

| Product | Primary invalidation inputs | Must not normally depend on |
|---|---|---|
| Parsed module | Source bytes and parser configuration | Unrelated semantic bodies |
| Declaration/interface | Relevant syntax, imported interface identities, explicit static requirements | Unrelated body diagnostics |
| Callable signature | Declaration, inference dependencies, owner and generic contracts | Entire workspace generation if finer provenance exists |
| Callable body | Exact signature, body syntax, observed selected call/field/constraint products | Unobserved overloads unless candidate-set changes matter |
| Conformance/evidence | Exact heads, trait contract, witness definitions and relevant prerequisites | Unrelated methods that cannot affect selection |
| Constructor lifecycle | Owning field/default/init facts and participating paths | All declaration bodies |
| Presentation/diagnostics | Source ranges, documentation and semantic outcome provenance | Unrelated executable code changes |
| Static output | Canonical static definition and observed dependencies | Unrelated static roots |

The table is a desired dependency contract, not permission to exclude real inputs. Example: a body selecting an overload must depend on the relevant candidate set as well as the winning signature; introducing a better overload can change the result even when the old winner is unchanged. Inferred public return types, const bodies, macros/attributes, field initialization and associated members can create real body-to-interface dependencies. Classify an edit by semantic impact rather than filename or visibility alone.

### Implementation sequence

1. Instrument QueryRequests, DirectReuse, RevalidatedReuse, Recomputed, Invalidations and budget outcomes, plus callable initial/downstream/final execution. Record root identity, provider, reason for recompute and changed dependency fingerprint. Use existing recorder levels so detailed per-callable attribution is optional and not enabled for normal release timings.
2. Produce a ranked report of actual execution counts and inclusive/exclusive work per query family on parser/HTTP, Universe and Ecom up to its failure. Find repeat executions of the same query key with identical semantic inputs. Separate legitimate convergence progress from no-progress replay.
3. For convergence in session.rs, audit parked body reads, owner changes and final reanalysis. Maintain a dirty/ready worklist indexed by prerequisite products, waking only consumers whose observed dependency state changed; use existing work-set types rather than adding a competing queue. Deduplicate exact pending work (key, semantic input version), not all requests with same callable. In a cycle, use the existing SCC/convergence contract and record progress in semantic facts, not iteration count alone. Do not skip the final validation if upstream facts changed.
4. Use product-level structural fingerprints for unchanged output revalidation; do not hash the entire TypeStore or snapshot on each dependency observation. Preserve canonical identity under store forks and stable diagnostic provenance. Source range-only changes must still refresh presentation and relevant diagnostic spans without corrupting executable facts.
5. Restrict constructor lifecycle invalidation to the actual owning declarations and consumers. Preserve the earlier fix that prevents stale initializer completeness; regression must cover late imported/static default and field lifecycle changes.
6. Measure retained snapshots, query products, ParentMap and physical COW separately. Drop obsolete local scratch and obsolete generations only when no query, editor or captured authority needs them. A persistent Arc clone is not necessarily expensive; measure physical COW, map capacity and live backing.
7. Extend finite-enum regression: keep incremental residual path eligible only for exact plain enum shape; prove fallback on nested/payload/generic/guard cases. Test ordered witnesses and useless arms. Compare 32/128/512 cases with counters for variant openings, residual updates, general matrix fallbacks and charged steps.

### Required incremental experiment matrix

Run a retained SemanticWorkspaceSession, not merely two independent CLI processes. Capture output fingerprints and diagnostics before/after: no-change, comment/span-only, private body with no exported inferred change, private body that changes a public inference dependency, public signature, imported overload addition, conformance head removal, generic constraint change, constructor default/lifecycle change, static constant update, module addition/removal. Include two unrelated package branches and a diamond dependency. Assert unrelated body recomputation stays zero in the isolated private edit, and all genuinely dependent products update. Compare fresh full rebuild to incremental result for exact semantic facts and artifact outputs (excluding legitimate source provenance differences). Do not infer correctness solely from a smaller recompute count.

### Quantitative closure

Record query executions per body, queue retries, unique input versions, physical COW bytes, retained generations and phase time with the same source snapshot. A useful target is no repeated completed provider execution for unchanged inputs unless required by a documented validation boundary; for changed inputs, actual dependency closure determines work. The 3 s retained-session target belongs to opt.runtime.observability-and-performance-qualification. If the largest cost turns out to be within inference/static evaluation rather than scheduling, document that evidence and prioritize opt.compile.inference-and-proof-work/007 rather than rewriting the queue.


## 2026-12-03 architecture verification

**Verdict: NEEDS MEASUREMENT.**

The live compiler has extensive query lifecycle instrumentation and explicit invalidation reasons: requests, direct reuse, revalidated reuse, recomputation, invalidation, input/dependency/no-prior/incompatible misses. The session also retains the previously identified parked-body and downstream/conformance revalidation machinery.

This source structure does not establish redundant replay. The observed 18,098 recomputed queries in a cold isolated Universe build are expected to include legitimate first evaluation and cannot be used as proof of poor locality. No current retained-session trace in this audit demonstrates the same completed query/body executing repeatedly with identical effective semantic inputs.

Keep this ticket as a profiling/invalidation-locality program. The next evidence must come from retained-session no-change and controlled edit matrices with query identity, changed dependency fingerprint and recomputation reason. Do not rewrite the convergence scheduler until a repeated no-progress or overbroad dependency edge is demonstrated.

See `../audits/2026-12-03-architecture-verification/compiler-architecture.md`.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.compile.pre-provider-query-gates](opt.compile.pre-provider-query-gates.md), [opt.compile.source-syntax-summaries](opt.compile.source-syntax-summaries.md), [opt.semantic.open-world-candidate-buckets](opt.semantic.open-world-candidate-buckets.md), [opt.semantic.callable-body-evidence](opt.semantic.callable-body-evidence.md), [opt.semantic.body-value-reuse](opt.semantic.body-value-reuse.md), [opt.compile.scheduler-delta-journal](../planned/opt.compile.scheduler-delta-journal.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## Follow-up implementation detail (2026-12-05)

Separate retained-session root costs from process-local scheduler activation. S10 root/revision isolation is explicit. See [opt.semantic.retained-session-delta-floor](opt.semantic.retained-session-delta-floor.md), [opt.semantic.live-universe-revisions](opt.semantic.live-universe-revisions.md). Revalidated at `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; this is source/planning reconciliation, not new measured evidence.

## 2026-12-08 — plan-local ACQ implementation record reconciliation

- [ACQ-004 — Eliminate per-body deep callable signature snapshots](../closed/opt.compile.archon.borrow-current-callable-signatures.md) · [result](../../logs/opt/2026-12-07-semantic-borrow-current-callable-signatures.md) — MEASURED_VERIFIED — historical repeated release comparison; broader qualification open.
- [ACQ-009 — Reuse native-only signature dispatch within one semantic phase](../closed/opt.compile.archon.scoped-native-signature-dispatch-reuse.md) · [result](../../logs/opt/2026-12-08-semantic-reuse-native-signature-context.md) — MEASURED_VERIFIED — focused debug; release qualification open.
- [ACQ-013 — Reuse native-owner availability under exact resolver scope](../closed/opt.compile.archon.native-owner-availability-receipts.md) · [result](../../logs/opt/2026-12-08-semantic-native-owner-availability-receipts.md) — MEASURED_VERIFIED — focused debug; release qualification open.

Existing lifecycle and acceptance gates remain unchanged; these are retrospective scoped records, not new global tasks.

## Planning links

- [optimization/ide/inference/body-invalidation.md](../../plans/optimization/ide/inference/body-invalidation.md)
- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 03 · Native dispatch sharing beyond the scoped phase

T0163 already covers native-only signature dispatch within one phase. Inventory remaining impl/trait pass setup and share only under the exact resolver/dispatch authority; retain the original fallback for evolving or non-native dispatch.

**Acceptance**

Recheck repeated setup and later-attempt time after scoped reuse. Compare selected dispatch, diagnostics and budget behavior against the unshared path. Keep wider sharing deferred if authority or measurable repeated work is absent; release qualification remains a separate gate.

[Planning record](../../plans/optimization/compiler/incremental/03-share-native-dispatch-in-impl-and-trait-passes.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/03-share-native-dispatch-in-impl-and-trait-passes.md)

Source entry points to recheck

- [telos-semantic/src/checker/context.rs](../../../../telos-semantic/src/checker/context.rs)
- [telos-semantic/src/session.rs](../../../../telos-semantic/src/session.rs)
