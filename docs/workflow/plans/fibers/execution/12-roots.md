# Suspended roots and reclamation

[Design index](../README.md) · 12 · Proposed contract

## Root ownership

A value can leave the running operand stack only after another traced owner has accepted it or the VM has entered a proven non-collecting transfer. Audit the [heap traversal](../../../../../telos-core/src/heap/trace.rs#L309) together with [VM roots](../../../../../telos-core/src/vm/gc.rs) and [reactor registrations](../../../../../telos-core/src/reactor/registry.rs). Reachability follows obligations. A numeric ID is never a root.

| Transition | Retain through the transition | Release condition |
|---|---|---|
| Create and admit | Entry closure, captures, task owner, pending start right | Started, or cancelled before entry |
| Run to pause | Operand and frame windows, open cells, control stack, consumer and evidence | Restored into live VM storage or unwound |
| Register | Suspended right, request storage, typed answer slot and detach actions | Owner publishes a winner or aborts installation |
| Event arrives | Registration target and any guest payload until checked delivery | Delivery complete or stale token discarded |
| Win to enqueue | Committed answer, owner and reserved runnable | Answer read by the allowed continuation |
| Completion | Result or occurrence and undelivered interests | Last observer or owning result handle releases them |
| Cleanup | Pending transfer, retained errors, captured cells and resources | Cleanup finishes or the host terminates |

## Transfer hazards

Batching events into a host vector does not root guest references. If removing an active registry entry releases its target root, protect every remaining batch target before the first guest allocation or callback. A callback may force GC while later entries still reside only in host storage. Apply the same rule when taking the list of subscribers during settlement.

Clear terminal execution buffers and consumer links once their last semantic uses finish. Closing upvalues must precede clearing slots. Trace active driver and registration graphs while work remains owned. Retire cancelled timers and detached callbacks even if stale entries remain physically buffered. Identity-only trace records must never retain entire tasks by accident.

## Why retain explicit edges?

A global table of all fibers makes suspension easy to root but keeps unreachable cycles alive. Tracing exact owner edges costs scanning work proportional to retained live state. It also permits collection of unreachable cycles after cleanup obligations have ended.

Force collection immediately before and after each transfer, including after remove-before-deliver and inside the first callback of a batch. Verify a sentinel used only by the final target survives. After detachment and dropping all legitimate handles, require registered target and waiter counts to return to baseline. Compare a long-lived observer with an unobserved terminal task to distinguish valid retention from leaks.
