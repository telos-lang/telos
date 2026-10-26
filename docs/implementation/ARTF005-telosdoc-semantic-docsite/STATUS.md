---
id: ARTF005
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# ARTF005 status

Updated 2026-10-27.

| Plan | State |
|---|---|
| ARTF005.C1.P1 | PROPOSED / NOT_STARTED / UNVERIFIED. Specification and plan written; no implementation task started. |

What exists: the implementation specification under
[docs/implementation-spec/docsite/](../../implementation-spec/docsite/README.md) and this
program's records. What does not: any code, any test, any verification. The specification's
claims about the current tree are tagged `[V]` (read in the repository) or `[R]` (taken from
the originating audit and scheduled for verification in the owning task); none of the
acceptance gates has been run.

Branch: `worktree-docsite-redesign-spec` (worktree `.claude/worktrees/docsite-redesign-spec`),
not merged, not pushed.

Decided: OQ-1 (owner, 2026-10-27) — change `PRESENTATION_SCHEMA_V1` in place, conditional
on A1 proving stale artifacts are rejected, otherwise bump; the Telosdoc consultation is
still owed before A1 merges. Open owner decision that shapes early tasks: OQ-8 (release-age
policy for the new frontend dependencies). Full list: [10-open-questions.md](../../implementation-spec/docsite/10-open-questions.md).

Authoritative detail: [C1/CHECKPOINT.md](C1-semantic-docsite/CHECKPOINT.md) and
[C1/ARTF005.C1.P1-semantic-docsite-implementation.md](C1-semantic-docsite/ARTF005.C1.P1-semantic-docsite-implementation.md).
