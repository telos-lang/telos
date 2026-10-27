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
| ARTF005.C1.P1 | IN_PROGRESS / IN_PROGRESS / FOCUSED_TESTED. Tasks D1, B2, B3, A1, A2 completed (5 of 32 tasks); A4, A5, A6, A7 implemented; A5 and A7 gates partly open. |

Gates passed: AT-UI-1, AT-UI-2, AT-UI-3, AT-UI-4, AT-PRES-3, AT-PRES-4, AT-PRES-5, AT-PRES-7, AT-PRES-8, AT-ASSOC-5, AT-GRAPH-6 (wire half), AT-DET-1/2 (section export), AT-CLASS-5 (compiler layer), AT-SIDE-1/5 (`@class`), AT-STOR-1/2 (compiler layer), AT-ASSOC-1/3/4 (compiler layer).

Open gates on implemented tasks: AT-STOR (A5: AT-STOR-3/4/5 and the wire, bundle and DOM layers of AT-STOR-1 not run; class-side fields, `TypeMember` members not projected; `Function`/`Constant` symbols not emitted; associated-type bounds not rendered), AT-GRAPH-5 (A7: the bundle derives `superclass`/`conformances`/`subclasses`/`implementedBy` from relationships, but not yet via `derive_indexes` or `metaclass`; that is A8). A6: `@class` absence is asserted; `Self.` absence is asserted but the test source does not exercise `Self`.

Next action and cross-program coordination: [CHECKPOINT.md](CHECKPOINT.md).
