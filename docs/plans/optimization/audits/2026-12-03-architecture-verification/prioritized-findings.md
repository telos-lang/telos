# Prioritized findings

## P0 prerequisite / P1 performance — Complete the admitted runtime authority

**Ticket:** opt.runtime.typing-authority  
**Confidence:** High for remaining source behavior; no current nominal correctness reproducer.

Concurrent work added `ArtifactReceiverAuthority`, and the source-denied inherited nominal reflection fixture now passes. That mechanism should be treated as the existing architectural foundation, not replaced.

The remaining authority gap is narrower: associated projection and ground conformance checks still select the newest semantic snapshot directly, and nominal prefix routing explicitly does not yet compose all trait proof authority. This remains a prerequisite for sound authority-dependent reuse in opt.call.preparation-and-conformance-reuse and for migrating opt.runtime.type-relations-and-membership relation consumers, but the historical nominal correctness failure is no longer evidence of a current blocker.

## P0/P1 — Runtime metadata has no complete resource policy

**Ticket:** opt.runtime.metadata-memory-and-resource-lifetime  
**Confidence:** High for retention and missing bounds; impact unmeasured.

Payload sharing is implemented, but distinct type environments, conformance environments, existential evidence and overlay nodes remain append-only. Several guest-reachable ID allocation paths panic or truncate at the `u32` boundary. The first implementation milestone should be accounting, checked reservation and typed exhaustion.

## P1 — Runtime relations perform whole-world setup for local queries

**Ticket:** opt.runtime.type-relations-and-membership  
**Confidence:** High  
**Evidence:** direct source path.

General relation and behavioral-surface operations rebuild a hierarchy by scanning all declarations. This is a world-size amplification defect. The persistent metadata hierarchy is a useful existing foundation, but migration must follow the opt.runtime.typing-authority authority contract so live hierarchy and semantic proof semantics remain correct.

## P1 — Remaining call preparation work is concentrated in Template and constrained lanes

**Ticket:** opt.call.preparation-and-conformance-reuse  
**Confidence:** High for source behavior; impact needs measurement.

Closed recipes, empty layouts, unconstrained calls and monomorphic owners already have fast paths. The residual candidate is repeated complete Template instantiation and constrained conformance/witness preparation. Measure these lanes before designing additional caches.

## Recommended implementation order

1. Specify and implement the admitted runtime query authority boundary under opt.runtime.typing-authority.
2. Add opt.runtime.metadata-memory-and-resource-lifetime accounting and checked resource limits in parallel where it does not depend on authority semantics.
3. Migrate opt.runtime.type-relations-and-membership general relation setup to shared authority/index products.
4. Profile Template and constrained calls and implement opt.call.preparation-and-conformance-reuse reuse only for certified complete results.
5. Run opt.runtime.observability-and-performance-qualification release and memory qualification before changing cache policy or introducing more aggressive representation work.


## P0/P1 — Controlled execution performs heap-wide accounting work

**Tickets:** opt.runtime.interpreter-safepoints-and-execution-control, opt.heap.guest-allocation-and-collection  
**Confidence:** High for source behavior; runtime magnitude unmeasured.

Allocation-limited execution refreshes the complete heap estimate every 256 charged steps even when no relevant mutation occurred. The underlying gauge is not maintained across general mutable-capacity changes, so the scan is compensating for incomplete accounting rather than auditing a continuously accurate ledger.

Implement opt.heap.guest-allocation-and-collection accounting before removing opt.runtime.interpreter-safepoints-and-execution-control refreshes. Preserve legal safepoints and exact budget semantics.

## P1 — Typed routes revalidate publication invariants on each call

**Ticket:** opt.runtime.dispatch-route-and-family-execution  
**Confidence:** High.

Route selection still sorts and validates immutable arm/diagnostic metadata on every invocation. Move that work to route publication or capture, retaining only actual argument admission and least-arm selection on the warm path. This work can proceed independently of the broader type-authority redesign if the capture contract freezes all validated predicate data.


