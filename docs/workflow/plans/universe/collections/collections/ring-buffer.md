# RingBuffer and MutRingBuffer

[Source](../source/universe/collection/ring_buffer.telos) separates a bounded
snapshot from a writable circular buffer. Both retain capacity as a logical
bound. A negative capacity raises ArgumentError. Capacity zero is both full
and empty. Optional `get` accepts negative indices. Direct `at` accepts
only zero-based positions. Both report `size`, `capacity`, `isEmpty`,
`isFull`, `first`, `last` and front-to-back `iter`.

`MutRingBuffer<T>(capacity)` initializes a Buffer of Option slots once.
A live slot holds Some(payload), even for an optional payload. Vacated
slots are cleared to None. Head is zero when empty. A wrap test subtracts
the distance to the end before adding an index. Endpoint operations and
reads are O(1). Initialization and thaw cost O(capacity). Clear touches
only live slots.

| Selector | Success | Boundary |
| --- | --- | --- |
| `pushFront(x)`, `pushBack(x)` | Ok(Unit) | Full returns Error without mutation |
| `pushFrontOverwriting(x)` | Ok(None), or Ok(Some(evicted back)) | Zero capacity returns Error |
| `pushBackOverwriting(x)` | Ok(None), or Ok(Some(evicted front)) | Zero capacity returns Error |
| `popFront`, `popBack` | Some(removed item) | Empty returns None |
| `clear` | Empty, same capacity | Empty leaves cursors valid |

Each successful edit increments the mutation version once. Failed edits
preserve active iterators. Cursors check their version before yielding a
value or first reporting exhaustion. Every subsequent call returns None.

`freeze` copies the logical contents to dense storage in O(size).
`RingBuffer<T>.from(source, capacity: n)` accepts at most n items and reads
at most n + 1 before reporting overflow. Neither construction exposes
unused slots. Test wrap at both ends, capacity zero and one, rejected and
overwriting insertion, optional payloads, sticky exhaustion and snapshots.
