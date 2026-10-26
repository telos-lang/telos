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
| ARTF005.C1.P1 | IN_PROGRESS / IN_PROGRESS / FOCUSED_TESTED. Tasks D1, B2, B3, A1, A2 completed (5 of 32 tasks); A4, A5, A7 implemented with named gates open. |

Gates passed: AT-UI-1, AT-UI-2, AT-UI-3, AT-UI-4, AT-PRES-3, AT-PRES-4, AT-PRES-5, AT-PRES-7, AT-PRES-8, AT-ASSOC-5, AT-GRAPH-6 (wire half), AT-DET-1/2 (section export).

Open gates on implemented tasks: AT-CLASS-5 (A4: an explicit `is Object` is indistinguishable from `ImplicitObject`), AT-STOR (A5: field mutability unset; `AssociatedType`/`TypeMember` members not projected), AT-GRAPH-5 (A7: the bundle derives `superclass`/`conformances`/`subclasses`/`implementedBy` from relationships, but not yet via `derive_indexes` or `metaclass`; that is A8). A6 has no gate run: `@class`/`Self.` absence (AT-SIDE-1/5) is not asserted.

Next action and cross-program coordination: [CHECKPOINT.md](CHECKPOINT.md).
