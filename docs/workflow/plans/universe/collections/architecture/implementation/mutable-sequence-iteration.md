# Mutable sequence iteration semantics

## Authority

The base `Iter`/`Iterate` protocol deliberately does **not** define mutation-during-iteration behavior. Individual collection specifications may impose stronger rules.

Therefore iterator optimization must begin from the owning collection's specification, not from a universal fail-fast assumption.

## Current collection contracts

### `Buffer<T>` — explicitly live

The authoritative Buffer specification states:

> each `next` observes the buffer's current initialized prefix.

Consequences:

- a successful `push` before exhaustion may add a value the existing iterator later observes;
- current size at iterator creation is not an exact yield count and is not an upper bound;
- fixed capacity is a semantic upper bound;
- compiler specialization must continue to observe the current prefix at each logical `next`;
- adding a mutation version would be a semantic change and is not part of this program.

### `List<T>` — mutation behavior unspecified

List's own specification delegates to the canonical iterator laws without adding a mutation rule.

The current source implementation is effectively live because `ListIter.next` checks `_values.size` on every call and then reads the current slot.

Do not freeze that source behavior into an authoritative guarantee merely because it is the current implementation.

Equally, do not add fail-fast versioning without a List specification decision.

For optimizer purposes:

- preserve the current source behavior in compiled code;
- initial size may be used only as a non-semantic reservation heuristic;
- a guarded optimized cursor cannot capture a fixed terminal index unless the source contract is separately ratified to permit it.

### `Array<T>` — fixed extent, mutable values

Array length does not change.

An iterator has exact cardinality equal to array length even though element values may be replaced while traversal is active.

Absent a stronger Array rule, optimized iteration must not snapshot element values: each indexed read observes the current stored value at that slot.

### `Slice<T>` — fixed view extent

Slice has fixed logical length. Its backing owner may be mutable, so values can change without changing cardinality.

Compiler may use exact extent for termination/reservation but must preserve live value reads from the backing owner.

### `Bytes` — fixed extent, mutable octets

Byte count is fixed; values may mutate.

Exact cardinality is safe. Value snapshotting is not implied.

### `MutMap` / `MutSet` — fail-fast

The authoritative specs explicitly use mutation versions.

Initial entry count is exact on the execution path that reaches ordinary exhaustion; any successful invalidating mutation raises rather than changing the traversal length.

Compiler specialization may use size for reservation/loop shape only while preserving the version guard at the same logical observations.

### `MutableBag` — currently live, R005 alternative

The authoritative MutableBag spec currently says iteration is live.

The planning workspace contains an R005 fail-fast alternative because multiplicity and positional changes can otherwise alter later observations.

Until R005 is ratified:

- production behavior remains live;
- no optimizer may assume versioning;
- initial total/distinct count is not exact cardinality;
- versioned source/runtime drafts remain proposal artifacts.

## Iterator exhaustion

The canonical iterator law that once-exhausted iterators remain exhausted applies independently of mutation policy.

Current/optimized iterators should therefore carry a terminal `_done` state when a live source could later grow after exhaustion.

Important examples:

- Buffer iterator reaches current prefix end -> marks exhausted; later push does not revive it;
- proposed fail-fast MutableBag cursor reaches exhaustion -> later mutation remains irrelevant;
- List current source **does not currently store `_done`**; if later append can revive an exhausted ListIter, that may conflict with the canonical exhaustion law and deserves a focused spec/implementation audit.

## List exhaustion audit

Current `ListIter.next` is:

```telos
if _index < _values.size {
  value = _values[_index]
  _index += 1
  Some(value)
} else {
  None
}
```

There is no terminal flag.

Sequence:

```text
list = [1]
it = list.iter
it.next -> Some(1)
it.next -> None
list.append(2)
it.next -> Some(2)   // current implementation
```

If the canonical `Iter` specification requires terminal exhaustion, this is an implementation/spec alignment issue independent of whether active mutation is live or fail-fast.

Resolve this before compiler cursor scalarization copies current ListIter behavior.

## Buffer exhaustion audit

Current BufferIter similarly has no `_done` flag and can potentially revive after a push that follows observed `None`.

Even with Buffer's explicit live current-prefix semantics, live-before-exhaustion and terminal-after-exhaustion are compatible:

- before first `None`, pushes may extend what the cursor can observe;
- once `None` is returned, `_done = true`; future pushes cannot revive it.

This is the preferred interpretation if the canonical exhaustion law is strict.

## Compiler rules

### Separate cardinality from value liveness

`Exact(n)` means number of successful yields on ordinary exhaustion, not that yielded values can be prefetched/snapshotted.

### Separate reservation hints from cardinality

Initial List/MutableBag/Buffer size can be useful for initial builder capacity but is not necessarily a logical bound.

### Preserve terminal exhaustion

Cursor scalar replacement must preserve `_done` semantics exactly. If a source cursor currently lacks `_done` contrary to canonical law, fix/ratify the source contract before specializing it.

### Mutation barriers

Alias analysis must treat unknown calls as possible value/length mutation according to the concrete collection's semantics.

## Required focused tests

For every mutable iterator family:

1. mutate before any `next`;
2. mutate between successful `next` calls;
3. shrink/remove current/later slots where supported;
4. grow/append before exhaustion;
5. observe `None`, mutate, call `next` again;
6. mutate values without changing length;
7. run optimized cursor on/off.

Tests should distinguish:

- live value observation;
- live length observation;
- fail-fast invalidation;
- terminal exhaustion.

## Decision consequence

Do not create a single `MutableIteratorMode` and apply it mechanically by mutability.

Mutation semantics are part of each collection contract. The compiler may optimize those semantics but cannot homogenize them.
