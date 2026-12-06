# Prioritized findings

## P0 prerequisite / P1 performance — Complete the admitted runtime authority

**Ticket:** OPT-001  
**Confidence:** High for remaining source behavior; no current nominal correctness reproducer.

Concurrent work added `ArtifactReceiverAuthority`, and the source-denied inherited nominal reflection fixture now passes. That mechanism should be treated as the existing architectural foundation, not replaced.

The remaining authority gap is narrower: associated projection and ground conformance checks still select the newest semantic snapshot directly, and nominal prefix routing explicitly does not yet compose all trait proof authority. This remains a prerequisite for sound authority-dependent reuse in OPT-002 and for migrating OPT-004 relation consumers, but the historical nominal correctness failure is no longer evidence of a current blocker.

## P0/P1 — Runtime metadata has no complete resource policy

**Ticket:** OPT-003  
**Confidence:** High for retention and missing bounds; impact unmeasured.

Payload sharing is implemented, but distinct type environments, conformance environments, existential evidence and overlay nodes remain append-only. Several guest-reachable ID allocation paths panic or truncate at the `u32` boundary. The first implementation milestone should be accounting, checked reservation and typed exhaustion.

## P1 — Runtime relations perform whole-world setup for local queries

**Ticket:** OPT-004  
**Confidence:** High  
**Evidence:** direct source path.

General relation and behavioral-surface operations rebuild a hierarchy by scanning all declarations. This is a world-size amplification defect. The persistent metadata hierarchy is a useful existing foundation, but migration must follow the OPT-001 authority contract so live hierarchy and semantic proof semantics remain correct.

## P1 — Remaining call preparation work is concentrated in Template and constrained lanes

**Ticket:** OPT-002  
**Confidence:** High for source behavior; impact needs measurement.

Closed recipes, empty layouts, unconstrained calls and monomorphic owners already have fast paths. The residual candidate is repeated complete Template instantiation and constrained conformance/witness preparation. Measure these lanes before designing additional caches.

## Recommended implementation order

1. Specify and implement the admitted runtime query authority boundary under OPT-001.
2. Add OPT-003 accounting and checked resource limits in parallel where it does not depend on authority semantics.
3. Migrate OPT-004 general relation setup to shared authority/index products.
4. Profile Template and constrained calls and implement OPT-002 reuse only for certified complete results.
5. Run OPT-010 release and memory qualification before changing cache policy or introducing more aggressive representation work.


## P0/P1 — Controlled execution performs heap-wide accounting work

**Tickets:** OPT-012, OPT-013  
**Confidence:** High for source behavior; runtime magnitude unmeasured.

Allocation-limited execution refreshes the complete heap estimate every 256 charged steps even when no relevant mutation occurred. The underlying gauge is not maintained across general mutable-capacity changes, so the scan is compensating for incomplete accounting rather than auditing a continuously accurate ledger.

Implement OPT-013 accounting before removing OPT-012 refreshes. Preserve legal safepoints and exact budget semantics.

## P1 — Typed routes revalidate publication invariants on each call

**Ticket:** OPT-011  
**Confidence:** High.

Route selection still sorts and validates immutable arm/diagnostic metadata on every invocation. Move that work to route publication or capture, retaining only actual argument admission and least-arm selection on the warm path. This work can proceed independently of the broader type-authority redesign if the capture contract freezes all validated predicate data.


## P0/P1 — Build graph concurrency and changed-source reuse are incomplete

**Ticket:** OPT-016  
**Confidence:** High for source behavior; release impact unmeasured.

Independent package nodes cannot overlap in the inspected schedulers, and a changed-source executable prior is explicitly rejected because package-owned mutable query reconstruction is unavailable. Implement bounded DAG scheduling independently of semantic incremental reuse; the latter must use existing ARTF002/query authority.

## P0/P1 — Artifact admission copies and decodes the same immutable input repeatedly

**Ticket:** OPT-017  
**Confidence:** High.

One package load deep-copies every dependency artifact and target, admits the copied set, then decodes/parses the target again. Fix the admission interface first: borrowed/shared immutable backing plus an authenticated target receipt. Broader receipt reuse across build phases requires exact byte, dependency-prefix, producer/schema and validation-policy identity.


## Consolidated implementation order after live-tree verification

This order supersedes the initial umbrella ordering where later source work changed the facts.

