# Selecting among operations

[Design index](../README.md) · 35 · Proposed contract

## Selection as conditional commitment

A selector waits for one eligible operation from a finite set. Each case maps its typed result into a common ordinary result type chosen by the caller. A closed sum can preserve different payloads. Only the chosen branch's result mapper executes.

```telos
data Input {
  CommandReceived(_ message: Command)
  CommandClosed
  Alarm
  ShutdownRequested
}
```

A receive branch can map `Received(command)` and `Closed` into distinct variants. A deadline and a shutdown interest provide the other variants. The public cases are library objects or closures. No special grammar or compiler-generated union is needed.

## Algorithm

1. Evaluate case arguments in source order once. Keep operations uncommitted. Reject an empty set without a default. Validate owners and clock identities before installing any waiter.
2. Probe without consuming. For the default policy scan from a rotating start index retained by the selector instance. Advance to the position after the winner for the next invocation. A freshly constructed selector starts at index zero. A default succeeds only when no case can commit immediately.
3. If no branch commits, bind one [wait](../execution/08-waits.md) to the selection. Install all branch interests under its identity, rechecking eligibility. An inline win stops further installation. Dispose of handles returned after the win.
4. Revalidate eligibility and all involved selection identities before committing a branch. For a rendezvous, claim both distinct open records and transfer the payload in a single region that cannot suspend, allocate through guest code or invoke callbacks. If either validation fails, make no mutation and retry another eligible pair.
5. Mark the winner and revoke every losing interest. Leave losing channel buffers, sender positions and capacity unchanged. Publish any necessary wakes after both sides are coherent. Run the mapper on the selected computation's turn. A mapper failure does not undo a committed transfer.

A selector cannot pair two of its own cases on a rendezvous channel. Duplicated cases have separate positions and one shared winner. Cancellation before commitment revokes all interests. After commitment the chosen payload remains deliverable before a later cancellation is observed.

## Cost and evidence

`Future.race` observes independent outcomes. Running destructive receives as futures and racing them could consume several messages. Conditional registration avoids that loss at the cost of one detachable interest per pending case. A rotating cursor limits persistent first-position bias without promising global fairness across unrelated selectors.

Test two ready buffers, paired selectors on a zero-capacity channel, duplicate branches, same-selector send and receive, cancellation at every installation boundary, close against timeout and a throwing mapper. Count committed sends and receives. Drain losing inputs afterward and compare their exact original order.
