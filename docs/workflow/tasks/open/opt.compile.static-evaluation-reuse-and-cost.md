---
ticket_code: T0040
---

# opt.compile.static-evaluation-reuse-and-cost — Make static execution reuse and resource cost explicit

Priority: P1; correctness blocker in opt.semantic.package-correctness-blockers is P0 | State: OPEN, existing memoization present | Classification: source-confirmed memo infrastructure; cross-root reuse and costs unqualified | Workstream: T40.5–T40.6 | Depends on: opt.semantic.package-correctness-blockers for failing const fixtures, opt.runtime.observability-and-performance-qualification for measurements.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

Static evaluation must not repeat expensive canonical computations unnecessarily, but the previous handoff's suggestion to introduce memoization from scratch is obsolete.

- `static_eval/machine.rs` already has `application_memo` and `call_memo` (~433, 471), `StaticApplicationMemoKey` (~511) distinguishing canonical/checked-source authority, and `StaticCallKey` (~541) including callable, receiver, arguments, type bindings and evidence fingerprints. Existing call memoization is disabled in effectful contexts. `begin_memo_scope`, `replay_memo_cost`, `finish_memo_scope` (~9047–9066) account for cached evaluation cost.
- `take_application_memo` and `with_application_memo` (~1532) exist; a source search in telos-semantic/src found only those definitions, not consumers. Audit external callers, evaluator root lifetimes, canonical value-store lineage, and query product reuse before concluding there is lost cross-root reuse.
- Reification, value-classified parameter import and reflected binary operand order have recent correctness changes. Current optimization must preserve their transactional, metered behavior.
- Earlier Ecom failures `fiscal::staticQuote`, `commercial_units::referenceCharge` were invalid operands, not established performance budget failures. The newer publication blocker is tracked separately in opt.semantic.package-correctness-blockers; do not treat disappearance of first diagnostic as proof all constants reduce.

## Evidence and scope

Static callable suite (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/static-callables-final.log`), value parameter reification (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/parameter-reification.log`), source-denied reflected callable (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/reflected-source-denied.log`), previous Ecom failure (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-typing-followup/opt-followup-ecom.log`). Existing suite reportedly 44/44 before latest edits; rerun as needed.

- Measure evaluations, memo hits, replayed fuel versus actual instructions, node imports, allocations, residual graphs and repeat invocations across static roots and packages. Separate semantic cost accounting from physical compute.
- Reuse existing memo contracts rather than inventing parallel caches. If sharing across evaluators, require compatible definition/evidence/source authority and canonical value/type lineage; translate portable identities where necessary. Respect observable allocation identity, effectful contexts, fuel and allocation accounting. Do not give unmetered work simply because an earlier evaluation was cached.
- Optimize proven hot import/reification/normalization paths, repeated canonical value construction and static callable execution; keep immutable data exact and transactional. Bound memo size and scratch memory.
- Do not cache resource failures, incomplete residuals or cancelled work as reduced values. Never weaken const source/portable semantics to improve timing.

## Acceptance

- Source and source-denied static callable tests pass, including value-indexed enum parameters, direct/reflected generic operators, exact arithmetic and static allocation/resource behavior.
- Controlled repeated equivalent pure calls show reuse; distinct authority, type/value binding and evidence produce distinct results. Effectful/static identity cases do not change observable behavior. Shared budget and replayed cost remain correct.
- Matched compile profiling identifies the actual benefit in heavy dependencies. No assumption that memo fuel reduction equals physical time reduction.

## Recommended design — reuse existing static memo products, preserve semantic cost

### Architecture choice

There are already application and call memo tables in static_eval/machine.rs. StaticCallKey includes receiver, args, type binding and evidence fingerprints; the effect host disables call memoization. StaticApplicationMemoKey separates canonical from checked-source authority. The current begin_memo_scope/replay_memo_cost/finish_memo_scope machinery tracks fuel/allocation obligations. Avoid a second independent constant interpreter or memo cache.

First inventory lifetime: top-level evaluator, nested sub-evaluator, static application, callable invocation, retained session and artifact generation. Search callers of take_application_memo/with_application_memo across the repository, verify whether child evaluator results are merged and under which cost contract. These methods alone are not evidence of safe sharing. Count physical evaluator instructions versus logical fuel charged (including replay), allocation count/bytes versus logical allocations, memo hit/miss and result imports, and canonical store forks. Identify whether repeated computation crosses evaluator roots or whether cost is predominantly a single complex static call.

