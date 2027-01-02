# Registering and waking a suspended operation

[Design index](../README.md) · 08 · Proposed contract

## The failure to prevent

A producer can become ready between the last readiness check and publication of a waiter. A callback can also complete synchronously while a subscription is being installed. A naive register-then-suspend loses the wake or runs a continuation inside its own registration code. Cancellation and timeout add independent competitors.

Use one arbitration record per wait. Its payload includes an owner, a fresh wait identity, the sole parked continuation, a private answer destination and detachable registrations. A competing event owns a claim on that record. No public event owns a raw continuation.

## Prepare, publish, commit

1. Check the operation's fast path. A ready result can return synchronously. At a pending wait check that suspension is legal before retaining any external state.
2. Construct the request privately. Suspend to the driver with the pending registration recipe in typed storage. The driver binds the new continuation to the wait before publishing any callback or reply.
3. Install sources in their specified order. Each subscription must atomically observe readiness or install interest with a recheck under its source's mutation rules. Preexisting ready state cannot depend on a future notification. If a source fires inline, record its win and hold scheduling until publication finishes.
4. The first eligible claim changes open to claimed. Store the result or reserved resource, mark the wait committed and invalidate all other claims before invoking any detachable hooks. Detach a subscription returned after its own inline completion immediately. Skip remaining registrations when possible.
5. Release the winner's registration references and publish exactly one runnable after the answer is readable. No handler can invoke the next turn on its own stack. Mark the answer consumed before returning to the suspended user. Release the slot and any obsolete capture.
6. If installation fails before a win, detach the installed prefix and resume through the failure path. A failure after a win cannot replace it. Report a separate cleanup failure through the driver's failure owner. Never leave a claimed record without a result or an explicit failure.

Steps that claim, reserve, mutate ownership or publish readiness admit no user calls or suspension. Store cleanup actions locally and run them after ownership is coherent. Host events enter through the VM's checked ingress. A closed wait rejects stale generations even if its storage is reused.

## One example

| Event | State after event | Ready entries |
|---|---|---|
| Sleep timer registered | Open | 0 |
| Result subscription fires inline | Committed, registration in progress | 0 |
| Returned subscription detached, timer retired | Committed | 1 |
| Buffered timer arrives | Committed | 1 |
| Driver consumes result | Consumed | 0 |

This adds a record to a pending operation. Distinct subscriptions avoid rescanning every fiber and allow [selection](../communication/35-selection.md) to dispose of losing interests. A single uncontested registration may embed the record in its owner if the same transitions hold.

Run each permutation of result, deadline and cancellation, including a throwing installer, inline detach, duplicate notification, reentry after commit and forced collection between steps. Require a maximum of one resumed turn, the winning payload and no live losing registration.
