---
id: ARTF004
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF004 status

Updated 2026-10-26.

| Plan | State |
|---|---|
| ARTF004.C1.P1 | COMPLETE / IMPLEMENTED / FOCUSED_TESTED. `telos doc --format site` works from source and from a source-free artifact. |
| ARTF004.C1.P2 | SUPERSEDED / PARTIAL / FOCUSED_TESTED. T1–T2 completed; remaining unstarted tasks superseded by P3. |
| ARTF004.C1.P3 | IN_PROGRESS / PARTIAL / FOCUSED_TESTED. Slices 1–5 of the Telosdoc 2.0 proposal partially landed (manifest authority, semantic API surface, inheritance and conformance edges with inverse index, default Universe inclusion, React schema and routes). Blocked on a semantic lowering bug and on Universe artifact documentation. Slice 6 not started. See C1/CHECKPOINT.md "P3 status". |
| ARTF004.C2.P1 | IN_PROGRESS / PARTIAL / FOCUSED_TESTED. Archon-owned command grammar, resolved graph documentation collection emission, package-local docs output, selected-toolchain renderer lookup, loopback static serving, and browser opening compile; package/version routes, watching/reload, and renderer packaging remain. |

Owner decisions 2026-10-26: scope confirmed as static per-package site; `pulldown-cmark` approved.

Branch: `feat/artf004-telosdoc-site` (worktree `.claude/worktrees/artf004-telosdoc-site`), not merged, not pushed.

Authoritative detail: [C1/CHECKPOINT.md](C1/CHECKPOINT.md) and [C1/ARTF004.C1.P1-walkthrough.md](C1/ARTF004.C1.P1-walkthrough.md).
The dedicated Archon workflow is tracked in [C2-archon-documentation-workflow/CHECKPOINT.md](C2-archon-documentation-workflow/CHECKPOINT.md).
