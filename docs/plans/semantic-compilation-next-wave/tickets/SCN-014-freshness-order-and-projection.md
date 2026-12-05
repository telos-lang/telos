# SCN-014 — Reorder cheap freshness and remove duplicate object reads

Priority: **P0 no-op / low risk**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-016-package-build-scheduling-and-incrementality](../../optimization/tickets/OPT-016-package-build-scheduling-and-incrementality.md)
- [OPT-017-artifact-io-and-validation-reuse](../../optimization/tickets/OPT-017-artifact-io-and-validation-reuse.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

engine.rs validates cached object before current producer/source/dependency compatibility is known; no-op projection repair rereads previous validated bytes. realize_graph also parses dependency headers then execute reparses them.

## Source anchors

`telos-core/src/incremental/engine.rs::build_inner`; `toolchain/execute.rs::realize_graph/build_package_artifact_incremental`; `archon/src/build.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Under existing lock read manifest and compute source/producer/dependency build key first. Classify hard incompatible/forced cold before reading or decoding unusable prior. Preserve validation for unchanged and eligible warm candidates; do not skip admission in this ticket. Load prior graph only when compatible. Reuse exact already-authenticated bytes for projection repair and digest distinctions (raw content vs container header). Carry verified dependency header metadata from graph realization rather than parse again if same immutable bytes and limits. Avoid double validation by passing in-process typed admission result to compile closure (coordinate 015).

## Invariants and acceptance

Forced/producer cold no prior admission, unchanged still validates, corrupted object/projection repair, dependency change, stale manifest and failpoint recovery. Count reads/parses/admissions by disposition; no trust weakening.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
