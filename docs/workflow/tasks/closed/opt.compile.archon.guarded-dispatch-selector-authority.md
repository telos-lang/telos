---
ticket_code: T0181
legacy_id: ACQ-027
---

# opt.compile.archon.guarded-dispatch-selector-authority — Guarded dispatch selector discovery authority

State: **CLOSED — live callable discovery verified**

Priority P0 incremental correctness; owner T0093/T0094. STRUCTURAL_VERIFIED for the ordinary callable-body guarded selector discovery boundary; cross-process certification remains open. Introduce distinct live `DerivedDispatchCandidates(Selector, DispatchSide)` root that fingerprints guarded-rule discovery, including absence, rule identities and conditions, and participating trait surfaces. No reinterpretation of explicit TraitDispatchBucket fingerprint, no wire change, no persisted evidence. Publish exact read-time observations in live body query graph, refresh existing roots before retained bodies run, replay and validate tentative reads. Fix retired-head replay short-circuit leaving an unchanged explicit bucket stale at new publication. Eight-revision incremental/cold test passes. Actual proof prerequisite completeness, non-callable consumers, base-selector discovery and package latency qualification remain separate. [Analysis](../../plans/optimization/compiler/archon/analysis/guarded-dispatch-selector-authority.md) · [Evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-027-20261208/).

The scoped live callable discovery result is complete. [T0093](../open/opt.semantic.candidate-index.md) and [T0094](../open/opt.semantic.callable-body-evidence.md) retain other consumers and portable authority; release performance remains unqualified.
