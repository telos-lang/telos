# Rope and RopeBuilder

Use [Rope](../source/universe/text/rope.telos) for UTF-8 text with frequent
concatenation, persistent edits or multiple retained versions. Use String
when the text needs to occupy a single contiguous buffer. Both Rope types
live in `universe.text`. See [status](../STATUS.md) for execution coverage.

```telos
from universe.text import Rope, RopeBuilder

let draft = Rope("aé").appending("🙂z")
let selection = draft.sliceBytes(1, 7)
let revised = draft.replacingBytes(1, 7, with: "x")
let output = RopeBuilder()
output.append("[").append(rope: selection).append("]")
let saved = output.build
output.clear
```

The selection contains `é🙂`, the revised text is `axz`, and `saved`
still contains `[é🙂]` after the reset. These operations preserve the draft.

## Read and edit

| Operation | Contract |
| --- | --- |
| `Rope()`, `Rope(text)` | Empty root or one immutable nonempty String leaf |
| `byteCount`, `charCount`, `isEmpty` | Constant-time UTF-8 byte count, Unicode scalar count and emptiness |
| `concatenating(other)`, `appending(text)`, `prepending(text)` | Share unchanged subtrees and rebalance the joined spine |
| `isCharBoundary(offset)` | True at the start, end or a scalar boundary. False outside the text |
| `sliceBytes(start, end)` | Half-open range. Share complete subtrees and copy partial leaves |
| `inserting(text, atByte: offset)` | Insert at a scalar boundary. An out-of-bounds offset throws IndexError |
| `removingBytes(start, end)`, `replacingBytes(start, end, with: text)` | Splice validated half-open byte ranges |
| `chunks` | Fresh single-pass Iter yielding nonempty Strings in text order |
| `toString` | Return a single leaf directly or materialize contiguous text with one join |

Invalid ranges and offsets that split a scalar throw SliceError, even on
a zero-width edit. A byte offset counts UTF-8 bytes. A Unicode scalar can
occupy several bytes. A displayed character can contain several scalars.

## Build and reuse

`RopeBuilder` accepts `append(text)` and `append(rope: value)`. Both return
the same builder. Empty inputs are ignored. Read `byteCount` and `isEmpty`
at any time. `build` returns a persistent snapshot without consuming the
builder. `clear` releases all pending segments.

An occupied slot i represents 2^i consecutive nonempty appends. When a
new part arrives, join it to the right of each older occupied segment
until a free slot is reached. Build from low slots to high, prepending
each older segment. After n appends at most O(log n) slots remain.
A snapshot needs at most one join per occupied slot. Joining existing
ropes of different heights can cost more than joining single leaves.

## Storage and interoperability

Branches store height and both counts. Joining two AVL roots takes work
proportional to one plus their height difference. Finding a boundary
descends one spine. A partial slice also pays for the bytes copied from
its boundary leaves. Traversing all chunks takes linear time in the leaf
count and O(height) cursor space. Flattening several leaves adds a list
of chunk references and a contiguous result.

A String can remain a single large leaf. The source imposes no fixed leaf
size. Measure the cost of small edits within a large leaf before choosing a
split threshold. A future content hash must ignore tree shape and leaf
boundaries. Cross-type equality and Text conformance require a separate
decision. The current Text contract requires a contiguous Substring view.

The [consumer](../probes/rope/src/main.telos) checks public edits, cursor
order and snapshots. The [owner test](../source/tests/rope_checks.telos)
recomputes cached counts and branch heights. See the
[implementation notes](../architecture/implementation/rope.md) for the
join and rotation rules.