## P0/P1 — Build graph concurrency and changed-source reuse are incomplete

**Ticket:** opt.compile.package-build-scheduling-and-incrementality  
**Confidence:** High for source behavior; release impact unmeasured.

Independent package nodes cannot overlap in the inspected schedulers, and a changed-source executable prior is explicitly rejected because package-owned mutable query reconstruction is unavailable. Implement bounded DAG scheduling independently of semantic incremental reuse; the latter must use existing ARTF002/query authority.

## P0/P1 — Artifact admission copies and decodes the same immutable input repeatedly

**Ticket:** opt.artifact.io-and-validation-reuse  
**Confidence:** High.

One package load deep-copies every dependency artifact and target, admits the copied set, then decodes/parses the target again. Fix the admission interface first: borrowed/shared immutable backing plus an authenticated target receipt. Broader receipt reuse across build phases requires exact byte, dependency-prefix, producer/schema and validation-policy identity.


## Consolidated implementation order after live-tree verification

This order supersedes the initial umbrella ordering where later source work changed the facts.

| Rank | Work | Why now |
|---|---|---|
| 1 | opt.semantic.package-correctness-blockers current correctness gates | Performance qualification is censored until source-denied proof/descriptor cases and Ecom reach intended execution. Historical constructor, nominal receiver and specialized-getter first failures are no longer the active blockers. |
| 2 | opt.runtime.observability-and-performance-qualification focused instrumentation | Add only the counters needed by confirmed tickets so later changes can prove work removal and retained-resource effects. |
| 3 | opt.runtime.metadata-memory-and-resource-lifetime + opt.heap.guest-allocation-and-collection accounting/resource policy | Runtime metadata and guest heap both lack complete mutation/cardinality-aware resource contracts. opt.runtime.interpreter-safepoints-and-execution-control's periodic heap scan depends on fixing opt.heap.guest-allocation-and-collection accounting first. |
| 4 | opt.compile.package-build-scheduling-and-incrementality + opt.artifact.io-and-validation-reuse build/admission amplification | Serial package DAG execution, changed-source cold fallback, deep artifact copies and duplicate target decode are direct developer-latency work with clear subsystem boundaries. |
| 5 | opt.semantic.constructor-position-uniqueness constructor-position inference | Proven combinatorial algorithmic defect; implementation is local and semantics can be differential-tested exhaustively at small widths. |
| 6 | opt.runtime.type-relations-and-membership runtime relation setup | Local relation queries still rebuild whole-world hierarchy state. Migrate using the admitted authority foundation rather than a new cache universe. |
| 7 | opt.runtime.dispatch-route-and-family-execution route preparation | Immutable route-shape validation remains on every typed invocation and can move to coherent publication/capture while leaving value admission dynamic. |
| 8 | opt.runtime.typing-authority + opt.call.preparation-and-conformance-reuse remaining authority/preparation | Nominal prefix authority now exists; complete only the trait/projection proof surface needed by consumers, then measure Template/constrained preparation reuse. |
| 9 | opt.data.collections-text-and-iterator-allocation / opt.bytecode.lowering-and-executable-footprint local structural work | Borrowed string/join inputs and executable/lexical representation fixes are concrete but should follow higher-leverage correctness/resource/build work unless profiling promotes them. |
| 10 | opt.compile.incremental-query-locality / opt.compile.static-evaluation-reuse-and-cost / opt.artifact.installation-and-runtime-projection / opt.frontend.tokenization-and-parser-locality / opt.runtime.numeric-native-boundaries-and-value-operations measurement-gated work | Do not widen caches or representations until retained-session, evaluator-root, snapshot-retention, parser-revisit or numeric-copy attribution shows material cost. |

