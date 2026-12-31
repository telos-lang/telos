# Reusable iterator construction

> [T0235 — Track reusable Universe iteration capabilities](../../../../tasks/closed/universe.iteration-capabilities.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Planning workspace — const-data / feat/const-data / d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8 (dirty checkout).

## Mission

Provide reusable cursor lifecycle, indexed and state-transition mechanics,
typed source capabilities and idiomatic module-owned constructors. Preserve
the canonical Iter/Iterate protocols, exact associated types, sticky exhaustion,
mutation semantics and optimized storage paths.

```telos
import universe.iteration as iter

let values = iter.repeat(42).take(3).toList
let numbers = iter.unfold(0, |n| Some((value: n, state: n + 1)))
let source = iter.iterable(|| iter.once(42))
```

No factory class; no naked trait-qualified factories; no new language syntax.
The accepted direction is shared Cursor and IndexedCursor bases. This revision
also selects StatefulCursor as a candidate baseline subject to C1 verification.
Concrete leaf conformances are explicit pending inheritance evidence probes.

## Reading order

1. [Public interfaces](architecture/interfaces.md) — authoritative for this plan's candidate API.
2. [Construction architecture](architecture/construction.md)
3. [Source capability and coherence](architecture/source-capability.md)
4. [Module organization and migration](architecture/organization.md)
5. [Collection migration](architecture/collection-migration.md)
6. [Source drafts](source/README.md)
7. [Decisions](DECISIONS.md), [questions](QUESTIONS.md), [audit](analysis/current-state.md)
8. [Checkpoints](checkpoints/README.md), [verification](verification/README.md), [status](STATUS.md)

docs/spec remains normative; docs/implementation owns canonical lifecycle.
No plan decision claims a new ratified language feature. Coordinate with
COLL004/COLL007 and callable-dispatch-reflection. No production edits here.

The iterator source drafts are mirrored in the staged full-package copy at
`docs/workflow/plans/universe/collections/source/universe-modernized/src/iteration/`.
That copy is planning source only and does not claim semantic or runtime
validation.
