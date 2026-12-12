# Optimization results archive

This directory holds measured results, raw evidence, and qualification reports by build profile and capture date. Individual implementation logs live one level up in [opt](../README.md).

## Debug development qualification

- [2026-12-12 — initial Tickets 03, 08, 09](debug-2026-12-12/README.md), with additional ticket reports: [04](debug-2026-12-12/ticket-04.md), [06](debug-2026-12-12/ticket-06.md), [13](debug-2026-12-12/ticket-13.md), [14](debug-2026-12-12/ticket-14.md), [22–28](debug-2026-12-12/tickets-22-28.md).
- [2026-12-12 — matched dependency qualification](debug-2026-12-12/qualification/README.md), with [harness](debug-2026-12-12/qualification/matched.py), [initial samples](debug-2026-12-12/qualification/dependency-control/samples.json), [opposite-order repeat](debug-2026-12-12/qualification/dependency-repeat/samples.json), [runtime identity](debug-2026-12-12/qualification/runtime-identity.log), and [binding join](debug-2026-12-12/qualification/binding-recheck.log).

The debug subtree is a byte-preserving snapshot of the separate compiler-optimization worktree's evidence directory. Historical statements about the checkout and capture conditions describe their original run; copying them does not certify integration into const-data. Raw failed controls are deliberately retained. See the [SHA-256 inventory](debug-2026-12-12.sha256) for the archived payload. The original evidence directory is unchanged.

## Historical release results

- [2026-12-07 — release baseline](release-2026-12-07/2026-12-07-archon-check-release-baseline.md)
- [2026-12-08 — expanded release benchmark](release-2026-12-08/2026-12-08-archon-check-release-expanded.md)
- [2026-12-08 — 08:08 release matrix](release-2026-12-08/2026-12-08-archon-check-release-0808.md)
- [2026-12-08 — Ecom state matrix](release-2026-12-08/2026-12-08-ecom-release-state-matrix.md)

Historical release reports retain links to their original plan evidence. Their raw plan evidence is not duplicated here. Do not compare release and debug timings as a controlled speedup; binary, inputs, recording mode and cache protocol differ.

## Organization convention

Use profile-date directories (debug-YYYY-MM-DD, release-YYYY-MM-DD). Keep run reports, reproducible harnesses, raw logs and machine-readable samples together, with subdirectories for separate workload or qualification tranches. Add a new dated directory or tranche rather than overwriting historical captures. Record source and binary provenance, workload, timing boundaries, parity, and blockers. Keep original evidence intact and link implementation records to the archived results.
