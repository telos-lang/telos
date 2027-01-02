# Broadcast and latest-value delivery

[Design index](../README.md) · 39 · Proposed contract

## Different delivery promises

A [point-to-point channel](34-channels.md) assigns one message to one receiver. Reusing it for subscribers that must each see the same event would split the sequence between them. Define separate abstractions so the sender knows what a successful publication means.

| Operation | Reliable bounded broadcast | Latest value |
|---|---|---|
| Subscribe | Start with the next publication | Read the current version immediately if present |
| Publish | Commit once space is available for every current subscriber | Replace the previous version immediately |
| Slow reader | Applies backpressure to publication | Observes the newest version and a version gap |
| Empty subscriber set | Publication succeeds with no recipients and no history | Retain the latest value |
| Close | Drain committed sequence, then closed | Offer last unseen version, then closed |

## Reliable broadcast

Use a bounded ring with monotonically increasing positions and one cursor per live subscriber. A reader acquires the next item in order. Release a slot when every still-interested cursor has advanced. Joining subscribers start at the current tail. Removing a slow subscriber can release space, so re-evaluate waiting producers on detach.

A pending publish is uncommitted until there is space. Determine the recipient set at commit. If cancellation wins earlier, no subscriber receives the publication. Once committed, sender cancellation cannot remove it. Wake readers after advancing the tail. Closing prevents new publications. Detaching is idempotent and releases retained references. Avoid guessing when a caller has lost interest from the presence of an outstanding observation handle.

## Latest value

Retain one versioned value and one last-observed version per subscriber. A read records both version and payload at the same commit. A later publish can overwrite the shared slot without changing a committed read. An explicit absent state permits publishing `None`. The consumer can detect skipped versions and can request a new snapshot. This protocol is inappropriate for commands that must each execute.

Broadcast shares one stored message among readers, retaining the same mutable object identity. Applications requiring independent snapshots must construct them. Latest-value delivery bounds stored history at the cost of intentionally skipped intermediate updates.

Test a fast reader and a stalled reader with capacity two. A third reliable publication waits until the slow cursor advances or detaches. Three latest-value updates before the slow read produce one observation of version three. Check close, late subscription policy, cancellation of a blocked publisher and collection after the last subscriber leaves. A closed source refuses new subscriptions.
