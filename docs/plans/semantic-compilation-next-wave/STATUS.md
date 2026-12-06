# Status

2026-12-06 — Post-Weave implementation slices were recorded on `feat/const-data` (`7c441349ce+`); see `docs/plans/optimization/evidence/post-weave/`. Closed with focused evidence: SCN-007/008/009/010/014/015/016/018/020. SCN-001 remains open because the recorded baseline is Ecom runtime attribution, not the required compilation matrix; SCN-012 remains open because full grant/static-budget certification is not recorded. SCN-002–006/011/013/017/019/021–026 also remain open.

## Reconciliation at audit boundary

| Prior ticket | Current source verdict | Execution |
|---|---|---|
| SBUD-004 | Partial: transfer source attachment, legacy source replay remains | SCN-007/008 |
| SBUD-005 | Reopened: whole-region cache explicitly disabled for under-keying | SCN-009/010 |
| SCO-017 | Structurally implemented: provenance per VarSlot | No duplicate task; qualification 001/023 |
| SCO-016 | Partial: dirty delta journal, lazy scheduler clone remains | SCN-013 |
| SBUD-009 | Keyed finite grants present; remaining certification | SCN-012 |
| OPT-023 | Functional DAG scheduler; dependency closure and memory cap residual | SCN-017 |
| OPT-024 | Package-owned resumption implemented structurally; body portability separate | SCN-005/006 |
| OPT-031 | Borrowed loader and target info implemented; higher ownership seam copies | SCN-015/016 |
| ARTF003 | S6 partly implemented, S7–S9 incomplete; S10 live revision pending; S11 package resumption structurally present, qualification pending; S12 measured values and S13 decision pending | SCN-002–006, 025/026 |
| OPT-010/SBUD-010 | Matched release qualification outstanding | SCN-001/023 |

Prior structural closures are not timing claims. Revalidate symbols and status at implementation HEAD.

## Execution ledger

- [ ] SCN-001 — Establish post-landing release baseline and attribution (Ecom runtime baseline captured; compilation qualification remains)
- [ ] SCN-002 — Finish ARTF003 S6 pre-provider reuse gates
- [ ] SCN-003 — Introduce portable declaration/source summaries (ARTF003 S7)
- [ ] SCN-004 — Partition open-world candidate authority (ARTF003 S8)
- [ ] SCN-005 — Certify cross-process CallableBody dependencies (ARTF003 S9A)
- [ ] SCN-006 — Enable measured body value reuse and package resumption locality (S9B/S12)
- [x] SCN-007 — Complete executable CFG transfer attachment (`rank-13-SCN-007-008.md`)
- [x] SCN-008 — Implement executable dirty CFG fixed-point solver (`rank-13-SCN-007-008.md`)
- [x] SCN-009 — Extend definitive relation memo across top-level calls within exact authority (`rank-12-SCN-009.md`)
- [x] SCN-010 — Reintroduce sound probe-local semantic helper reuse (`rank-14-SCN-010.md`)
- [ ] SCN-011 — Qualify resource ownership, coverage and GADT/row search
- [ ] SCN-012 — Finish finite iteration grant and static budget boundary (grant-publication slice verified; full certification remains)
- [ ] SCN-013 — Remove transactional whole QueryScheduler snapshots
- [x] SCN-014 — Reorder cheap freshness and remove duplicate object reads (`rank-05-SCN-014.md`)
- [x] SCN-015 — Reuse admission across exact trust boundaries (`rank-06-SCN-015.md`)
- [x] SCN-016 — Share immutable dependency artifact backing (`rank-07-SCN-016.md`)
- [ ] SCN-017 — Limit package worker dependencies and coordinate worker memory
- [x] SCN-018 — Index historical type-parameter semantic identity (`rank-02-SCN-018.md`)
- [ ] SCN-019 — Avoid unnecessary row shape temporary allocations
- [x] SCN-020 — Eliminate discarded native parser token clones (`rank-08-SCN-020.md`)
- [ ] SCN-021 — Index active lexical locals and upvalue descriptors
- [ ] SCN-022 — Profile remaining solver, static evaluation, query graph and lowering hotspots
- [ ] SCN-023 — Qualify integrated speed, correctness and resource scaling

Each completion adds commit, tests and measured/structural evidence links here and in its parent ticket. Record blocked runs and reasons. Do not mark completed merely because scaffolding exists.

## Follow-up review (2026-12-05)

Review source revision: `2c6cce5e0994daae51f56980eff5a280ebaa32bf`. See [review findings](verification/plan-review-2026-12-05.md). No production source changes or measured qualification. SCN-013 activation requires real production caller census. SCN-012 now documents confirmed insertion-before-failure ordering. New tasks:

- [ ] SCN-024 — Audit and eliminate retained-session global copy/scan floors
- [ ] SCN-025 — Implement revisioned live Universe source authority (ARTF003 S10)
- [ ] SCN-026 — Qualify incremental lowering and reconsider executable persistence (ARTF003 S13)

Use PLANNED, IN_PROGRESS, BLOCKED, STRUCTURAL_VERIFIED, MEASURED_VERIFIED, CLOSED or DEFERRED_WITH_EVIDENCE with explicit evidence and unmet gates. Reconcile canonical ARTF003 status at authorized implementation checkpoints; do not relabel historic logs as new evidence.
