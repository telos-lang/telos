# Optimization tickets — grouped architectural issues

Audit date: 2026-12-02. Worktree `const-data`, branch `feat/const-data`, HEAD `b57dc17db6347a6f4e38e36ee6316f52ebc7a471`, dirty tree (66 entries at first inspection). Source read-only audit and documentation creation; no new tests/profiles executed. Existing evidence is linked, not presented as current-revision measurements.

## Ticket register

| ID | Broad issue | Priority | State | Primary dependencies |
|---|---|---|---|---|
| [opt.runtime.typing-authority](../../../workflow/tasks/open/opt.runtime.typing-authority.md) | Runtime typing/hierarchy authority across packages | P0 | Open / partial | None |
| [opt.call.preparation-and-conformance-reuse](../../../workflow/tasks/open/opt.call.preparation-and-conformance-reuse.md) | Generic call recipes, specialization, witness preparation | P0 | Open / partial | 001, coordinate 003 |
| [opt.runtime.metadata-memory-and-resource-lifetime](../../../workflow/tasks/open/opt.runtime.metadata-memory-and-resource-lifetime.md) | Dynamic metadata memory, ownership, resource limits | P0 | Open / partial | 001, coordinate 002 |
| [opt.runtime.type-relations-and-membership](../../../workflow/tasks/open/opt.runtime.type-relations-and-membership.md) | Relation, membership, behavioral surface and reflection kernels | P1 | Open | 001, coordinate 003 |
| [opt.compile.incremental-query-locality](../../../workflow/tasks/open/opt.compile.incremental-query-locality.md) | Semantic query locality and replay | P0–P1 | Open / profile | 010 instrumentation |
| [opt.compile.inference-and-proof-work](../../../workflow/tasks/open/opt.compile.inference-and-proof-work.md) | Inference, substitution and proof work | P1 | Open / profile | 010 instrumentation |
| [opt.compile.static-evaluation-reuse-and-cost](../../../workflow/tasks/open/opt.compile.static-evaluation-reuse-and-cost.md) | Static evaluation and memo cost/reuse | P1 | Open / partial foundations | 009 correctness, 010 instrumentation |
| [opt.artifact.installation-and-runtime-projection](../../../workflow/tasks/open/opt.artifact.installation-and-runtime-projection.md) | Runtime artifact projection and installation | P1 | Open / profile | 001, 003 |
| [opt.semantic.package-correctness-blockers](../../../workflow/tasks/open/opt.semantic.package-correctness-blockers.md) | Ecom and conformance correctness qualification blockers | P0 | Open / blocking | 001 for reflective gate only |
| [opt.runtime.observability-and-performance-qualification](../../../workflow/tasks/open/opt.runtime.observability-and-performance-qualification.md) | Release baselines, memory, structural and package gates | P0 | Open / partial | None for instrumentation; all for final qualification |

## Audit conclusions and ownership

The previous handoff is not a current backlog: closed recipe reuse, borrowed caller/evidence slots, metadata-only specialization hierarchy reuse, unconstrained conformance bypass, and shared evidence payloads are already present and have focused evidence. These are partial mitigations, not completed broad tickets. See [achieved logs](../logs/README.md).

The strongest new correctness evidence is cross-pool snapshot authority conflict (001) and latest Ecom post-family artifact validator failure (009). The newest Ecom error is no exact variant-constructor authority, not the older const operand or Family getter incident. General relations still reconstruct hierarchy (004), templates remain deliberately uncached (002), overlay accounting/lifetimes are incomplete (003), static evaluation already memoizes (007). Compiler replay and solver cost ranking needs attribution (005/006); artifact retention and dispatch-world cloning need independent install profiles (008). Do not treat source risks as measured bottlenecks.

One ticket per architectural root, with grouped findings and acceptance tests, not one ticket per function/counter/test. opt.semantic.package-correctness-blockers is a correctness blocker ticket, not a claimed optimization. opt.runtime.observability-and-performance-qualification starts first for measurement, closes last. Begin 001 and 009 immediately, then 002/003/004; compiler profiling can proceed independently. Use at most two read-only explorers at a time if supported, with primary agent owning implementation. Do not duplicate existing workstreams or open micro-tickets for individual steps here.

## Ticket lifecycle

