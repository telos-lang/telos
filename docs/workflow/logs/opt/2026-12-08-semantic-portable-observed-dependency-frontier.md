# 2026-12-08 — semantic portable observed dependency frontier

ACQ-037 B implemented a compiler-private typed `CallableBody` observation frontier without changing executable artifact persistence policy.

Selected Ecom qualification: 15/15 query families, 219/219 observations in cold and edited runs, 0 removed/added/changed observations, and all six selected captures current. Duplicate conflicts, unsupported kinds and incomplete trusted frontiers reject. The database currentness path reuses the existing mutation-free live-publication validator and distinguishes current empty/negative authority from missing authority.

No body is installed and no provider avoidance or latency gain is claimed.

[Analysis](../../plans/archon-check-performance-qualification/analysis/portable-observed-callable-dependency-frontier.md) · [Evidence](../../plans/archon-check-performance-qualification/evidence/acq-037b-20261208/)
