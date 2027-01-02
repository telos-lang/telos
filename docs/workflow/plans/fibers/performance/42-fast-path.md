# Optimizing the default executor

[Design index](../README.md) · 42 · Proposed contract

## One observable scheduling contract

Use the public primitive implementation of a Telos driver as the reference. A native default loop may remove repeated dispatch, batch ingress, fuse validated queue transitions or avoid creating a transient stop object. It must produce the same externally visible sequence for a given workload and event order. A custom driver must be able to request every required transition without reaching a private FIFO.

## Eligibility and exit

Optimize only when the driver and policy are the supported canonical implementation and the pending operation is known to be internal. Use established callable and dispatch identities. A class name, matching selector text or past receiver observation does not establish authorization. If these checks cannot be made cheaply and soundly, execute the reference path.

At an unknown callback, custom policy, trace boundary requiring materialization, nonstandard resource limit or exceptional stop, finish the last committed transition and expose all still-owned work to the reference driver. Never restart an already consumed continuation. Prevent two pumps from owning the same queue during fallback. A disabled optimization must be usable as a diagnostic control.

## Hard boundaries

- Preserve one admission per generation, queue order, fairness counters, cancellation observations and target completion checks. Batching cannot skip a required poll or run an unrelated turn after target completion.
- Separate bookkeeping from invocation. Updating a private state may be cheap. Invoking an arbitrary callback can throw, suspend or inspect the current fiber. Keep its specified turn, isolation, identity and observer routing.
- Preserve host accounting, GC eligibility, operand roots, scheduled diagnostic boundaries and grant lifetimes. Do not convert a resource termination into cancellation or a normal stop.
- Leave user-visible intermediate values intact when exposed through reflection or debugging. Eligibility may exclude runs requiring additional observation.

## Differential trace

Feed the same logical clock advances, readiness, duplicate events, cancellations and guest actions to both drivers. Compare ordered tuples of admission, turn start, stop kind, committed transfer, winner, payload, outcome and cleanup. Normalize only allocated display identities with a stable bijection. Never sort events, ignore an extra wake or compare pretty-printed values alone.

Inject fallback before admission, after a claim, during a ready burst and at a suspension that resumes into a checked return. Require identical first divergence diagnostics if a deliberately faulty reference is supplied. Include a custom reverse-order policy to detect accidental native FIFO execution.

The optimization saves interpreter work at the cost of maintaining a second implementation. Enable only with a causal profile, a repeatable improvement in an affected workload and no unresolved semantic discrepancy. [Execution controls](../../../../../docs/workflow/tasks/open/opt.runtime.interpreter-safepoints-and-execution-control.md) and [polling cadence](../../../../../docs/workflow/tasks/open/opt.runtime.safepoint-polling-fast-path.md) retain their existing obligations.