These are umbrella planning issue IDs, not canonical implementation-program identifiers. Map to [first subplan tasks](../01-initial-typing-performance/TASKS.md), [acceptance](../01-initial-typing-performance/ACCEPTANCE.md), and existing PERF/SEMA/ARTF/stabilization programs. Record source ownership, assigned implementer, dependencies and concrete progress in each ticket as work proceeds. States: OPEN, IN_PROGRESS, BLOCKED, VERIFIED, CLOSED. Mark VERIFIED only on relevant correctness and structural/measured evidence; CLOSED requires acceptance and linked achieved-improvement logs (or correctness evidence for blocker tickets). Partial fixes remain visible in logs, not separate tickets. Do not claim a complete gate from a synthetic fixture or historical run.

Deferred work: JIT, broad VM opcode tuning, representation specialization, collection/iterator micro-optimization and GC algorithm replacement belong to later subplans after architecture qualification; they are not asserted current measured defects here.

## Solution design expansion — 2026-12-02

Each ticket now includes a recommended architecture, concrete ownership and validity contracts, alternatives/trade-offs, ordered integration steps and adversarial verification. These are implementation directions, not ratified language changes or completed source work.

The key architectural direction is to derive a narrow runtime query projection from the existing validated ComposedArtifactSemanticBase / ExternalSemanticSessionSeed aggregate rather than invent a synthetic snapshot or select the newest package snapshot. Coordinate semantic authority (001), prepared calls (002), arena/resource ownership (003), common relation operations (004) and executable projection (008). Keep semantic authority, executable capture and arena identity distinct. Closed/empty recipe and unconstrained evidence improvements remain intact.

Compiler tickets (005–007) reuse the existing query database, proof controls, frozen stores and static memo accounting. Profile actual repeat work before introducing shared caches; preserve provenance, logical budget and exact evidence. Ticket 010 instruments independently and gates final qualification.

The concurrent structural invocation candidate now passes 32 wire tests, but the source-denied associated variant family fixture returned 0 rather than 42. Ticket 009 documents the candidate admission contract and directs diagnosis of the execution mismatch before Ecom requalification. No new build or test was executed by this documentation audit. The later split diagnostic was incomplete at inspection.

**Implementation order:** start 010 instrumentation and 009 focused correctness work immediately; establish 001 authority design and projection; then 002 and 004 migrate consumers under the 003 ownership policy, with 008 projection/install profiling. Compiler locality/solver/static investigation can proceed independently with shared instrumentation. Each ticket has a more detailed delivery order; do not interpret the broad sequence as a prohibition on independent safe fixes.

## Extended performance audit — VM, frontend, builds and storage

2026-12-02, same HEAD b57dc17db with concurrent dirty changes. Nine additional grouped tickets complement, not replace, opt.runtime.typing-authority–010. Existing PERF001/002/003/004/007, MEMM001, COLL007, ARTF001/002 and BUILDWORK owners remain authoritative; link accepted execution work to them. These are source-confirmed work-removal opportunities and profiling priorities, not fresh benchmark rankings.

| ID | Broad issue | Priority | Strongest finding |
|---|---|---|---|
| [opt.runtime.dispatch-route-and-family-execution](../../../workflow/tasks/open/opt.runtime.dispatch-route-and-family-execution.md) | Dispatch route/Family preparation | P0–P1 | Immutable route validation/sorting per call |
| [opt.runtime.interpreter-safepoints-and-execution-control](../../../workflow/tasks/open/opt.runtime.interpreter-safepoints-and-execution-control.md) | Interpreter polling and execution control | P0–P1 | Full heap refresh every 256 limited steps, per-opcode ingress |
| [opt.heap.guest-allocation-and-collection](../../../workflow/tasks/open/opt.heap.guest-allocation-and-collection.md) | Guest heap and GC pressure | P0–P1 | Object-count trigger, incomplete mutable byte ledger, repeat sweep scan |
| [opt.data.collections-text-and-iterator-allocation](../../../workflow/tasks/open/opt.data.collections-text-and-iterator-allocation.md) | Collection/text iteration allocation | P1 | Owned string operand clones and list copy in join |
| [opt.frontend.tokenization-and-parser-locality](../../../workflow/tasks/open/opt.frontend.tokenization-and-parser-locality.md) | Native/guest frontend | P1 | Token payload clones, repeated lookahead risk |
| [opt.compile.package-build-scheduling-and-incrementality](../../../workflow/tasks/open/opt.compile.package-build-scheduling-and-incrementality.md) | Build scheduling and changed-source reuse | P0 | Sequential jobs loop, explicit warm-start rejection |
| [opt.artifact.io-and-validation-reuse](../../../workflow/tasks/open/opt.artifact.io-and-validation-reuse.md) | Artifact bytes/admission | P0–P1 | Deep dependency copy, target decoded twice |
| [opt.bytecode.lowering-and-executable-footprint](../../../workflow/tasks/open/opt.bytecode.lowering-and-executable-footprint.md) | Lowering/executable footprint | P1–P2 | Two dense cache entries per opcode, linear lexical lookup |
| [opt.runtime.numeric-native-boundaries-and-value-operations](../../../workflow/tasks/open/opt.runtime.numeric-native-boundaries-and-value-operations.md) | Native numeric/value preparation | P1–P2 | Owned BigInt operands; existing small-int fast paths |

