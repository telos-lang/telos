# Compiler optimization evidence

Start with the [checkpoint and acceptance review](CHECKPOINT.md), the
[walkthrough](compiler-optimization-walkthrough.md) or the
[handoff](compiler-optimization-handoff.md).

| Profile and capture | Workloads |
|---|---|
| [12 December release](release-2026-12-12/README.md) | Observer-disabled Archon, package checks, builds, edits, failures and reversions |
| [12 December debug continuation](debug-2026-12-12/continuation/README.md) | Admission, retained checks, Ecom, registry, scheduler and per-body observations |
| [12 December earlier debug](debug-2026-12-12/README.md) | [Compiler-only dependencies](debug-2026-12-12/ticket-04.md), [structural changes](debug-2026-12-12/ticket-06.md), [projection](debug-2026-12-12/ticket-13.md), [validation](debug-2026-12-12/ticket-14.md), [indexes](debug-2026-12-12/tickets-22-28.md) and [matched controls](debug-2026-12-12/qualification/README.md) |

Historical release reports retain their original relative paths. The
[7 December baseline](2026-12-07-archon-check-release-baseline.md),
[8 December checks](2026-12-08-archon-check-release-0808.md),
[expanded run](2026-12-08-archon-check-release-expanded.md) and
[Ecom state matrix](2026-12-08-ecom-release-state-matrix.md) used other
revisions. They cannot establish the effect of this patch.

From this directory, verify the records with
`shasum -a 256 -c debug-2026-12-12.sha256` and
`shasum -a 256 -c release-2026-12-12.sha256`. The inventories cover files
inside the respective profile directories. The original 84 debug files
also remain in their planning directory.
