# Workspace migration receipt — 2026-11-30

Repository HEAD at migration: `9c848a004`, feat/const-data, dirty worktree.
No performance baseline or implementation claim was newly certified.

| Former directory | New location | Files |
| --- | --- | ---: |
| docs/perf-log | [history/vm-optimization](history/vm-optimization/README.md) | 16 |
| docs/perf003-p7-audit | [runs/2026-10-19-perf003-p7](runs/2026-10-19-perf003-p7/REPORT.md) | 39 |
| docs/performance | [runs/2026-10-27-rapid-feedback](runs/2026-10-27-rapid-feedback/rapid-test-feedback-performance-2026-10-27.md) | 1 |

All 56 originals were relocated; no old compatibility directory remains.
The [manifest](migration.json) records original and relocated file hashes.
All 32 CSV/JSON/text evidence files are byte-for-byte identical. Historical
Markdown links were adjusted, and 20 distinct document/reference pairs with
unavailable historical targets were retained as explicit path text. No raw
measurement was regenerated or reinterpreted. Repository cross-references
were updated; existing benchmark execution sources remain in place.

Verification: raw hash and P7 row accounting pass (80 cold successes,
40 warm successes, 20 runtime errors); relative Markdown link targets in
this workspace exist (anchors and external URLs not audited); capture
smoke tests exercise exit zero, exit nonzero, timeout, duplicate ID, unsafe
ID. These are workspace tooling checks, not actual Telos benchmark results.