Cross-ticket boundaries: 008 owns runtime projection and dispatch world publication; 017 owns raw bytes and repeated validation; 016 owns package graph scheduling/cache orchestration; 005 owns semantic query dependency locality; 015 owns parsing work. 003 owns runtime typing metadata, 013 guest heap, 012 interpreter control using 013 accounting; 002 owns type/witness preparation, 011 executable route/Family selection, 019 native operand preparation. 010 remains final qualification across all accepted tickets, with independently profiled later-stage work if it is not needed for initial typing milestone. No automatic requirement to complete every speculative P2 improvement before initial qualification.

Recommended immediate parallel investigations (max two explorers): build/admission (016/017) and guest budget/route (011/012/013); primary implementer handles proven corrections under existing program ownership. Continue 001/009 correctness in parallel where safe. Prioritize actual release/profile evidence; do not reimplement existing inline caches, immediate arithmetic, persistent collection traversal, frozen stores, stat index, GC low-yield backoff or opcode fusion. Native/guest parser are distinct workloads. No new executable test or profile was run in this audit.


## 2026-12-03 verification batch 1

The first live-tree verification batch covers opt.runtime.typing-authority through opt.runtime.type-relations-and-membership. Verdicts: opt.runtime.typing-authority PARTIALLY CONFIRMED with its nominal cross-package reproducer superseded, opt.call.preparation-and-conformance-reuse PARTIALLY CONFIRMED, opt.runtime.metadata-memory-and-resource-lifetime CONFIRMED for resource governance, opt.runtime.type-relations-and-membership CONFIRMED. Later tickets remain pending and have not been assigned synthetic verdicts.

The main correction to the previous register is scope. `ArtifactReceiverAuthority` now resolves the previously failing owner-routed nominal receiver path, and the fresh source-denied reflection regression passes. opt.runtime.typing-authority remains open for direct recency-selected proof/projection consumers and incomplete trait-proof composition. Several other runtime typing optimizations are already implemented, so opt.call.preparation-and-conformance-reuse now targets Template and constrained lanes rather than closed/empty preparation. opt.runtime.metadata-memory-and-resource-lifetime retains the missing lifetime/budget problem despite payload sharing. opt.runtime.type-relations-and-membership remains a direct whole-world setup defect and should reuse the admitted authority model rather than invent a parallel one.

Detailed evidence: `../audits/2026-12-03-architecture-verification/`.


## 2026-12-03 verification batch 2

opt.runtime.dispatch-route-and-family-execution, opt.runtime.interpreter-safepoints-and-execution-control and opt.heap.guest-allocation-and-collection are CONFIRMED at source level. Route selection still repeats immutable route validation per invocation. Allocation-limited execution still performs periodic full-heap byte refreshes, while reactor ingress is entered at every dispatch safepoint. Heap accounting remains mutation-incomplete and normal collection pressure remains object-count based.

The current source contains important mitigations that must be preserved: inactive reactor sources skip the OS readiness poll; GC remains safepoint-latched; low-yield collections use the existing backoff; Buffer/BoundedStorage and persistent hash-node estimates already include additional retained payload. These tickets should target the residual repeated work rather than replace established GC or dispatch mechanisms.


## 2026-12-03 verification batch 3

opt.compile.package-build-scheduling-and-incrementality and opt.artifact.io-and-validation-reuse are CONFIRMED at source level. Archon's inspected library schedulers remain serial despite the bounded-parallel scheduler contract, and edited package-owned source still falls back because mutable query reconstruction is unavailable. Package loading still deep-copies all artifact blobs for admission and re-decodes/re-parses the target in the same load operation.

Keep package scheduling, semantic incremental reuse and artifact admission receipts as separate implementation boundaries. Parallel workers do not solve semantic replay; admission receipts do not authorize stale dependency prefixes; neither should weaken existing artifact validation.


## 2026-12-03 verification batch 4

