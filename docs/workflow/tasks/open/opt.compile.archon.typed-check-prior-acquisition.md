---
ticket_code: T0177
legacy_id: ACQ-023
---

# opt.compile.archon.typed-check-prior-acquisition — Typed check prior acquisition

State: **OPEN**

Priority P0 incremental; implemented experimental entry, default changed-source route gated by measured debug regression. Existing owner T0091/T0095/T0049; coordinates T0135, not an ACQ-002 Phase B closure. Typed prior acquisition and CheckOnly resumption preserve exact dependency/producer admission and no artifact publication. Four focused tests passed before gate. Ecom root edit 362 -> 329 body recomputes, but wall 10317.75 -> 11672.07 ms; default must stay exact-hit only. [Analysis and evidence](../../plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md).

Acceptance: complete actual checked-value acquisition and measure cost/benefit; no evidence-only success or stale authority, cold parity and existing T0095 eligibility/provider gates. Re-enable only on measured net benefit.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Typed prior acquisition has experimental evidence and default changed-source use remains gated by the recorded debug regression. Later detached acquisition proves a narrower provider boundary. Preserve exact-hit default and compare net cost before activation.

Source anchors: `docs/workflow/plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md`; `telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Related planning proposal

[02-drive-package-checks-by-source-delta.md](../../plans/optimization/compiler/incremental/02-drive-package-checks-by-source-delta.md) is the supporting planning record. Current scope and acceptance are recorded below.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 02 · Changed-source prior acquisition

Use the real package graph and canonical module mutation path for retained semantic state. Preserve exact dependency/producer admission and rerun required package finalization; keep the last successful generation separate from failed working edits. Do not enable the experimental changed-source route by default on the strength of reduced provider counts.

**Acceptance**

Compare private edits, shifted ranges, inferred public results, candidate addition/removal, failed edits, cancellation and revert against cold products, diagnostics and edges. Measure provider entries for unaffected siblings, finalization, wall time and retained memory. Enable only on net benefit under T0049/T0095 gates.

[Planning record](../../plans/optimization/compiler/incremental/02-drive-package-checks-by-source-delta.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/02-drive-package-checks-by-source-delta.md)

Source entry points to recheck

- [telos-core/src/modules/compile_session.rs](../../../../telos-core/src/modules/compile_session.rs)
- [telos-core/src/modules/package_image.rs](../../../../telos-core/src/modules/package_image.rs)
- [telos-core/src/modules/compile.rs](../../../../telos-core/src/modules/compile.rs)
- [telos-modules/src/session.rs](../../../../telos-modules/src/session.rs)
- [telos-semantic/src/session.rs](../../../../telos-semantic/src/session.rs)
