---
ticket_code: T0177
legacy_id: ACQ-023
---

# opt.compile.archon.typed-check-prior-acquisition — Typed check prior acquisition

State: **OPEN**

Priority P0 incremental; implemented experimental entry, default changed-source route gated by measured debug regression. Existing owner T0091/T0095/T0049; coordinates T0135, not an ACQ-002 Phase B closure. Typed prior acquisition and CheckOnly resumption preserve exact dependency/producer admission and no artifact publication. Four focused tests passed before gate. Ecom root edit 362 -> 329 body recomputes, but wall 10317.75 -> 11672.07 ms; default must stay exact-hit only. [Analysis and evidence](../../plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md).

Acceptance: complete actual checked-value acquisition and measure cost/benefit; no evidence-only success or stale authority, cold parity and existing T0095 eligibility/provider gates. Re-enable only on measured net benefit.
