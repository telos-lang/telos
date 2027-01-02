# Counting permits

[Design index](../README.md) · 37 · Proposed contract

## Accounting

A semaphore bounds simultaneous uses of a resource across suspension. A permit remains charged while the owner waits. Initialize with a positive count K. Require each request to be in the range 1 through K. Reject impossible requests before they can block the head of the queue.

Maintain the invariant at every observation boundary.

```text
available + committed but undelivered + held = K
```

An open waiter owns zero permits. A successful transfer from reserved to held changes no total. A scoped `withPermits(count, body)` is the default interface. If a lower-level permit handle is exposed, only its first valid release changes accounting. Reject a foreign handle or duplicate release without increasing capacity.

## Admission and release

Admit an eligible request immediately only when there is no earlier live waiter. Otherwise queue the request and its [wait identity](../execution/08-waits.md). Reserve the entire count when the head fits. Do not grant a partial count. Continue with subsequent fitting heads until the next head cannot fit. The try form cannot bypass a queued predecessor.

On cancellation before reservation remove the waiter and reconsider the head immediately. After a committed wake, the reservation must either enter a protected body or be released by cleanup. Release the full count on every ordinary or exceptional exit from the body, including cancellation after a suspension. A context that requests more while retaining all permits can block itself. Report the dependency in a wait snapshot without claiming universal deadlock detection.

## Cost and counterexample

At K = 3 let A hold two, B request three and C request one. One unit remains idle while B waits. This is deliberate FIFO behavior. A policy that lets C bypass B improves short-term utilization but repeated small requests can starve B. Such a policy requires a separately named implementation and fairness contract.

Cancel B and C must receive its unit without waiting for A to release. Repeat with B winning exactly as A releases, followed by cancellation before B runs. Sample the invariant after each commit, inject a body failure and stale release, and verify final availability is three. Compare with [scope limits](../universe/29-scopes.md) when the scarce item is a child lifetime. Use a shared semaphore for a resource accessed by several scopes.
