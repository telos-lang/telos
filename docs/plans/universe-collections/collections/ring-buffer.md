# RingBuffer<T> — proposed contract

Status: source draft; mutation/iteration rules remain under R003.
See [reference source](../source/universe/collection/ring_buffer.telos) and
[utility fixtures](../source/tests/list_map_utility_test.telos).

RingBuffer is an identity-bearing, fixed-capacity, mutable double-ended
sequence. It differs from Deque (growable) and Buffer (initialized prefix,
not circular). A capacity of zero is valid, both empty and full. Negative
capacity raises ArgumentError. No automatic overwrite.

The constructor initializes exactly capacity Option slots. Maintain
0 <= count <= capacity, head == 0 when empty, and head in [0, capacity)
otherwise. Every logical slot is Some, every unoccupied physical slot None.
A stored None payload is Some(None), distinct from unoccupied storage.

Compute physical index with a subtraction-based wrap test. Front insertion
calculates a candidate head without publishing it until the slot write succeeds.
Pop clears the slot to release retained references. Clear clears only live slots
and resets head/count. End operations and observations O(1), construction
O(capacity), clear O(count), storage O(capacity).

Push on full returns Error; empty pop returns None. Neither advances version.
Successful push/pop and nonempty clear advance exactly once. No-op clear does
not invalidate a cursor. An active cursor checks version before testing count,
including when it yielded the last item but has not returned None. After the
first None it must not check the version again. Prefer the canonical
ConcurrentMutation diagnostic when integrating R003; the draft Error is not
the final diagnostic contract.

Source Buffer operations must be private, exact/final or guarded under D032;
preflight catchable resource failures before logical commit. No callback-based
comparison or equality is needed. Do not promise deep freezing, static Object
materialization or a public unchecked indexed API.

## Model and measurements

Compare every operation against a List model at capacities 0, 1, 2, 3, 32 and 33.
Run many more operations than capacity, alternate ends, clear at wrapped heads,
and retain cursors across successful/no-op changes. Include Some(None) payloads,
distinct object payloads and forced GC after pop/clear. Check no references to
removed payloads remain in physical slots. P19 compares preinitialized Buffer
source policy with a labeled host circular-buffer ceiling. Only generic storage
assistance is eligible after measurement.
