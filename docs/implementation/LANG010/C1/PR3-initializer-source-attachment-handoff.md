---
id: LANG010.C1.PR3
kind: handoff
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# PR3 handoff

Work remains in `codex/proof-refinement-measure-integration`; the starting
revision was `04e600bb9b53ac38325e701e7276560ad1a21434`. Preserve unrelated
changes in the shared worktree and leave `artifacts/universe.telosc` untouched.

The source-index attachment inventory now includes source-authored callable
bodies. Constructor parameter attachment uses the canonical factory/initializer
product rather than treating the two callable identities as interchangeable.
The focused source, incremental, and semantic artifact regressions are listed
in `CHECKPOINT.md`. P2.T9 did not report the earlier `LineMap.init` error but
stopped before provider construction at missing canonical signature
publication for `OpenMode.name`. Classify that separate failure before any
further P2 acceptance retry.
