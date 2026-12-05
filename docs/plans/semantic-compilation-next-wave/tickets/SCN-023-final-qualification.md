# SCN-023 — Qualify integrated speed, correctness and resource scaling

Priority: **P0 release gate**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001–021 applicable; 022 only promoted work  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-010-observability-and-performance-qualification](../../optimization/tickets/OPT-010-observability-and-performance-qualification.md)
- [SBUD-010-scaling-regression-and-qualification](../../semantic-analysis-budget-optimization/tickets/SBUD-010-scaling-regression-and-qualification.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Structural closure alone does not establish current compiler speed, memory or correctness. Existing measurements span different revisions and debug configurations.

## Source anchors

`docs/plans/optimization/01-initial-typing-performance/ACCEPTANCE.md`; `ARTF003 gates`; `existing semantic/incremental/package tests`; `verification/README.md`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Run isolated correctness, source-denied, artifact admission/corruption, incremental history-independence and scaling matrices. Compare cold/no-op/edit/retained modes with matched release baseline and raw logs. Include parser/HTTP/Ecom and unsplit CLI scanner; failures/censored measurements reported separately. Report semantic provider time, phase times, CPU, peak RSS and retained memory after repeated edit/revert. Record structural vs measured verification separately in original ticket and this plan; no fabricated percentage or competitor claim. Promote canonical implementation checkpoints only after approval.

## Invariants and acceptance

All applicable regression/authority gates pass; explain deviations from provisional thresholds and any deferred tasks; no hidden fallback, budget increase, or canonical Universe mutation. Final report links raw evidence and exact producer/source hashes.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
