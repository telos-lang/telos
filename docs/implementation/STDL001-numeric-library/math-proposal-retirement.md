# Math proposal retirement — 2026-11-30

Baseline: `9c848a004`. Source facades and selected bodies rechecked; no tests run.

The October handoff reported a 219-case special-function matrix pass,
16/18 math audit tests, probability failures and generic iterable/family
evidence blockers. The C7/C8 checkpoints still record PARTIAL /
FOCUSED_TESTED; C9 records IMPLEMENTED / UNVERIFIED. The current source
contains canonical Iterate-based generic reductions, rather than the old
temporary List-only containment. Do not infer that this resolves the
old executable evidence failures without current package tests.

All 27 math proposal Markdown files were removed on explicit instruction.
Their source-backed API inventory is now in
[implemented numeric surface](../../spec/lang/numeric/implemented-surface.md).
Existing accepted numeric contracts remain separate from implementation
status. Unimplemented proposals carry no current obligations.
Historical proposal text is recoverable from Git if ever needed.
