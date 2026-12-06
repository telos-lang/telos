# Optimization tickets — grouped architectural issues

Audit date: 2026-12-02. Worktree `const-data`, branch `feat/const-data`, HEAD `b57dc17db6347a6f4e38e36ee6316f52ebc7a471`, dirty tree (66 entries at first inspection). Source read-only audit and documentation creation; no new tests/profiles executed. Existing evidence is linked, not presented as current-revision measurements.

## Ticket register

| ID | Broad issue | Priority | State | Primary dependencies |
|---|---|---|---|---|
| [OPT-001](../../../workflow/tasks/open/optimization/OPT-001-runtime-typing-authority.md) | Runtime typing/hierarchy authority across packages | P0 | Open / partial | None |
| [OPT-002](../../../workflow/tasks/open/optimization/OPT-002-call-preparation-and-conformance-reuse.md) | Generic call recipes, specialization, witness preparation | P0 | Open / partial | 001, coordinate 003 |
| [OPT-003](../../../workflow/tasks/open/optimization/OPT-003-runtime-metadata-memory-and-resource-lifetime.md) | Dynamic metadata memory, ownership, resource limits | P0 | Open / partial | 001, coordinate 002 |
| [OPT-004](../../../workflow/tasks/open/optimization/OPT-004-runtime-type-relations-and-membership.md) | Relation, membership, behavioral surface and reflection kernels | P1 | Open | 001, coordinate 003 |
| [OPT-005](../../../workflow/tasks/open/optimization/OPT-005-compiler-incremental-query-locality.md) | Semantic query locality and replay | P0–P1 | Open / profile | 010 instrumentation |
| [OPT-006](../../../workflow/tasks/open/optimization/OPT-006-compiler-inference-and-proof-work.md) | Inference, substitution and proof work | P1 | Open / profile | 010 instrumentation |
| [OPT-007](../../../workflow/tasks/open/optimization/OPT-007-static-evaluation-reuse-and-cost.md) | Static evaluation and memo cost/reuse | P1 | Open / partial foundations | 009 correctness, 010 instrumentation |
| [OPT-008](../../../workflow/tasks/open/optimization/OPT-008-artifact-installation-and-runtime-projection.md) | Runtime artifact projection and installation | P1 | Open / profile | 001, 003 |
| [OPT-009](../../../workflow/tasks/open/optimization/OPT-009-package-semantic-correctness-blockers.md) | Ecom and conformance correctness qualification blockers | P0 | Open / blocking | 001 for reflective gate only |
| [OPT-010](../../../workflow/tasks/open/optimization/OPT-010-observability-and-performance-qualification.md) | Release baselines, memory, structural and package gates | P0 | Open / partial | None for instrumentation; all for final qualification |

## Audit conclusions and ownership

The previous handoff is not a current backlog: closed recipe reuse, borrowed caller/evidence slots, metadata-only specialization hierarchy reuse, unconstrained conformance bypass, and shared evidence payloads are already present and have focused evidence. These are partial mitigations, not completed broad tickets. See [achieved logs](../logs/README.md).

The strongest new correctness evidence is cross-pool snapshot authority conflict (001) and latest Ecom post-family artifact validator failure (009). The newest Ecom error is no exact variant-constructor authority, not the older const operand or Family getter incident. General relations still reconstruct hierarchy (004), templates remain deliberately uncached (002), overlay accounting/lifetimes are incomplete (003), static evaluation already memoizes (007). Compiler replay and solver cost ranking needs attribution (005/006); artifact retention and dispatch-world cloning need independent install profiles (008). Do not treat source risks as measured bottlenecks.

One ticket per architectural root, with grouped findings and acceptance tests, not one ticket per function/counter/test. OPT-009 is a correctness blocker ticket, not a claimed optimization. OPT-010 starts first for measurement, closes last. Begin 001 and 009 immediately, then 002/003/004; compiler profiling can proceed independently. Use at most two read-only explorers at a time if supported, with primary agent owning implementation. Do not duplicate existing workstreams or open micro-tickets for individual steps here.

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

2026-12-02, same HEAD b57dc17db with concurrent dirty changes. Nine additional grouped tickets complement, not replace, OPT-001–010. Existing PERF001/002/003/004/007, MEMM001, COLL007, ARTF001/002 and BUILDWORK owners remain authoritative; link accepted execution work to them. These are source-confirmed work-removal opportunities and profiling priorities, not fresh benchmark rankings.

