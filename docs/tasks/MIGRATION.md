# Migration receipt — 2026-11-30

Worktree: /Users/altunhasanli/telos-lang/.worktrees/const-data
Branch: feat/const-data; migration HEAD d06c948d3bd2d6a37ea069077eb0f0323731197c.
Concurrent dirty source and documentation work existed.

## Disposition

| Original directory | Retained source files |
|---|---:|
| docs/audit | 105 |
| docs/failures | 14 |
| docs/work/deferred | 14 |
| docs/work/errors | 13 |
| Total | 146 |

The four original directories were retired. One untracked .DS_Store was
discarded. All tracked source records, including nine locally modified audit
Markdown files, were retained at their working-copy contents before path
repair. The migration manifest records pre/post SHA-256 digests and original
paths, reference edits, legacy ID aliases and historical missing references.

The import creates 452 tickets, including 225 distinct named test observations.
Test reports dated October 26 (50), October 31 (93 core plus 3 core lib),
and November 20 (82 semantic failures) were decomposed into named test
investigations and repeated semantic test names reconciled. The October 26
partial baseline's 34 matching pre-existing observations remain distinguished
from the 16 unreached. November 20 baseline status is unknown.
Grouped audit/deferred items were split where independently actionable;
known later repair evidence and withdrawn findings are retained as historical
closure, not asserted as current verification.

Status counts: 348 needs-triage, 61 deferred, 37 done, 4 rejected, 2 superseded.
These counts are migration-time, not a second live index.

## Verification and limitations

The import is a source-preserving organization and initial triage, not a
re-execution of every test, a fresh code audit or proof that every suspected
root cause is independent. Further merge/split decisions require current
discriminators. Existing source and implementation changes were not intentionally
modified; related documentation references were adjusted. No Cargo suite
was run. The relocated type and concurrency runners received path/syntax
checks, not real Telos execution. Historical unavailable evidence remains
unavailable and is listed in migration.json.

The original source tree had historical broken links and incomplete probe
bundles; where known relocations could be established, the link was rebased.
Unresolvable links were retained as historical path text. No missing
probe or test output was invented.

The initial application encountered a shared-observation mutation error.
The partial ticket directories were removed, the four sources restored, the
conversion corrected, and the full migration rerun successfully. Subsequent
hash verification covers the completed migration.
