---
ticket_code: T0112
---

# opt.compile.final-qualification — Qualify integrated speed, correctness and resource scaling

Priority: **P0 release gate**  
State: **OPEN — integrated release qualification gate remains**\
Dependencies: applicable 001–022 and 024–026; conditional tasks require explicit disposition  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.runtime.observability-and-performance-qualification](opt.runtime.observability-and-performance-qualification.md)
- [opt.semantic.scaling-regression-and-qualification](opt.semantic.scaling-regression-and-qualification.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Structural closure alone does not establish current compiler speed, memory or correctness. Existing measurements span different revisions and debug configurations.

## Source anchors

`docs/workflow/plans/optimization/program/typing/ACCEPTANCE.md`; `ARTF003 gates`; `existing semantic/incremental/package tests`; `verification/README.md`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Run isolated correctness, source-denied, artifact admission/corruption, incremental history-independence and scaling matrices. Compare cold/no-op/edit/retained modes with matched release baseline and raw logs. Include parser/HTTP/Ecom and unsplit CLI scanner; failures/censored measurements reported separately. Report semantic provider time, phase times, CPU, peak RSS and retained memory after repeated edit/revert. Record structural vs measured verification separately in original ticket and this plan; no fabricated percentage or competitor claim. Promote canonical implementation checkpoints only after approval.

## Invariants and acceptance

All applicable regression/authority gates pass; explain deviations from provisional thresholds and any deferred tasks; no hidden fallback, budget increase, or canonical Universe mutation. Final report links raw evidence and exact producer/source hashes.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Closure policy and integrated release evidence

opt.compile.final-qualification is a qualification checkpoint, not a requirement that every P2 hypothesis be implemented. Required: all correctness/authority gates for adopted changes, baseline 001, S9 locality or explicit blocked gate, CFG/scaling qualification, no-op/admission integrity and applicable existing OPT/SCO/SBUD gates. opt.semantic.retained-session-delta-floor/025/026 are included according to their own activation/defer rules. Conditional tickets close as DEFERRED_WITH_EVIDENCE, not silently CLOSED as implemented. An unresolved correctness defect remains BLOCKED, even if timings look good.

Use [benchmark protocol](../../plans/optimization/compiler/coordination/verification/benchmark-protocol.md) and [test matrix](../../plans/optimization/compiler/coordination/verification/README.md). Run per-crate tests and focused fixtures before integrated suites; isolate any tests that rewrite artifacts/universe.telosc, use a disposable checkout/build output and never restore shared user work by reset. Include history-independent clean vs incremental bytes and diagnostics on every edit in seeded differential sequences. Record reproducible command, exact revision/toolchain/Universe digests, job count, cache status, exit codes and output hashes; failed runs not excluded from narrative. Report all-node and eligible-node denominators for graph green, actual value served, providers executed, cold vs warm semantic provider wall/CPU times, full wall time and peak/retained memory. Note overhead from validation and relocation so improvements aren't merely shifted across stages.

Acceptance table per workload: baseline, candidate, absolute delta, relative delta, variability, structural counters, parity result, evidence path, blockers. No competitor claims or estimated speedup without matched evidence. Update canonical ARTF003 status via approved checkpoint path and original ticket evidence logs only for verified claims. If canonical thresholds unmet, document the precise remaining bottleneck and disposition rather than lowering gates.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/modules/compile.rs::ModuleLoweringCache and telos-semantic/src/incremental/green.rs::IncrementalRevision supply distinct reuse layers. Neither establishes integrated release speedup.

Keep the gate open until matched clean/edit runs, byte parity and resource measurements cover the integrated configuration. No tests or builds were run for this review.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