| ID | Broad issue | Priority | Strongest finding |
|---|---|---|---|
| [OPT-011](../../../workflow/tasks/open/optimization/OPT-011-dispatch-route-and-family-execution.md) | Dispatch route/Family preparation | P0–P1 | Immutable route validation/sorting per call |
| [OPT-012](../../../workflow/tasks/open/optimization/OPT-012-interpreter-safepoints-and-execution-control.md) | Interpreter polling and execution control | P0–P1 | Full heap refresh every 256 limited steps, per-opcode ingress |
| [OPT-013](../../../workflow/tasks/open/optimization/OPT-013-guest-heap-allocation-and-collection.md) | Guest heap and GC pressure | P0–P1 | Object-count trigger, incomplete mutable byte ledger, repeat sweep scan |
| [OPT-014](../../../workflow/tasks/open/optimization/OPT-014-collections-text-and-iterator-allocation.md) | Collection/text iteration allocation | P1 | Owned string operand clones and list copy in join |
| [OPT-015](../../../workflow/tasks/open/optimization/OPT-015-frontend-tokenization-and-parser-locality.md) | Native/guest frontend | P1 | Token payload clones, repeated lookahead risk |
| [OPT-016](../../../workflow/tasks/open/optimization/OPT-016-package-build-scheduling-and-incrementality.md) | Build scheduling and changed-source reuse | P0 | Sequential jobs loop, explicit warm-start rejection |
| [OPT-017](../../../workflow/tasks/open/optimization/OPT-017-artifact-io-and-validation-reuse.md) | Artifact bytes/admission | P0–P1 | Deep dependency copy, target decoded twice |
| [OPT-018](../../../workflow/tasks/open/optimization/OPT-018-bytecode-lowering-and-executable-footprint.md) | Lowering/executable footprint | P1–P2 | Two dense cache entries per opcode, linear lexical lookup |
| [OPT-019](../../../workflow/tasks/open/optimization/OPT-019-numeric-native-boundaries-and-value-operations.md) | Native numeric/value preparation | P1–P2 | Owned BigInt operands; existing small-int fast paths |

Cross-ticket boundaries: 008 owns runtime projection and dispatch world publication; 017 owns raw bytes and repeated validation; 016 owns package graph scheduling/cache orchestration; 005 owns semantic query dependency locality; 015 owns parsing work. 003 owns runtime typing metadata, 013 guest heap, 012 interpreter control using 013 accounting; 002 owns type/witness preparation, 011 executable route/Family selection, 019 native operand preparation. 010 remains final qualification across all accepted tickets, with independently profiled later-stage work if it is not needed for initial typing milestone. No automatic requirement to complete every speculative P2 improvement before initial qualification.

Recommended immediate parallel investigations (max two explorers): build/admission (016/017) and guest budget/route (011/012/013); primary implementer handles proven corrections under existing program ownership. Continue 001/009 correctness in parallel where safe. Prioritize actual release/profile evidence; do not reimplement existing inline caches, immediate arithmetic, persistent collection traversal, frozen stores, stat index, GC low-yield backoff or opcode fusion. Native/guest parser are distinct workloads. No new executable test or profile was run in this audit.


## 2026-12-03 verification batch 1

The first live-tree verification batch covers OPT-001 through OPT-004. Verdicts: OPT-001 PARTIALLY CONFIRMED with its nominal cross-package reproducer superseded, OPT-002 PARTIALLY CONFIRMED, OPT-003 CONFIRMED for resource governance, OPT-004 CONFIRMED. Later tickets remain pending and have not been assigned synthetic verdicts.

The main correction to the previous register is scope. `ArtifactReceiverAuthority` now resolves the previously failing owner-routed nominal receiver path, and the fresh source-denied reflection regression passes. OPT-001 remains open for direct recency-selected proof/projection consumers and incomplete trait-proof composition. Several other runtime typing optimizations are already implemented, so OPT-002 now targets Template and constrained lanes rather than closed/empty preparation. OPT-003 retains the missing lifetime/budget problem despite payload sharing. OPT-004 remains a direct whole-world setup defect and should reuse the admitted authority model rather than invent a parallel one.

Detailed evidence: `../audits/2026-12-03-architecture-verification/`.


## 2026-12-03 verification batch 2

