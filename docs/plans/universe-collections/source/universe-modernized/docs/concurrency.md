# `universe.concurrency`

This package provides cooperative fibers and future-based asynchronous
execution. Its source modules define `System`, `Fiber`, `Future`,
`FutureSubscription`, `CompletionSource<T>`, and `Backoff`.

`System` exposes scheduler operations used by fibers and futures.
`CompletionSource<T>` gives callers explicit control over settling a future;
`Backoff` calculates retry delays using durations.

```telos
from universe.concurrency import System, Fiber, Future, CompletionSource
```