Compiler verification narrows the broad tickets rather than treating every general-purpose mechanism as a defect. opt.compile.incremental-query-locality is NEEDS MEASUREMENT: current query lifecycle and invalidation instrumentation is substantial, but no retained-session evidence in this audit proves redundant identical-input replay. opt.compile.static-evaluation-reuse-and-cost is also NEEDS MEASUREMENT: application/call memoization is active and nested evaluators already share application memo state.

opt.compile.inference-and-proof-work remains PARTIALLY CONFIRMED. Its independent constructor-position defect is closed as [opt.semantic.constructor-position-uniqueness](../../../workflow/tasks/closed/opt.semantic.constructor-position-uniqueness.md): production inference no longer materializes `C(n,k)` embeddings and instead detects unique subsequence matches with leftmost/rightmost linear scans. The all-unknown trailing convention is preserved. The achieved log records structural evidence; package timing and workload frequency remain open under opt.runtime.observability-and-performance-qualification.


## 2026-12-03 verification batch 5

opt.artifact.installation-and-runtime-projection is PARTIALLY CONFIRMED, opt.runtime.observability-and-performance-qualification CONFIRMED as a measurement gap, opt.data.collections-text-and-iterator-allocation CONFIRMED, opt.frontend.tokenization-and-parser-locality PARTIALLY CONFIRMED, opt.bytecode.lowering-and-executable-footprint CONFIRMED and opt.runtime.numeric-native-boundaries-and-value-operations PARTIALLY CONFIRMED.

The ticket scopes are narrower than the original audit where necessary. Full semantic snapshot retention is not counted as duplicate bytes without ownership measurement; native parser token clones are concrete but guest lookahead scaling is not yet measured; BigInt operand cloning is concrete while VM argument copies may be required by reentry/rooting. The audit separates those facts instead of assigning one blanket performance claim to each subsystem.

## Focused tickets opt.proof.runtime-authority-composition through opt.runtime.borrowed-bigint-native-operands

These focused child tickets isolate work from the existing umbrella tickets. They inherit the cited findings, not independent verification verdicts. The parent tickets retain subsystem ownership. [opt.semantic.package-correctness-blockers](../../../workflow/tasks/open/opt.semantic.package-correctness-blockers.md) remains undivided pending independent root-cause evidence.