OPT-011, OPT-012 and OPT-013 are CONFIRMED at source level. Route selection still repeats immutable route validation per invocation. Allocation-limited execution still performs periodic full-heap byte refreshes, while reactor ingress is entered at every dispatch safepoint. Heap accounting remains mutation-incomplete and normal collection pressure remains object-count based.

The current source contains important mitigations that must be preserved: inactive reactor sources skip the OS readiness poll; GC remains safepoint-latched; low-yield collections use the existing backoff; Buffer/BoundedStorage and persistent hash-node estimates already include additional retained payload. These tickets should target the residual repeated work rather than replace established GC or dispatch mechanisms.


## 2026-12-03 verification batch 3

OPT-016 and OPT-017 are CONFIRMED at source level. Archon's inspected library schedulers remain serial despite the bounded-parallel scheduler contract, and edited package-owned source still falls back because mutable query reconstruction is unavailable. Package loading still deep-copies all artifact blobs for admission and re-decodes/re-parses the target in the same load operation.

Keep package scheduling, semantic incremental reuse and artifact admission receipts as separate implementation boundaries. Parallel workers do not solve semantic replay; admission receipts do not authorize stale dependency prefixes; neither should weaken existing artifact validation.


## 2026-12-03 verification batch 4

Compiler verification narrows the broad tickets rather than treating every general-purpose mechanism as a defect. OPT-005 is NEEDS MEASUREMENT: current query lifecycle and invalidation instrumentation is substantial, but no retained-session evidence in this audit proves redundant identical-input replay. OPT-007 is also NEEDS MEASUREMENT: application/call memoization is active and nested evaluators already share application memo state.

OPT-006 remains PARTIALLY CONFIRMED. Its independent constructor-position defect is closed as [OPT-020](../../../workflow/tasks/closed/optimization/OPT-020-constructor-position-uniqueness.md): production inference no longer materializes `C(n,k)` embeddings and instead detects unique subsequence matches with leftmost/rightmost linear scans. The all-unknown trailing convention is preserved. The achieved log records structural evidence; package timing and workload frequency remain open under OPT-010.


## 2026-12-03 verification batch 5

OPT-008 is PARTIALLY CONFIRMED, OPT-010 CONFIRMED as a measurement gap, OPT-014 CONFIRMED, OPT-015 PARTIALLY CONFIRMED, OPT-018 CONFIRMED and OPT-019 PARTIALLY CONFIRMED.

The ticket scopes are narrower than the original audit where necessary. Full semantic snapshot retention is not counted as duplicate bytes without ownership measurement; native parser token clones are concrete but guest lookahead scaling is not yet measured; BigInt operand cloning is concrete while VM argument copies may be required by reentry/rooting. The audit separates those facts instead of assigning one blanket performance claim to each subsystem.

## Focused tickets OPT-021 through OPT-033

These focused child tickets isolate work from the existing umbrella tickets. They inherit the cited findings, not independent verification verdicts. The parent tickets retain subsystem ownership. [OPT-009](../../../workflow/tasks/open/optimization/OPT-009-package-semantic-correctness-blockers.md) remains undivided pending independent root-cause evidence.