| Reuse scope | Recommendation |
|---|---|
| One evaluator and exact canonical inputs | Preserve existing memo |
| Nested evaluator sharing same authority/store | Reuse verified parent memo contract and cost markers |
| Different roots, same immutable semantic authority | Consider bounded cache or query product only with exact dependencies and paired store lineage |
| Different store forks or generations | No raw ID reuse; relocate/revalidate stable values if worth measured cost |
| Effectful or identity-observable execution | No additional caching unless existing semantics explicitly certify reuse |

### Outcome and ownership contract

A reusable value must be fully reduced, admitted and immutable under the static semantics. Key must cover the exact callable/program or type-level definition, receiver/value and type arguments, static specialization and evidence fingerprints, and any semantic/source/visibility authority actually read. Scope the cache to immutable authority or record exact dependency products for revalidation. Missing evidence, residual results, blocked/cancelled/budget errors must retain their distinct outcomes; do not introduce cross-root negative caching. Existing residual memo semantics may be valid within the evaluator; don't remove them without understanding their contract.

Use paired TypeStore/StaticValueStore lineage checks before importing a memoized reference. If a candidate cache crosses roots with independent forks, translate the complete canonical graph through existing metered transactional import (including type-valued data, scoped parameters, variant payloads and static arguments). Never reuse raw numeric references from another store just because they are equal integers. Bound retained entries by payload bytes/graph retention and cost to import; a cache that retains every distinct static result can exceed the benefit.

### Semantic accounting

Do not make a program admissible solely because some other evaluation warmed a cache. Replay the established logical fuel/allocation cost when required by the normative resource contract, using the same nested parent budget and preserving failure boundaries. Report physical work separately: a cached operation may save instructions but still charge its original semantic cost. If a memoized allocation has observable identity or effect, do not share it simply because structural value equality holds. Explicitly validate effect-host behavior, static value identity and diagnostic stability.

### Migration and tests

1. Instrument existing hit/miss/replayed cost and evaluator-root attribution; compare repeated calls inside a root and across roots before implementing any broader cache. Preserve effect behavior and current nested accounting.
2. For measured repeated pure work, first use existing memo transfer or query reuse APIs with compatible stores. If no suitable scope exists, propose a bounded session authority-owned memo of exact products, not an unbounded global map.
3. Audit import/reification churn in value-classified generic arguments and static type descriptors; reuse immutable canonical nodes and avoid redundant graph traversal with local memo. Preserve transactional failure and allocation charges.
4. Verify repeated pure same-input evaluation with lower physical work and same semantic result/budget. Test distinct receiver, type/value arg, trait evidence, reflected operand order, changed definition, explicit Dynamic, resource limit at cold/warm boundary, effect host, independent store fork and rollback. Run static callable suite and source-denied static/reflected fixture, Ecom fiscal/commercial exact results and portable artifact validation.
5. Compare paired release compile workloads after opt.semantic.package-correctness-blockers correctness. If cross-root cache does not yield measurable benefit, retain existing local memo and document why; do not expand cache merely to satisfy a checklist.


## 2026-12-03 architecture verification

**Verdict: NEEDS MEASUREMENT.**

Existing static memoization is active, not dormant. `application_memo` is read/written on several static application paths, `call_memo` is used for pure callable execution, memo hits replay the recorded semantic cost, and nested sub-evaluators explicitly transfer the application memo out and back. Effect-host execution continues to disable call-memo reuse.

The repository-wide search still finds `take_application_memo` and `with_application_memo` only at their definitions, so there is no established retained-session/cross-root memo transfer through those public helpers. That is not itself a defect: no measurement here shows repeated equivalent pure work crossing evaluator roots at material cost.

Keep the ticket focused on evaluator-root attribution and physical-versus-logical cost. Broaden memo lifetime only after counters show repeated fully reduced work under compatible type/static-value lineage and semantic authority.

See `../audits/2026-12-03-architecture-verification/compiler-architecture.md`.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.semantic.finite-grant-certification](opt.semantic.finite-grant-certification.md), [opt.compile.remaining-hotspots-and-deferrals](opt.compile.remaining-hotspots-and-deferrals.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/static_eval/machine.rs::StaticApplicationMemoKey, StaticCallKey and replay_memo_cost implement existing metered memoization. take_application_memo and with_application_memo expose transfer helpers.

Verify actual cross-root callers and compatible value-store/authority lifetimes before extending reuse. Separate replayed semantic cost from physical execution and release timing. No tests or builds were run for this review.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
