---
ticket_code: T0105
---

# opt.artifact.shared-dependency-artifact-bytes — Share immutable dependency artifact backing

Priority: **P1 package / low risk**  
State: **CLOSED / FOCUSED_TESTED — [rank 7 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-07-opt.artifact.shared-dependency-artifact-bytes.md)**\
Dependencies: 001; coordinate 014/015  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.artifact.borrowed-artifact-admission-receipt](opt.artifact.borrowed-artifact-admission-receipt.md)
- [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

ResolvedPackageGraph owns Vec<Vec<u8>>; execute.rs clones it to satisfy closure ownership. This deep-copies every dependency blob despite borrowed admission.

## Source anchors

`telos-core/src/modules/package_executable.rs::ResolvedPackageGraph`; `toolchain/execute.rs::realize_graph/build_package_artifact_incremental`; `load_package_telosc_from_bytes`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Use Arc<[u8]> per artifact or immutable shared DependencyArtifactSet, keep exact stable ordering and checked metadata. Adapt admission to borrow slices, share backing across validator/compile closure; retain compatible public wrappers if necessary. Do not map mutable files or hold unchecked offsets; validated range lifetimes tied to immutable owner. Avoid moving large copies to conversion adapters. Instrument bytes physically copied/read and peak RSS.

## Invariants and acceptance

Large dependency fixture, clone shares allocation pointer or counters prove zero byte-volume copies after read; same dependency digests, capabilities and cold/warm artifact bytes; malformed artifact still rejected.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Concrete ownership migration

[ResolvedPackageGraph](../../../../telos-core/src/modules/package_executable.rs) owns dependency_artifacts Vec<Vec<u8>>; [execute.rs](../../../../telos-core/src/toolchain/execute.rs) clones it before moving graph into compile closure. Prefer a shared immutable aggregate (Arc<DependencyArtifactSet>) with per-artifact immutable byte backing or Arc<[u8]> handles. Keep verified digest/header metadata beside bytes; exact ordered slice view built once per consumer as needed. Arc<Vec<u8>> can avoid Vec-to-Arc<[u8]> copy if allocation conversion is expensive; measure initial conversion rather than claim zero copy overall.

Migration: inventory all constructors, load/admission and freeze/compile paths; add internal shared byte type and slice adapter; move graph realization to shared ownership; pass handle through validator/compiler/prefix capture; remove deep clone; audit public wrappers and conversion allocations. No externally writable mmap, mutable Vec alias or lifetime-detached parsed header. Bound total artifact bytes as before; shared storage may reduce physical copying but does not change authority/validation policy. Track physical bytes copied, peak resident bytes and handle counts, not only Arc clone count. Add multi-dependency source-denied and digest mismatch tests. Confirm exact same package graph and artifact order for serial and parallel callers.
