# Telos integration ledger

Status: coordinated foundational consolidation, 2026-12-16. See [current stopping boundary and owner mandate](checkpoints/2026-12-16-foundational-consolidation.md). The historical Boundary A ledger below remains a reference; the clean candidate is `candidate/foundational-consolidation-20261216`.
Canonical foundational integration branch: `feat/stable-tuples-closure` (worktree `../.worktrees/const-data` relative to the repository checkout's parent). The worktree directory name is historical; always inspect the actual branch.

Read [active workstreams](active-workstreams.md), [ownership](implementation-ownership.md), [consolidation gates](consolidation-plan.md), and [checkpoint 2026-12-15](checkpoints/2026-12-15-boundary-a.md) before making architectural changes. Individual feature plans remain normative for their implementation details; this ledger governs cross-feature integration and change ownership.

Do not stage all files in either active feature worktree. Commit a coherent slice with explicit paths/hunks, documented qualification and known limits. Do not use another agent's staged changes. A recovery checkpoint is not a merge candidate or release qualification. Do not force-push, reset, delete worktrees or retire branches during Boundary A.
