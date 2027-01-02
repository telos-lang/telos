# Point-to-point channels

[Design index](../README.md) · 34 · Proposed contract

## Endpoint contracts

A channel has one communication state and independently shareable sender and receiver views. A separate close right belongs to its owner. Dropping a reference leaves the protocol open. Explicit close is idempotent. A message is an ordinary Telos value. Sending a reference preserves its identity and does not freeze the referenced object.

```telos
data SendResult<T> {
  Sent
  Closed(_ value: T)
}

data ReceiveResult<T> {
  Received(_ value: T)
  Closed
}

data TrySendResult<T> {
  Sent
  Full(_ value: T)
  Closed(_ value: T)
}

data TryReceiveResult<T> {
  Received(_ value: T)
  Empty
  Closed
}
```

Propose `Sender<T>.send` and `Receiver<T>.receive` for potentially suspending operations. The two try operations complete immediately and never register interest. `Closed` is distinct from `Received(None)`. A successful send commits delivery to the channel or a receiver. It says nothing about downstream processing.

## Buffer and queue rules

Choose a nonnegative integral capacity at construction. Zero requires a sender and receiver to rendezvous. Positive N permits at most N buffered values. An explicitly unbounded variant accepts memory growth and must identify a separate admission policy if used with untrusted input. Do not silently promote a full channel to unbounded operation.

1. Serve live waiters of each kind in FIFO order. Remove invalidated claims. A new try operation may not bypass an older eligible waiter of the same kind.
2. Receive the oldest buffered value before a later sender. If capacity opens, admit the oldest pending sender at the same commit and enqueue its wake. A later producer cannot steal that slot.
3. With no stored value, match the oldest compatible sender and receiver. Commit both interests and the payload in one non-suspending operation. No callback can observe a half-transfer. A sender and receiver belonging to the same selection cannot satisfy each other.
4. With no possible commit, either publish a detachable wait or return the applicable try outcome. Recheck after installing interest. On cancellation before commitment, remove the waiter and release the stored reference. Cancellation after commitment cannot lose the value.
5. Close prevents future sends. Release pending senders with their uncommitted payloads. Deliver already buffered messages in order, then return closed to every remaining and future receiver. A receive already committed before close still succeeds.

A bounded queue provides backpressure but parked senders retain payloads. Bound producer admission too. In the absence of move semantics, returning an unsent value identifies which attempt failed without promising that other references no longer exist.

## Checks

For capacities 0, 1 and N exercise send-first, receive-first, full buffer, close while full, pending cancellation, stale waiter and a reentrant notification. Tag messages with sequence numbers. Every committed send must account for exactly one pending delivery, received item or buffered value. No uncommitted send may appear. Test an optional message and a mutable object whose identity survives the handoff.
