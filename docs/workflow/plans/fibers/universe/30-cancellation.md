# Cooperative cancellation

[Design index](../README.md) · 30 · Proposed contract

## Capabilities

A cancellation source can request cancellation. A token can observe the first reason and subscribe to it. A registration can withdraw that subscription. No read-only token can cancel a sibling. Use ordinary types and restricted construction. Keep a small closed set of built-in reasons with associated data such as parent task ID, deadline or failed sibling ID. A custom application may retain its own description.

Requests are sticky. The first accepted reason wins. A repeated request returns false. A request arriving after terminal publication also returns false. Requesting an already running task does not conclude its outcome. Link a child to its parent before publication. A parent already cancelling prevents a new body from starting. Detach the link on terminal publication.

## Delivery at defined points

| State | Action |
|---|---|
| Created or admitted but unstarted | Invalidate admission and publish cancelled without executing user code |
| Running outside a checkpoint | Record the request and let the current turn continue |
| At a checkpoint or entering a cancellable wait | Observe the request before committing another operation |
| Parked on an open wait | Compete through its [single winner](../execution/08-waits.md), detach losers and enqueue cancellation delivery |
| Reply or resource already committed | Deliver or account for that operation first. Retain the request for the next eligible point. |
| Running required cleanup | Defer repeated delivery of the same request. Keep cleanup waits live. |

Deliver cancellation through the ordinary guest failure mechanism with an identifiable condition linked to the owned request. An uncaught matching cancellation at the task boundary yields `Cancelled(reason)`. A user-created error with similar text has no authority to fabricate that outcome. A handler may recover. If the body subsequently returns without another check it succeeds. If cleanup raises a different uncaught failure the task fails, preserving displacement. Cancellation does not promise forced termination.

A cleanup that needs protection uses an explicit ordinary library operation with a bounded lexical body and restored state on all exits. It defers observation for that task only. A masked wait that never completes can delay shutdown. The parent must retain a visible obligation.

## Trade and tests

Cancelling a future for all subscribers would make one observer's timeout break unrelated readers. Cancelling only a wait releases that observer's interest. Cancelling an owned task asks the producer to stop. A resource-specific cancellation operation may revoke its own external request when safe.

Test parent and child requests in both orders, cancellation between registration and reply, a committed channel receipt, a caught request, a cleanup that suspends and repeated cancellation during shutdown. Check one reason, one ownership transfer, correct release of reserved resources and no retained token links.
