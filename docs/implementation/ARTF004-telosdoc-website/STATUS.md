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
| ARTF004.C1.P2 | IN_PROGRESS / PARTIAL / FOCUSED_TESTED. Plan amended with P1 findings on 2026-10-26. T1 navigation done (nav.js + loader, bounded fallback, on-this-page, pager, coverage meter, `SITE-I11`). T2–T8 not started. |
| ARTF004.C2.P1 | IN_PROGRESS / PARTIAL / FOCUSED_TESTED. Archon-owned command grammar, resolved graph documentation collection emission, package-local docs output, selected-toolchain renderer lookup, loopback static serving, and browser opening compile; package/version routes, watching/reload, and renderer packaging remain. |

Owner decisions 2026-10-26: scope confirmed as static per-package site; `pulldown-cmark` approved.

Branch: `feat/artf004-telosdoc-site` (worktree `.claude/worktrees/artf004-telosdoc-site`), not merged, not pushed.

Authoritative detail: [C1/CHECKPOINT.md](C1/CHECKPOINT.md) and [C1/ARTF004.C1.P1-walkthrough.md](C1/ARTF004.C1.P1-walkthrough.md).
The dedicated Archon workflow is tracked in [C2-archon-documentation-workflow/CHECKPOINT.md](C2-archon-documentation-workflow/CHECKPOINT.md).
