# Migration and compatibility

[Design index](../README.md) · 45 · Proposed contract

## Dependency order

Each step has its own reason to stop or revert. The [reference source map](../foundation/01-current-model.md) is historical by the time implementation begins. Record the live revision, refresh only the affected source and check the existing [workflow task registry](../../../../../docs/workflow/tasks/README.md) before assigning work. These steps do not create or close tickets.

| Order | Change to qualify | Evidence before depending on it | Reversal boundary |
|---|---|---|---|
| 1 | Reproduce [root progress](../foundation/02-timer-reproduction.md), establish a controlled clock and benchmark the current mechanisms | Long timer, empty wait, irrelevant work, multiple early returns, baseline cost breakdown | Correct the current pump independently of every new API |
| 2 | Establish [checked execution](../execution/06-primitives.md) and explicit driver return | Stale replay refused, exact root and consumer mode, GC, checked generic return and cleanup tests | Keep the legacy entry points while qualifying the primitive |
| 3 | Build [typed wrappers](../typing/13-typed-execution.md) and [registration arbitration](../execution/08-waits.md) over the new primitive | Inference, failure and reply cases from an ordinary package, inline completion and stale-event controls | Keep the new module opt-in and keep its live handles private |
| 4 | Drive one owned runtime with [public scheduling](../scheduling/21-policy.md) and [external progress](../scheduling/19-events.md) | Deterministic and frame drivers, checked event ownership, [target completion](../scheduling/18-progress.md) and shutdown | Retain a selectable reference driver at construction |
| 5 | Integrate current futures and [failure provenance](../universe/27-failures.md), qualify the native callback paths | Existing corpus and diagnostic ticket evidence, migration of public settlement rights reviewed separately | Preserve compatible constructors, await and reporting behavior |
| 6 | Establish [task ownership](../universe/28-tasks.md), scopes and cancellation before exposing managed communication | Capacity, joined cleanup, cancellation races and failure ordering | Publish ordinary packages incrementally without requiring a new language mode |
| 7 | Qualify [channels](../communication/34-channels.md), selection and resource primitives | Lost-message, generation, handoff and teardown checks, plus an independent consumer | Revert each optional abstraction at its API boundary |
| 8 | Consider [specialization](../performance/42-fast-path.md) and layout improvements | Differential trace, matched measurements and resource evidence | Disable the optimization and continue with the reference driver |

## Compatibility ledger

- Preserve `Fiber(body)`, `call`, `try`, `yield`, `current`, `abort` and observation getters. Manual entry and yield retain their existing dynamic behavior. Provide typed construction additively. Do not reinterpret a prior manual continuation as a task.
- Preserve existing `System.schedule` behavior for compatible callables and fresh fibers. New APIs accept typed inputs. Refuse admission before mutating state. Characterize `System.runScheduled` as a compatibility operation separately from `runUntil(target)`. Do not silently give every root call the narrower target semantics.
- Migrate public `Future<T>()`, `settleValue` and `settleError` only after inventorying clients, native construction and retained artifacts. Preserve aliases for existing mutable promises during the transition. New observation-only APIs must use restricted handles from the start.
- Keep existing public asynchronous I/O and timer results while the reactor changes internally. Match diagnostics at their established owners. Do not update a failing expectation solely to match a regression.

A driver cannot be swapped halfway through an owned suspension by revoking all its rights. Drain or retain the original owner for that lifetime. When native declarations change, regenerate the catalog, refresh artifacts and verify source-free calls together. Never declare a binary compatible solely because it loaded an old image.