| Rank | Work | Why now |
|---|---|---|
| 1 | OPT-009 current correctness gates | Performance qualification is censored until source-denied proof/descriptor cases and Ecom reach intended execution. Historical constructor, nominal receiver and specialized-getter first failures are no longer the active blockers. |
| 2 | OPT-010 focused instrumentation | Add only the counters needed by confirmed tickets so later changes can prove work removal and retained-resource effects. |
| 3 | OPT-003 + OPT-013 accounting/resource policy | Runtime metadata and guest heap both lack complete mutation/cardinality-aware resource contracts. OPT-012's periodic heap scan depends on fixing OPT-013 accounting first. |
| 4 | OPT-016 + OPT-017 build/admission amplification | Serial package DAG execution, changed-source cold fallback, deep artifact copies and duplicate target decode are direct developer-latency work with clear subsystem boundaries. |
| 5 | OPT-020 constructor-position inference | Proven combinatorial algorithmic defect; implementation is local and semantics can be differential-tested exhaustively at small widths. |
| 6 | OPT-004 runtime relation setup | Local relation queries still rebuild whole-world hierarchy state. Migrate using the admitted authority foundation rather than a new cache universe. |
| 7 | OPT-011 route preparation | Immutable route-shape validation remains on every typed invocation and can move to coherent publication/capture while leaving value admission dynamic. |
| 8 | OPT-001 + OPT-002 remaining authority/preparation | Nominal prefix authority now exists; complete only the trait/projection proof surface needed by consumers, then measure Template/constrained preparation reuse. |
| 9 | OPT-014 / OPT-018 local structural work | Borrowed string/join inputs and executable/lexical representation fixes are concrete but should follow higher-leverage correctness/resource/build work unless profiling promotes them. |
| 10 | OPT-005 / OPT-007 / OPT-008 / OPT-015 / OPT-019 measurement-gated work | Do not widen caches or representations until retained-session, evaluator-root, snapshot-retention, parser-revisit or numeric-copy attribution shows material cost. |

OPT-012 follows OPT-013 for heap accounting but its reactor-ingress cadence can be profiled independently. No JIT, type erasure, moving metadata GC or broad bytecode redesign is justified by this audit.

## Focused tickets OPT-021 through OPT-033

The sequence below refines the parent priorities without changing their verdicts. Reorder independent work when a dependency or measurement warrants it.

1. [OPT-009](../../../../workflow/tasks/open/optimization/OPT-009-package-semantic-correctness-blockers.md): Keep source-denied correctness failures together until their root causes are known.
2. [OPT-010](../../../../workflow/tasks/open/optimization/OPT-010-observability-and-performance-qualification.md): Establish counters and qualification baselines.
3. [OPT-030](../../../../workflow/tasks/open/optimization/OPT-030-runtime-metadata-arena-resource-policy.md): Bound runtime metadata arena growth.
4. [OPT-029](../../../../workflow/tasks/open/optimization/OPT-029-guest-heap-mutation-byte-ledger.md): Account for retained guest bytes on mutation.
5. [OPT-023](../../../../workflow/tasks/closed/optimization/OPT-023-package-dag-bounded-parallel-scheduler.md): Schedule the package DAG with bounded parallelism.
6. [OPT-024](../../../../workflow/tasks/closed/optimization/OPT-024-package-owned-semantic-incremental-reconstruction.md): Reconstruct package-owned incremental semantic state.
7. [OPT-031](../../../../workflow/tasks/closed/optimization/OPT-031-borrowed-artifact-admission-receipt.md): Borrow artifact bytes and reuse validated admission.
8. [OPT-020](../../../../workflow/tasks/closed/optimization/OPT-020-constructor-position-uniqueness.md): Replace constructor-position enumeration.
9. [OPT-004](../../../../workflow/tasks/open/optimization/OPT-004-runtime-type-relations-and-membership.md): Avoid whole-world setup for local runtime relations.
10. [OPT-032](../../../../workflow/tasks/closed/optimization/OPT-032-route-plan-publication-prevalidation.md): Prevalidate immutable route plans at publication.
11. [OPT-021](../../../../workflow/tasks/open/optimization/OPT-021-runtime-proof-authority-composition.md): Compose admitted runtime proof authority.
12. [OPT-002](../../../../workflow/tasks/open/optimization/OPT-002-call-preparation-and-conformance-reuse.md): Measure and reuse call preparation.
13. [OPT-022](../../../../workflow/tasks/open/optimization/OPT-022-dispatch-world-batched-publication.md): Batch dispatch-world publication.
14. [OPT-025](../../../../workflow/tasks/closed/optimization/OPT-025-borrowed-string-primitive-access.md): Borrow string and join operands.
15. [OPT-027](../../../../workflow/tasks/closed/optimization/OPT-027-compact-bytecode-cache-site-storage.md): Store caches only for eligible bytecode sites.
16. [OPT-028](../../../../workflow/tasks/open/optimization/OPT-028-lexical-scope-symbol-index.md): Index active lexical bindings by symbol.
17. [OPT-026](../../../../workflow/tasks/closed/optimization/OPT-026-parser-cursor-consume-without-token-clone.md): Consume discarded parser tokens without cloning.
18. [OPT-033](../../../../workflow/tasks/open/optimization/OPT-033-borrowed-bigint-native-operands.md): Borrow heap-backed BigInt operands.
