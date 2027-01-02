# Observing a live runtime

[Design index](../README.md) · 32 · Proposed contract

## Observations carry no authority

A fiber ID identifies a stack lifetime. A task ID identifies a managed operation. A scope ID identifies an owning call. Each remains stable within its runtime and cannot serve as a resume handle, scheduler reservation or resource token. Keep diagnostic IDs distinct from recyclable heap positions. A saved snapshot may outlive its subject.

| Product | Minimum content |
|---|---|
| Execution snapshot | Display identity, lifecycle, entry location when available, current consumer and whether the execution is the root |
| Task snapshot | Task and owner identities, admission sequence, current state, cancellation request and reason if present |
| Wait description | Wait sequence, classified dependency, optional deadline with clock identity and cancellability |
| Driver snapshot | Runnable count, active external interests, pending admissions, observed time, next live deadline and service counters |
| Transition event | Monotonic event sequence, subject, cause, before and after states and related identity where applicable |

A wait can name a timer, task join, channel operation, external operation, admission or library-defined reason. Keep a bounded ordinary data description for custom operations. A snapshot cannot call a user formatter while execution state is unstable. Avoid application payloads by default. Do not expose native addresses or writable VM data.

## Trace of a stale event

```text
100  task 9   running -> waiting   registration 17
101  wait 17  open -> committed    deadline
102  task 9   waiting -> runnable  admission 42
103  wait 17  stale reply         ignored
104  task 9   runnable -> running  admission 42
```

Record identity when an operation is admitted. Place events at semantic commits so native batching can be compared with the reference driver. Capture a coherent snapshot between commits. A stale event is a diagnostic observation only. A gap in a bounded trace needs a dropped-event count. Do not label a truncated causal chain complete.

## Cost and validation

Keep tracing optional. A disabled observer must not allocate per turn, acquire wall-clock time unnecessarily or change task order. A bounded ring avoids retaining every execution. Copy the minimum needed on observation and release obsolete references. Compare enabled and disabled outcomes, force ID reuse of underlying heap slots, overflow a small trace and drop a task after capturing its snapshot. It must remain collectible.

A [deterministic driver](../scheduling/23-custom-drivers.md) can replay recorded choices when initial state, clocks and external inputs are supplied. A trace alone cannot reconstruct guest values or promise deterministic replay of arbitrary applications.
