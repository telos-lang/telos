---
id: ARTF005
status: IN_PROGRESS
completion: IN_PROGRESS
verification: FOCUSED_TESTED
---

# ARTF005 status

Updated 2026-10-27.

| Plan | State |
|---|---|
| ARTF005.C1.P1 | IN_PROGRESS / IN_PROGRESS / FOCUSED_TESTED. Tasks D1, B2, B3, A1, A2 completed (5 of 32); A4, A5, A6, A7 implemented; A5 and A7 gates partly open; A3 findings settled. |

Branch: `feat/semantic-docsite` (worktree `.worktrees/semantic-docsite`), tracks origin/feat/semantic-docsite.

Gates passed:
- AT-UI-1: `wrap.ts` Wadler/Oppen wrapping algorithm passes golden tests (widths 120/80/50).
- AT-UI-2/3/4: Syntax CSS tokens and role classes pass contrast (>= 4.5:1), non-error hue ([10, 55] excluded), and full role mapping.
- AT-ASSOC-5: `SemanticTypePresenter` covers all 28 `TypeData` variants (3 unit tests).
- AT-GRAPH-6 (wire half): relationship endpoints must be defined or in the reference table; roundtrip test in `phalcom-semantic/tests/semantic/documentation.rs`.
- AT-PRES-3 / AT-DET-1/2 on a built API surface: `exported_presentation_section_roundtrips_and_is_deterministic`.
- AT-PRES-3/4/5/7/8: Presentation section wire encoding roundtrip, referential validation, stale artifact rejection, external projects collection, and old token retirement pass.

Decided: OQ-1 in place proven by AT-PRES-5; OQ-8 release-age policy respected (deferred B4/E1 dependencies until permissible); OQ-5/OQ-11 settled by D1 analysis.

Authoritative detail: [C1/CHECKPOINT.md](C1-semantic-docsite/CHECKPOINT.md) and
[C1/ARTF005.C1.P1-semantic-docsite-implementation.md](C1-semantic-docsite/ARTF005.C1.P1-semantic-docsite-implementation.md).
