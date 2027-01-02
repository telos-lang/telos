# Executor ownership and shutdown

[Design index](../README.md) · 24 · Proposed contract

## Ownership and entry

Bind each execution to an explicit driver owner when admitted. Pass or capture ordinary objects. An implementation may associate a running fiber identity with that owner to support existing `future.await` syntax. Scope the association to actual execution, restore it on all stops and deny stale lookups. There is no implicit parameter resolution. A private identity map must release entries when ownership ends.

An independent driver may run under an explicit parent call with a distinct owner and an explicit return destination. It cannot borrow a live queue, reactor claim or current turn from another owner. Reject recursively driving the same executor. A nested driver that would require its blocked parent to progress must return pending to the parent or use a registered parent wait. Never enter a blocking wait on the parent's source inside that nested call.

## Closing protocol

| Phase | Obligations |
|---|---|
| Open | Accept new roots, maintain admission and registration counts |
| Closing | Reject new roots and detached work. Settle unstarted owned work under the selected close policy. |
| Draining | Request cooperative cancellation where policy requires it. Run cleanup turns and accept their explicitly owned resource waits. |
| Releasing | Revoke residual registrations, discard stale deliveries and close owned host resources once active use has ended. |
| Closed | Publish the shutdown report once. Repeated calls return the same terminal status. |

A normal root result must remain rooted while required descendants finish. A pending target finishing does not automatically close the executor. The entry owner decides whether to continue serving other work or start shutdown. Detached failures stay visible through [supervision](../universe/31-supervision.md). No callback may start new root work through a closing owner.

A deadline can return an incomplete shutdown report with surviving owner and wait identities. Keep their roots and make further draining possible. Do not mark an execution cleaned up just because time elapsed. Fatal host termination follows the existing terminal path. Do not promise ordinary guest cleanup in that case.

## Consequences and checks

Explicit ownership requires accounting that a single global pump avoids. It lets independently embedded runtimes shut down without invalidating each other's work. Test two owners, a late event for a closed owner, a cleanup that waits once, a repeated close, a failed detached action, and collection during root draining. Assert one release per resource, no inherited ambient owner after a switch and a truthful incomplete report while cleanup remains blocked.