| Focused ticket | Umbrella | Work | Priority | State | Dependencies |
|---|---|---|---|---|---|
| [OPT-021](../../../workflow/tasks/open/optimization/OPT-021-runtime-proof-authority-composition.md) | [OPT-001](../../../workflow/tasks/open/optimization/OPT-001-runtime-typing-authority.md) | Compose admitted runtime proof authority | P0 | Open | OPT-010 for measurement; coordinate OPT-002 and OPT-004 |
| [OPT-022](../../../workflow/tasks/open/optimization/OPT-022-dispatch-world-batched-publication.md) | [OPT-008](../../../workflow/tasks/open/optimization/OPT-008-artifact-installation-and-runtime-projection.md) | Batch dispatch-world publication | P1 | Open | OPT-010 for install/copy counters |
| [OPT-023](../../../workflow/tasks/closed/optimization/OPT-023-package-dag-bounded-parallel-scheduler.md) | [OPT-016](../../../workflow/tasks/open/optimization/OPT-016-package-build-scheduling-and-incrementality.md) | Schedule the package DAG with bounded parallelism | P0 | CLOSED / STRUCTURAL_VERIFIED | Dependency closure and memory cap remain under SCN-017 |
| [OPT-024](../../../workflow/tasks/closed/optimization/OPT-024-package-owned-semantic-incremental-reconstruction.md) | [OPT-016](../../../workflow/tasks/open/optimization/OPT-016-package-build-scheduling-and-incrementality.md) | Reconstruct package-owned incremental semantic state | P0 | CLOSED / STRUCTURAL_VERIFIED | Release qualification remains under OPT-010 |
| [OPT-025](../../../workflow/tasks/closed/optimization/OPT-025-borrowed-string-primitive-access.md) | [OPT-014](../../../workflow/tasks/open/optimization/OPT-014-collections-text-and-iterator-allocation.md) | Borrow string and join operands | P1 | CLOSED / STRUCTURAL_VERIFIED | Package baseline failures recorded in rank 4 evidence |
| [OPT-026](../../../workflow/tasks/closed/optimization/OPT-026-parser-cursor-consume-without-token-clone.md) | [OPT-015](../../../workflow/tasks/open/optimization/OPT-015-frontend-tokenization-and-parser-locality.md) | Consume discarded parser tokens without cloning | P2 | CLOSED / STRUCTURAL_VERIFIED | Two unrelated parser baseline failures recorded in rank 8 evidence |
| [OPT-027](../../../workflow/tasks/closed/optimization/OPT-027-compact-bytecode-cache-site-storage.md) | [OPT-018](../../../workflow/tasks/open/optimization/OPT-018-bytecode-lowering-and-executable-footprint.md) | Store caches only for eligible bytecode sites | P1–P2 | CLOSED / STRUCTURAL_VERIFIED | RTO-002 ranks 9–10 evidence |
| [OPT-028](../../../workflow/tasks/open/optimization/OPT-028-lexical-scope-symbol-index.md) | [OPT-018](../../../workflow/tasks/open/optimization/OPT-018-bytecode-lowering-and-executable-footprint.md) | Index active lexical bindings by symbol | P1–P2 | Open | OPT-010 for lookup-work measurement |
| [OPT-029](../../../workflow/tasks/open/optimization/OPT-029-guest-heap-mutation-byte-ledger.md) | [OPT-013](../../../workflow/tasks/open/optimization/OPT-013-guest-heap-allocation-and-collection.md) | Account for retained guest bytes on mutation | P0–P1 | Open | OPT-010 for counters; removes an accounting prerequisite for OPT-012 |
| [OPT-030](../../../workflow/tasks/open/optimization/OPT-030-runtime-metadata-arena-resource-policy.md) | [OPT-003](../../../workflow/tasks/open/optimization/OPT-003-runtime-metadata-memory-and-resource-lifetime.md) | Bound runtime metadata arena growth | P0–P1 | Open | OPT-010 for counters; coordinate OPT-002 and OPT-021 |
| [OPT-031](../../../workflow/tasks/closed/optimization/OPT-031-borrowed-artifact-admission-receipt.md) | [OPT-017](../../../workflow/tasks/open/optimization/OPT-017-artifact-io-and-validation-reuse.md) | Borrow artifact bytes and reuse validated admission | P0–P1 | CLOSED / STRUCTURAL_VERIFIED | Broader artifact I/O remains under OPT-017 |
| [OPT-032](../../../workflow/tasks/closed/optimization/OPT-032-route-plan-publication-prevalidation.md) | [OPT-011](../../../workflow/tasks/open/optimization/OPT-011-dispatch-route-and-family-execution.md) | Prevalidate immutable route plans at publication | P1 | CLOSED / MEASURED_VERIFIED | Broader dispatch and Family work remains under OPT-011 |
| [OPT-033](../../../workflow/tasks/open/optimization/OPT-033-borrowed-bigint-native-operands.md) | [OPT-019](../../../workflow/tasks/open/optimization/OPT-019-numeric-native-boundaries-and-value-operations.md) | Borrow heap-backed BigInt operands | P2 | Open / measure first | OPT-010 for limb-copy attribution; profile before implementation |

## 2026-12-05 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../../semantic-compilation-next-wave/README.md) records the residual tasks at audit baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. SCN-001/014–017/023 coordinate measurement, artifact and package residuals; SCN-002–006 own remaining incremental provider locality. Historical findings and evidence below/above retain their original date and scope; neither historical OPEN nor CLOSED labels alone establish current acceptance. See the next-wave status and verification matrix for exact ownership and gates. No fresh release benchmark or production implementation is claimed by this documentation update.
