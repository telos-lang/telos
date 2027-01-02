# External event delivery

[Design index](../README.md) · 19 · Proposed contract

## External progress interface

Keep platform polling, checked resource ownership and host operation submission in the VM. A Telos driver can use an authorized event source or supply a deterministic source with the same contract. Arbitrary packages receive no raw descriptor, arena handle, callback into a suspended stack or ability to inspect another driver's requests.

| Logical operation | Required result |
|---|---|
| Register an authorized operation | An opaque, generation-bound registration paired with a typed completion target, or an immediate outcome |
| Revoke a registration | Whether this call invalidated a live interest |
| Collect a positive bounded batch | Owned completion records plus an indication of remaining buffered work |
| Wait until a monotonic limit or a signal | A reason to recheck, including early return or a classified backend error |
| Inspect progress | Eligible registrations, buffered deliveries and earliest live deadline within the driver's ownership |

Event data stays private to the transport until checked and materialized on the VM. A driver receives a deliverable operation that retains its typed target. It cannot pair arbitrary bytes with another operation's result type. Preserve the [public I/O contract](../../../../../docs/spec/universe/io.md), including explicit closure and overlapping-operation rules.

## Token integrity

The [registry](../../../../../telos-core/src/reactor/registry.rs) tracks slot and generation. The [poller](../../../../../telos-core/src/reactor/poller.rs#L153) currently returns a slot and readiness. [Draining buffered events](../../../../../telos-core/src/reactor/mod.rs#L181) looks up a generation. Prove that a delayed event cannot acquire a replacement registration's generation. Carry issuance identity through buffering or quarantine reuse until stale delivery is impossible. A lookup of the latest generation alone cannot prove origin. This risk needs a targeted test. No wrong delivery has been reproduced in this review.

Treat readiness as permission to retry the operation. A retry that would still block must retain or renew interest correctly. Try immediately before blocking and handle readiness arriving during installation. Reject stale events without calling arbitrary guest code or consuming a replacement registration. A successful terminal event retires its registration once.

## Batching and failure

Keep the unconsumed tail rooted across target completion, observer failure and early return. A cap on one ingress queue does not bound an unlimited drain of expired timers. Bound total deliveries per pass and revisit each active class. Record any pending overflow as eligible progress. Check [root handoff](../execution/12-roots.md) before moving callbacks into Telos.

A full list of untyped events would be simpler to export but would duplicate decoding and trust in every scheduler. Test two owners, slot reuse, duplicate readiness, a burst larger than the delivery limit and a handler forcing collection. No owner may deliver, cancel or block on the other's token by guessing its value.
