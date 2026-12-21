---
ticket_code: T0103
---

# opt.compile.freshness-order-and-projection — Reorder cheap freshness and remove duplicate object reads

Priority: **P0 no-op / low risk**  
State: **CLOSED / FOCUSED_TESTED — [rank 5 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-05-opt.compile.freshness-order-and-projection.md)**\
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.compile.package-build-scheduling-and-incrementality](../open/opt.compile.package-build-scheduling-and-incrementality.md)
- [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

engine.rs validates cached object before current producer/source/dependency compatibility is known; no-op projection repair rereads previous validated bytes. realize_graph also parses dependency headers then execute reparses them.

## Source anchors

`telos-core/src/incremental/engine.rs::build_inner`; `toolchain/execute.rs::realize_graph/build_package_artifact_incremental`; `archon/src/build.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Under existing lock read manifest and compute source/producer/dependency build key first. Classify hard incompatible/forced cold before reading or decoding unusable prior. Preserve validation for unchanged and eligible warm candidates; do not skip admission in this ticket. Load prior graph only when compatible. Reuse exact already-authenticated bytes for projection repair and digest distinctions (raw content vs container header). Carry verified dependency header metadata from graph realization rather than parse again if same immutable bytes and limits. Avoid double validation by passing in-process typed admission result to compile closure (coordinate 015).

## Invariants and acceptance

Forced/producer cold no prior admission, unchanged still validates, corrupted object/projection repair, dependency change, stale manifest and failpoint recovery. Count reads/parses/admissions by disposition; no trust weakening.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Source-grounded disposition matrix

[engine.rs](../../../../telos-core/src/incremental/engine.rs) currently reads/hash-validates previous bytes before scan_and_hash_sources, then computes build key, and loads prior_graph even if warm reuse is impossible. Forced cold already skips prior object reading: do not claim that as a new fix. Preserve separate producer-family reuse: frontend/semantic/shared incompatibility hard-cold; lowering-only can relower and container-only can reassemble. Never discard a valid semantic prior simply because a downstream producer changed.

| Classification before prior load | Action |
|---|---|
| Forced/no valid manifest | No prior object or graph |
| Frontend/semantic/shared producer mismatch | Hard cold; no prior object/graph |
| Exact fresh inputs | Hash and admit exact prior once; repair projection from same immutable buffer |
| Changed source, compatible prior | Validate prior, load graph only after eligibility |
| Lowering-only/container-only change | Preserve relower/reassemble path and appropriate producer keys |
| Dependency triple mismatch | Current package path cannot resume; reject early at package layer; opt.semantic.body-value-reuse may later certify narrower reuse |

Do not reorder generic engine to hard-cold all dependency changes: other compilers may support compatible dependency reuse. Add an explicit caller policy or eligibility callback with manifest-only inspection. No-op projection check reads actual projection to verify digest; avoid second object read, not projection integrity. Preserve lock lifetime, staged generation and atomic current pointer publication. Detect source scan failures without changing previous successful output. If object is missing/corrupt, retain existing cold fallback and reason; graph missing/corrupt is advisory miss. Distinguish producer mismatch from invalid object in metrics without exposing invalid bytes. Test prior read/validate/graph-open call counts for each disposition and multiple producer differences. Source-index stat assumptions and source mutation race remain existing correctness requirements, not grounds to skip content hashing.
