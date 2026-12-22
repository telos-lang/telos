---
ticket_code: T0175
legacy_id: ACQ-021
---

# opt.compile.archon.reuse-authenticated-package-transport — Reuse authenticated package transport within one admission

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **STRUCTURAL_VERIFIED — focused debug matrix and seven focused tests; no latency win established**
Priority: P1 fixed floor | Owner: [T0050](../open/opt.artifact.io-and-validation-reuse.md)

## Contract

`StagedTeloscCompilerWire::decode` returns its validated wire plus borrowed `StagedCompilerSections` tied to the same immutable byte slice. `admit_package_set_with_target` retains matching transport coordinates and package identity digest through dependency ordering and compiler composition; consumes borrowed metadata/executable/test-entry slices for the existing bounded materializers. Removes the later standalone `TeloscContainerView::parse` for each member, retaining the original budgeted parse, compatibility and section provenance checks, semantic composition, metadata materialization, executable validation and private entry validation. No retained decoded directory, cross-call cache, raw digest shortcut or change in trust policy. Additional section-reference bookkeeping is small and transaction-local. Duplicate metadata/test entry decode remains.

## Evidence

[Raw evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-020-attribution-20261208-071824/). Four Ecom matrix commands pass; 12/8/8/8 second parses structurally eliminated, body recomputations 1181/0/689/0 and exact historical restoration preserved. Single detailed debug samples do not show wall improvement (exact-hit 5020.702 → 5307.262 ms). Retain only as bounded work-elimination slice pending repeated measurement; no speedup claim. Full regression and release gates remain open.

## Regression verification

Seven actual focused tests passed (three staging transaction and four integration cases). Includes source-free borrowed-slice mutation/retry/limit coverage, same-path mutation and stricter allocation policy, diamond/reorder/missing/duplicate and foreign artifact rejection. Initial incorrect unit filter and integration path failure retained; corrected stale module path without disabling any tests. Feature-off and release gates remain open. Cold sample contaminated by cancelled duplicate run; exclude from timing claims. See [analysis](../../plans/optimization/compiler/archon/analysis/artifact-admission-import-attribution.md).

## Related planning proposal

[05-decode-each-dependency-once-per-command.md](../../plans/optimization/compiler/incremental/05-decode-each-dependency-once-per-command.md) is the supporting planning record. [Current scope and acceptance](../open/opt.artifact.io-and-validation-reuse.md) belong to T0050.


## Residual scope

- Proposal 05 follow-up and qualification are owned by [T0050](../open/opt.artifact.io-and-validation-reuse.md). The closed scope above remains unchanged.
