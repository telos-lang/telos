# The scheduling contract

[Design index](../README.md) · 21 · Proposed contract

## Public extension point

A minimal policy can order opaque runnable rights. The following sketch uses ordinary traits. A queue of closed `() -> Unit` actions is a fallback representation if trait view dispatch needs further qualification. Either form must preserve the same admission checks.

```telos
export trait Scheduler {
  enqueue(_ work: Runnable) -> Unit
  next() -> Option<Runnable>
}
```

`Runnable` here denotes an executor-issued opaque class, with read-only scheduling attributes. Only the owning driver redeems it. A custom runtime built directly on [continuations](../execution/06-primitives.md) may instead define its own work record. The restricted queue interface makes an ordering plugin smaller and less privileged than a complete driver.

## Reference policy

1. Record the admission identity before invoking the policy. Enqueue fresh work at the tail. Resumption after a wait or voluntary yield counts as a new admission.
2. Choose the oldest live admission. Discard stale reservations without spending a user turn. Bound stale scanning and arrange compaction without changing live order.
3. Validate owner and generation on selection. Transfer the reservation to running before calling the body. Mark the driver's selection complete before user code can reenter.
4. Accept counterexamples such as `A, B, C` where A yields and B completes. The next running order must be A, B, C, A if nothing else becomes eligible.

Never enqueue the same live turn twice. A wake during a turn records readiness and cannot jump ahead of the current user stack. FIFO orders admission to this queue. It does not specify real-world completion times.

## Faulty policy behavior

Reject a foreign item, a repeated item or a claim that no work exists when the admission ledger still contains eligible work withheld without a declared reason. Surface the policy fault to the driver owner. Keep the ledger authoritative for cleanup, including if enqueue throws after retaining a copy. Revoke the failed admission before retry or disposal. Do not silently switch to FIFO. A policy callback cannot suspend or recursively drive its own queue while a decision is open.

A custom policy may choose deadlines, priorities or logical timestamps. It must document any starvation and eligibility conditions. Additional metadata can live behind the policy's own ordinary records. FIFO avoids comparison overhead but offers no priority guarantee.

Exercise duplicate admission, cancellation at queue head, malicious replay and a policy raising during enqueue. Compare the count of outstanding obligations with live runnable rights after each transition.
