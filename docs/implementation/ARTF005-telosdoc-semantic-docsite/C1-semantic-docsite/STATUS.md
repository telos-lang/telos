---
id: ARTF005.C1
status: IN_PROGRESS
completion: IN_PROGRESS
verification: FOCUSED_TESTED
---

# ARTF005.C1 status

Updated 2026-10-27.

| Plan | State |
|---|---|
| ARTF005.C1.P1 | IN_PROGRESS / IMPLEMENTED_WITH_GAPS / FOCUSED_TESTED. All plan tasks A1-E5 have an implementation; B5 and E1-E5 deviate (no new dependencies, see CHECKPOINT). Perf baselines recorded (E6). Remaining gaps, all listed at the end of CHECKPOINT: no DOM test runner (OQ-10), no React Flow/ELK. Pre-existing failures (census test, `invariants` x8, `lang concurrency`) are isolated from the Universe exports but not run on the clean base. |

Gates passed (added 2026-10-27): AT-GRAPH-1/2/3/4/5/7, AT-STOR-3/4/5, AT-PERF-1/2 (baseline), AT-REF-2 (browser), AT-REF-1 (source gate plus one manual hover).

Gates passed (earlier): AT-UI-1, AT-UI-2, AT-UI-3, AT-UI-4, AT-PRES-3, AT-PRES-4, AT-PRES-5, AT-PRES-7, AT-PRES-8, AT-ASSOC-5, AT-GRAPH-6 (wire half), AT-DET-1/2 (section export), AT-CLASS-5 (compiler layer), AT-SIDE-1/5 (`@class`), AT-STOR-1/2 (compiler layer), AT-ASSOC-1/3/4 (compiler layer).

Open gates on implemented tasks: AT-STOR (A5: AT-STOR-3/4/5 and the wire, bundle and DOM layers of AT-STOR-1 not run; class-side fields, `TypeMember` members not projected; `Function`/`Constant` symbols not emitted; associated-type bounds not rendered), AT-GRAPH-5 (A7: the bundle derives `superclass`/`conformances`/`subclasses`/`implementedBy` from relationships, but not yet via `derive_indexes` or `metaclass`; that is A8). A6: `@class` absence is asserted; `Self.` absence is asserted but the test source does not exercise `Self`.

Next action and cross-program coordination: [CHECKPOINT.md](CHECKPOINT.md).
