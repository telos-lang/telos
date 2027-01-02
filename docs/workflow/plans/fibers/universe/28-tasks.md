# Task results and control

[Design index](../README.md) · 28 · Proposed contract

## Handle and control

A task represents one managed computation. The proposed observation handle is `Task<T>`. Its owner holds a separate control right. A task can outlive the local variable that started it because its scope still owns it. A retained observation handle cannot keep a closed scope open for new work.

```telos
data TaskOutcome<T> {
  Succeeded(_ value: T)
  Failed(_ cause: Raised)
  Cancelled(_ reason: CancellationReason)
}
```

| Read or operation | Meaning |
|---|---|
| `id` | Stable observation identity for this execution lifetime |
| `state` | Read-only snapshot that may be stale on the next call |
| `join()` | Wait for terminal state and return the same logical outcome to every successful observer |
| `await` | Return the successful T, propagate the occurrence or raise the documented cancellation condition |
| Owner's `requestCancellation(reason)` | Try to install the first valid request without asserting termination |

A joiner's own cancellation can interrupt its wait. It does not change the target outcome. Reject self-join before registering. A terminal task read needs no queue admission. Repeated joins never reexecute the body.

## Lifecycle

The owner records a created child before admission. A runnable owns one reservation. A running task may wait, yield to the tail, or terminate. A cancellation request is orthogonal to this state. It may coexist with a wait while cleanup finishes. Publish the terminal outcome only once, after the body and required cleanup have completed. Report the outcome to the scope before releasing its capacity or waking joiners. This ensures the first failing child can close admission before a queued sibling starts.

For `Task<Result<User, LookupError>>`, returning `Result::Error(missing)` produces `Succeeded(Result::Error(missing))`. A thrown failure is `Failed`. Cancellation acknowledged at a checkpoint is `Cancelled`. There is no implicit conversion between domain failure and scope failure.

## Cost and checks

A single future per task is convenient internally but loses cancellation distinction if its only states are value and error. Prefer one stored terminal task outcome with projections. Avoid separate mutable result fields on the fiber, task and future that can disagree.

Test a pending join, two later observers, self-join, a cancelled observer, an unstarted child cancelled before admission, terminal result retention across GC and a task whose cleanup fails after a cancellation request. Count one execution and one outcome announcement in every terminal case.
