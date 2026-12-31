---
ticket_code: T0235
---

# Reusable Universe iteration capabilities

**CLOSED** for the [iteration baseline](../../../spec/universe/iteration.md).
Status is `IMPLEMENTED` with `FOCUSED_TESTED` verification.

The [Universe facade](../../../../packages/universe/src/iteration/.telos)
exports the cursor bases, constructors, adapters and `VersionedIter`.
Eight collections use `SequentialIter`. The
[deferred surface](../../../spec/universe/iteration.md#8-implementation-status-and-deferred-surface)
includes automatic conformance and the remaining specialized collection cursors.

## Constructor verification

On the working tree based on `201284b75064`, the module checker exhausted its
default budget while normalizing `SkipWhileIter(...).toList`. The next call
lost its inferred owner binding, so `TakeWhileIter` entered `Cursor.init`
without an applied receiver. All three initializer passes now use the caller's
budget and cancellation token. Exhaustion stops the update before publication.

| Check | Result |
|---|---|
| [Core constructors](../../../../telos-core/tests/core/collections/iteration_constructors.rs) | 21/21 passed |
| [Iteration protocols](../../../../telos-core/tests/fixtures/language/iteration/protocols/) | 19/19 passed |
| [Runtime types](../../../../telos-core/tests/core/language/generic_conformance.rs) | Six inferred adapters retained `SequentialIter<List<Int>>`. A bare literal produced `SequentialIter<Array<Int>>`. |
| [Incremental retry](../../../../telos-semantic/tests/semantic/incremental/type_store_revisions.rs) | A budget failure preserved the published snapshot. Retrying recovered the inferred `Box<Int>` binding. |

Both window/combine reproducers also passed individually with the pinned
nightly, empty `RUSTFLAGS` and a private copy of `artifacts/universe.telosc`. Setting
`TELOS_SEMANTIC_BUDGET=10000` on the core reproducer produced a semantic
budget error at step 10,001 before execution.

The [archived plan](../../logs/planning/universe/iteration/README.md)
retains the [source drafts](../../logs/planning/universe/iteration/source/),
[checkpoint list](../../logs/planning/universe/iteration/checkpoints/README.md)
and [earlier evidence](../../logs/planning/universe/iteration/evidence/).
The focused checks cover the integrated baseline. Workspace release and
performance certification remain separate.