| Focused ticket | Umbrella | Work | Priority | State | Dependencies |
|---|---|---|---|---|---|
| [opt.proof.runtime-authority-composition](../../../workflow/tasks/open/opt.proof.runtime-authority-composition.md) | [opt.runtime.typing-authority](../../../workflow/tasks/open/opt.runtime.typing-authority.md) | Compose admitted runtime proof authority | P0 | Open | opt.runtime.observability-and-performance-qualification for measurement; coordinate opt.call.preparation-and-conformance-reuse and opt.runtime.type-relations-and-membership |
| [opt.runtime.dispatch-world-batched-publication](../../../workflow/tasks/open/opt.runtime.dispatch-world-batched-publication.md) | [opt.artifact.installation-and-runtime-projection](../../../workflow/tasks/open/opt.artifact.installation-and-runtime-projection.md) | Batch dispatch-world publication | P1 | Open | opt.runtime.observability-and-performance-qualification for install/copy counters |
| [opt.compile.package-dag-bounded-parallel-scheduler](../../../workflow/tasks/closed/opt.compile.package-dag-bounded-parallel-scheduler.md) | [opt.compile.package-build-scheduling-and-incrementality](../../../workflow/tasks/open/opt.compile.package-build-scheduling-and-incrementality.md) | Schedule the package DAG with bounded parallelism | P0 | CLOSED / STRUCTURAL_VERIFIED | Dependency closure and memory cap remain under opt.compile.package-dag-locality |
| [opt.semantic.package-owned-incremental-reconstruction](../../../workflow/tasks/closed/opt.semantic.package-owned-incremental-reconstruction.md) | [opt.compile.package-build-scheduling-and-incrementality](../../../workflow/tasks/open/opt.compile.package-build-scheduling-and-incrementality.md) | Reconstruct package-owned incremental semantic state | P0 | CLOSED / STRUCTURAL_VERIFIED | Release qualification remains under opt.runtime.observability-and-performance-qualification |
| [opt.data.borrowed-string-primitive-access](../../../workflow/tasks/closed/opt.data.borrowed-string-primitive-access.md) | [opt.data.collections-text-and-iterator-allocation](../../../workflow/tasks/open/opt.data.collections-text-and-iterator-allocation.md) | Borrow string and join operands | P1 | CLOSED / STRUCTURAL_VERIFIED | Package baseline failures recorded in rank 4 evidence |
| [opt.frontend.parser-cursor-consume-without-token-clone](../../../workflow/tasks/closed/opt.frontend.parser-cursor-consume-without-token-clone.md) | [opt.frontend.tokenization-and-parser-locality](../../../workflow/tasks/open/opt.frontend.tokenization-and-parser-locality.md) | Consume discarded parser tokens without cloning | P2 | CLOSED / STRUCTURAL_VERIFIED | Two unrelated parser baseline failures recorded in rank 8 evidence |
| [opt.bytecode.compact-bytecode-cache-site-storage](../../../workflow/tasks/closed/opt.bytecode.compact-bytecode-cache-site-storage.md) | [opt.bytecode.lowering-and-executable-footprint](../../../workflow/tasks/open/opt.bytecode.lowering-and-executable-footprint.md) | Store caches only for eligible bytecode sites | P1–P2 | CLOSED / STRUCTURAL_VERIFIED | opt.call.predecoded-call-sites ranks 9–10 evidence |
| [opt.semantic.lexical-scope-symbol-index](../../../workflow/tasks/open/opt.semantic.lexical-scope-symbol-index.md) | [opt.bytecode.lowering-and-executable-footprint](../../../workflow/tasks/open/opt.bytecode.lowering-and-executable-footprint.md) | Index active lexical bindings by symbol | P1–P2 | Open | opt.runtime.observability-and-performance-qualification for lookup-work measurement |
| [opt.heap.guest-heap-mutation-byte-ledger](../../../workflow/tasks/open/opt.heap.guest-heap-mutation-byte-ledger.md) | [opt.heap.guest-allocation-and-collection](../../../workflow/tasks/open/opt.heap.guest-allocation-and-collection.md) | Account for retained guest bytes on mutation | P0–P1 | Open | opt.runtime.observability-and-performance-qualification for counters; removes an accounting prerequisite for opt.runtime.interpreter-safepoints-and-execution-control |
| [opt.runtime.metadata-arena-resource-policy](../../../workflow/tasks/open/opt.runtime.metadata-arena-resource-policy.md) | [opt.runtime.metadata-memory-and-resource-lifetime](../../../workflow/tasks/open/opt.runtime.metadata-memory-and-resource-lifetime.md) | Bound runtime metadata arena growth | P0–P1 | Open | opt.runtime.observability-and-performance-qualification for counters; coordinate opt.call.preparation-and-conformance-reuse and opt.proof.runtime-authority-composition |
| [opt.artifact.borrowed-artifact-admission-receipt](../../../workflow/tasks/closed/opt.artifact.borrowed-artifact-admission-receipt.md) | [opt.artifact.io-and-validation-reuse](../../../workflow/tasks/open/opt.artifact.io-and-validation-reuse.md) | Borrow artifact bytes and reuse validated admission | P0–P1 | CLOSED / STRUCTURAL_VERIFIED | Broader artifact I/O remains under opt.artifact.io-and-validation-reuse |
| [opt.runtime.route-plan-publication-prevalidation](../../../workflow/tasks/closed/opt.runtime.route-plan-publication-prevalidation.md) | [opt.runtime.dispatch-route-and-family-execution](../../../workflow/tasks/open/opt.runtime.dispatch-route-and-family-execution.md) | Prevalidate immutable route plans at publication | P1 | CLOSED / MEASURED_VERIFIED | Broader dispatch and Family work remains under opt.runtime.dispatch-route-and-family-execution |
| [opt.runtime.borrowed-bigint-native-operands](../../../workflow/tasks/open/opt.runtime.borrowed-bigint-native-operands.md) | [opt.runtime.numeric-native-boundaries-and-value-operations](../../../workflow/tasks/open/opt.runtime.numeric-native-boundaries-and-value-operations.md) | Borrow heap-backed BigInt operands | P2 | Open / measure first | opt.runtime.observability-and-performance-qualification for limb-copy attribution; profile before implementation |

## 2026-12-05 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../../semantic-compilation-next-wave/README.md) records the residual tasks at audit baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. opt.compile.qualification-baseline/014–017/023 coordinate measurement, artifact and package residuals; opt.compile.pre-provider-query-gates–006 own remaining incremental provider locality. Historical findings and evidence below/above retain their original date and scope; neither historical OPEN nor CLOSED labels alone establish current acceptance. See the next-wave status and verification matrix for exact ownership and gates. No fresh release benchmark or production implementation is claimed by this documentation update.