opt.runtime.interpreter-safepoints-and-execution-control follows opt.heap.guest-allocation-and-collection for heap accounting but its reactor-ingress cadence can be profiled independently. No JIT, type erasure, moving metadata GC or broad bytecode redesign is justified by this audit.

## Focused tickets opt.proof.runtime-authority-composition through opt.runtime.borrowed-bigint-native-operands

The sequence below refines the parent priorities without changing their verdicts. Reorder independent work when a dependency or measurement warrants it.

1. [opt.semantic.package-correctness-blockers](../../../../workflow/tasks/open/opt.semantic.package-correctness-blockers.md): Keep source-denied correctness failures together until their root causes are known.
2. [opt.runtime.observability-and-performance-qualification](../../../../workflow/tasks/open/opt.runtime.observability-and-performance-qualification.md): Establish counters and qualification baselines.
3. [opt.runtime.metadata-arena-resource-policy](../../../../workflow/tasks/open/opt.runtime.metadata-arena-resource-policy.md): Bound runtime metadata arena growth.
4. [opt.heap.guest-heap-mutation-byte-ledger](../../../../workflow/tasks/open/opt.heap.guest-heap-mutation-byte-ledger.md): Account for retained guest bytes on mutation.
5. [opt.compile.package-dag-bounded-parallel-scheduler](../../../../workflow/tasks/closed/opt.compile.package-dag-bounded-parallel-scheduler.md): Schedule the package DAG with bounded parallelism.
6. [opt.semantic.package-owned-incremental-reconstruction](../../../../workflow/tasks/closed/opt.semantic.package-owned-incremental-reconstruction.md): Reconstruct package-owned incremental semantic state.
7. [opt.artifact.borrowed-artifact-admission-receipt](../../../../workflow/tasks/closed/opt.artifact.borrowed-artifact-admission-receipt.md): Borrow artifact bytes and reuse validated admission.
8. [opt.semantic.constructor-position-uniqueness](../../../../workflow/tasks/closed/opt.semantic.constructor-position-uniqueness.md): Replace constructor-position enumeration.
9. [opt.runtime.type-relations-and-membership](../../../../workflow/tasks/open/opt.runtime.type-relations-and-membership.md): Avoid whole-world setup for local runtime relations.
10. [opt.runtime.route-plan-publication-prevalidation](../../../../workflow/tasks/closed/opt.runtime.route-plan-publication-prevalidation.md): Prevalidate immutable route plans at publication.
11. [opt.proof.runtime-authority-composition](../../../../workflow/tasks/open/opt.proof.runtime-authority-composition.md): Compose admitted runtime proof authority.
12. [opt.call.preparation-and-conformance-reuse](../../../../workflow/tasks/open/opt.call.preparation-and-conformance-reuse.md): Measure and reuse call preparation.
13. [opt.runtime.dispatch-world-batched-publication](../../../../workflow/tasks/open/opt.runtime.dispatch-world-batched-publication.md): Batch dispatch-world publication.
14. [opt.data.borrowed-string-primitive-access](../../../../workflow/tasks/closed/opt.data.borrowed-string-primitive-access.md): Borrow string and join operands.
15. [opt.bytecode.compact-bytecode-cache-site-storage](../../../../workflow/tasks/closed/opt.bytecode.compact-bytecode-cache-site-storage.md): Store caches only for eligible bytecode sites.
16. [opt.semantic.lexical-scope-symbol-index](../../../../workflow/tasks/open/opt.semantic.lexical-scope-symbol-index.md): Index active lexical bindings by symbol.
17. [opt.frontend.parser-cursor-consume-without-token-clone](../../../../workflow/tasks/closed/opt.frontend.parser-cursor-consume-without-token-clone.md): Consume discarded parser tokens without cloning.
18. [opt.runtime.borrowed-bigint-native-operands](../../../../workflow/tasks/open/opt.runtime.borrowed-bigint-native-operands.md): Borrow heap-backed BigInt operands.
