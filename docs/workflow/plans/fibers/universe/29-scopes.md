# Structured task scopes

[Design index](../README.md) · 29 · Proposed contract

## Exit obligation

A call to `TaskScope.run(body)` owns every child admitted through the supplied scope object. The object is an ordinary argument. On return from the body, close admission, finish all accepted children and run cleanup before returning the body result. If the body raises, retain its failure, request cancellation of children and finish the same exit protocol before propagating it.

```telos
let page = TaskScope.run |scope| {
  let user = scope.spawn(|| { loadUser() })
  let orders = scope.spawn(|| { loadOrders() })
  Page(user.await, orders.await)
}
```

The scope holds child obligations even if neither handle escapes. An escaping task handle may observe its terminal outcome. A captured scope object used after close must refuse admission. A runtime validity check is necessary because ordinary closure types cannot prevent escape.

## Bounded admission

Choose a positive live-child limit and a separately bounded pending queue where limits are requested. The body does not consume a child slot. A started child keeps its slot while parked or cleaning up. This bounds retained execution and external interests. A limit on runnable turns alone would permit unlimited parked children.

- `trySpawn` first checks scope openness, reserves a child identity and records the obligation. Admit immediately if capacity exists, otherwise accept in FIFO order up to the pending bound. If full return the input work unstarted or a clear refusal without retaining it.
- A blocking `spawn` may wait for admission from a producer outside the limited children. A child holding the last slot cannot safely wait for capacity from the same saturated scope. Refuse that blocking admission. Offer `trySpawn` or an explicitly owned nested scope.
- A normal close drains already accepted pending children. A failure close cancels pending children without starting them. Wake rejected producers. A queued child that depends on a parked capacity holder can still cause a dependency cycle. Document the possibility and expose the wait chain.
- Publish each terminal outcome to the scope before admitting a replacement. Release its slot exactly once. A shutdown closing the scope during admission must leave either a recorded child or an explicit refusal.

## Failure and cost

The default [supervision rule](31-supervision.md) closes on the first unhandled child failure. Domain errors returned as data remain ordinary results. Scope exit can take longer than its body and may wait indefinitely for a noncooperative child. A scope deadline requests cancellation. Only actual child termination discharges the cleanup obligation.

Test normal return with an unjoined child, body raise with pending children, a later child failure during cleanup, an escaped scope, capacity one with a nested spawn and a cancelled blocked producer. No admitted child may continue past a successful scope return. Verify peak live and pending counts under sustained admission.
