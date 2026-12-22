---
ticket_code: T0106
---

# opt.compile.package-dag-locality — Limit package worker dependencies and coordinate worker memory

Priority: **P1 workspace**  
State: **OPEN**
Dependencies: 001, 016 (optional shared backing)  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.compile.package-dag-bounded-parallel-scheduler](../closed/opt.compile.package-dag-bounded-parallel-scheduler.md)
- [opt.compile.package-build-scheduling-and-incrementality](opt.compile.package-build-scheduling-and-incrementality.md)
- [opt.semantic.parallelism-prerequisites](../planned/opt.semantic.parallelism-prerequisites.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Parallel scheduler exists, but each ready task clones guard.built and injects all completed packages. BuiltPackage is path+digest, not raw bytes. Broad DAG bookkeeping grows quadratically; --jobs alone does not bound aggregate memory.

## Source anchors

`archon/src/scheduler.rs::WorkspaceBuildExecutor::compile_libraries`; `archon/src/build.rs::Builder/BuiltPackage/build_libraries`; `archon graph closures`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Precompute exact required dependency closure by operation mode including dev overlays only where authorized. Under lock collect just needed receipts; avoid cloning entire map and duplicate injection; share immutable graph. Check every entry route including legacy sequential path. Maintain one task per exact package key and deterministic diagnostics/result order; detect missing/cyclic unscheduled nodes instead of returning incomplete success. Add shared worker permits and measured memory admission policy with conservative defaults; never deadlock when one large task exceeds estimate. Preserve prerequisite failure/cancellation and atomic publication.

## Invariants and acceptance

Diamond/chain/wide DAG at jobs=1/2/4: one build per node, exact injected dependencies, no unrelated receipts, deterministic outputs/failure behavior, worker cap and aggregate RSS. Compare critical path and no-op scheduling overhead.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Scheduler delivery slices

Inspect [scheduler.rs](../../../../archon/src/scheduler.rs) and [build.rs](../../../../archon/src/build.rs). BuiltPackage is a lightweight path+digest, so the defect is metadata bookkeeping, not a deep clone of artifact bytes. Determine whether builder really requires the full transitive closure or a smaller direct dependency set plus artifact traversal; keep exact authority closure, not arbitrary all-completed tasks.

1. Compute operation-specific prerequisite graph and receipt requirements (library, executable/test/dev overlays); validate no missing nodes and deterministic topological order.
2. Ready worker acquires lock, gathers exact required immutable receipts, marks in-flight, releases lock, then builds. Never hold lock over compile or I/O. Recheck cancellation before publication.
3. Deduplicate by exact build key/operation; retain deterministic error selection, prevent dependent launch after prerequisite failure, drain/stop workers safely. If queue empty and in-flight zero but unresolved nodes remain, return explicit cycle/missing-prerequisite error.
4. Route legacy sequential path through same receipt selection or verify equivalent behavior; avoid two incompatible scheduling policies.
5. Coordinate worker permits with opt.compile.remaining-hotspots-and-deferrals and measured memory pressure; separate max concurrent workers from estimated memory permit; single large task allowed with exclusive permit to avoid deadlock. Start with conservative admission, report estimate vs measured peak.

Synthetic wide graph should measure injected receipt count as sum of required closures rather than sum of all completed nodes. Diamond should show actual overlap of independent tasks with bounded jobs, not merely completion counts. Repeat failure/cancellation with randomized completion order, verify no partial result masquerades as success, same artifacts and diagnostics for jobs=1/2/4.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Sequential and parallel workers inject the production closure for each node; bounded jobs and dependency readiness exist. Evaluate closure size and a separate memory permit before changing receipt selection.

Source anchors: `archon/src/scheduler.rs::library_prerequisites, WorkspaceBuildExecutor::compile_libraries`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Related planning proposal

[12-parallelize-standalone-check-dependencies.md](../../plans/optimization/compiler/incremental/12-parallelize-standalone-check-dependencies.md) is the supporting planning record. Current scope and acceptance are recorded below.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 12 · Standalone dependency scheduling

T0056 covers bounded standalone DAG scheduling and canonical error order. Retain worker-local production dependency closures and coordinate memory limits; do not conflate package scheduling with compiler-internal body parallelism.

**Acceptance**

Compare serial and bounded runs for shared dependencies, failure ordering and worker closure. Measure ready-queue utilization, duplicated work and peak memory. Wider qualification remains open until resource bounds hold.

[Planning record](../../plans/optimization/compiler/incremental/12-parallelize-standalone-check-dependencies.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/12-parallelize-standalone-check-dependencies.md)

Source entry points to recheck

- [archon/src/build.rs](../../../../archon/src/build.rs)
- [archon/src/scheduler.rs](../../../../archon/src/scheduler.rs)
- [archon/tests/vertical.rs](../../../../archon/tests/vertical.rs)
- [archon/tests/workspace.rs](../../../../archon/tests/workspace.rs)
