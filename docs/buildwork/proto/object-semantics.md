# Object semantics

Status: proposed 2026-11-05. How objects behave at runtime, independent of how the
kernel implements it.

## Model

An object has:

- a **parent link**, or none;
- **own entries**: for each selector, a stack of implementations (usually one);
- **own locations**: stored values, keyed by slot identity.

Behavior and state are separate. An entry decides what runs. A location holds a value.

| Implementation | Created by | When it runs |
|---|---|---|
| Method | `methods` | calls the body with `me` and the arguments |
| Override | `overrides` | calls the body with `me`, `next` and the arguments |
| Slot getter | `lets`, `vars`, `shared` | reads a location |
| Slot setter | `vars`, `shared` | writes a location |

## Lookup

- **PROTO-LOOKUP.** A send of `sel` to `r` takes the top implementation of `sel` in
  `r`'s own entries. Otherwise it continues from `r`'s parent, then that object's
  parent, and so on.
- **PROTO-LATE-SELF.** Whichever object holds the implementation, `me` is `r`, the
  object that received the send.
- **PROTO-NO-MISS.** Every selector in `r`'s surface resolves. Sends outside the
  surface reach no entry: proven code can't write them, and Dynamic ones reach the
  ordinary dNU and raise `MessageNotUnderstood`, including when an actual parent
  happens to have such an entry. dNU plays no part in delegation.

## Slots

- **PROTO-SLOT-IDENTITY.** Each object that declares a slot gets a new slot identity,
  and its location starts with the thunk's result. Locations are keyed by that
  identity, not by selector.

Reading and writing, for a slot declared on `D` and received by `r`:

| Slot kind | Read | Write |
|---|---|---|
| `lets` | `D`'s location | none |
| `vars` | nearest location for this slot, walking from `r` up to `D` | `r`'s own location, creating it if absent |
| `shared` | `D`'s location | `D`'s location |

```telos
let unit = circleLive.object()
let big = circleLive.spawn().object()

big.radius           // 1.0: nearest location is unit's
unit.radius = 2.0
big.radius           // 2.0
big.radius = 5.0     // creates big's own location
unit.radius          // 2.0
big.radius           // 5.0
```

- **PROTO-WRITE-LOCAL.** A `vars` write never changes an ancestor. Only a slot declared
  `shared` can, and that's visible at the declaration.
- **PROTO-ENTRY-BEFORE-LOCATION.** Lookup finds the entry first, and only a slot
  implementation consults locations. A write never adds an entry. If a descendant's
  computed getter shadows a `vars` getter, its setter still creates a location, and
  that value is unread. That is sound, but likely a mistake: PROTO-DEAD-WRITE-LINT
  flags a computed getter shadowing a slot getter while the slot's setter stays
  inherited.
- **PROTO-WRITE-NO-SHAPE.** A slot write changes only a location. It changes no entry,
  class or surface, so it costs a stored value, not a mutation.
- **PROTO-ORPHAN-SLOT.** An own location is read only while its slot's implementation
  is what lookup finds. After a reparent, a copy for a slot no longer on the chain is
  invisible. If the slot returns to the chain, the copy is visible again. Its type
  still fits, because a slot's type is fixed.

The identity rule is what makes reparenting safe. Keyed by selector, a stale own copy
of a `Float` could be read by a new parent's `lets` slot typed narrower.

## `next`

- **PROTO-NEXT-TYPE.** `next` has the entry's route as its callable type. Getters and
  methods alike call it as `next(…)`, including labels:
  `|me, next, doc, debug flag| next(doc, debug: flag)`.
- **PROTO-NEXT-TARGET.** Activating `next` runs the implementation below this one on
  the holder's stack. If there is none, it does lookup starting from the holder's
  parent. `me` stays the original receiver.
- **PROTO-NEXT-LATE.** A stack is an immutable value, and `redefine` replaces it whole.
  A `next` keeps the remainder of the stack it started from. Once that's exhausted, it
  does parent lookup at each activation, not when `next` was created. So a `next` that
  outlives its call follows later `setParent` operations and parent `redefine`
  operations. It stays well typed, since the parent's route stays a subtype.
- **PROTO-NEXT-SINGLE.** `next` reaches only the selector being overridden. A body
  that needs another parent selector goes through a helper, or waits for the deferred
  feature in [deferred.md](deferred.md).

```telos
let loud = circleLive.spawn(
  Proto.of<Circle>().overrides({
    #describe(): |me, next| next() + "!",
    #radius=(_): |me, next, value| next(value * 2.0),
  })
).object()

loud.radius = 2.0    // the slot setter runs with me = loud, so loud gets the copy
loud.radius          // 4.0
```

## Creation

- **PROTO-CREATE.** `Live.of` and `spawn(_)` run the initializers of the slots they
  declare, in canonical selector order, then create the object. A parent's slots aren't
  re-run for a child.

## `clone`

- **PROTO-CLONE.** A clone has the same parent, shares its entries' bodies, and gets
  shallow copies of all own locations. Children aren't copied, and thunks don't run.
- **PROTO-CLONE-DECLARES.** For each slot the original declared, the clone declares a
  new slot identity, starting from the original's current value. That includes `shared`
  slots: the clone is a new declaring object. Own copies of slots declared by ancestors
  keep their identity, because those slots are still on the chain.

The original's descendants keep reading the original.

## `redefine`

- **PROTO-REDEFINE-OWN.** `redefine` replaces the own stack of each key in the fragment.
  Keys elsewhere don't change. A descendant with no own entry for the key sees the new
  implementation at its next send. One with its own entry is unaffected, unless it
  overrides through `next`.
- **PROTO-REDEFINE-SLOT.** A slot section starts a new slot. Earlier locations for the
  old slot, on this object and on descendants, become orphans. Redefining with
  `methods` leaves the old slot's implementations replaced for those keys only.
- Routes may narrow, but the surface doesn't change. Callers keep seeing the declared
  route, and the narrower body is a subtype of it.

## Reparenting

- **PROTO-REPARENT.** After `setParent`, lookups and `next` activations that reach
  beyond this object use the new parent. Own entries and own locations stay.
- **PROTO-REPARENT-DESCENDANTS.** Descendants follow automatically, since lookup walks
  links, and no descendant is visited.
- **PROTO-NO-CYCLE.** Parent chains never contain a cycle.

## Concurrency

- **PROTO-SEND-ANY-INTERLEAVING.** A send racing with `redefine` or `setParent` sees
  the old or the new implementation. Either is sound, because each has a route fitting
  the surface. A body already running isn't interrupted or replaced.
- **PROTO-WRITE-ORDER.** Slot reads and writes have no ordering beyond what the
  language's memory rules give any object field. This set didn't review those rules.

## Summary

| Question | Answer |
|---|---|
| Does a child see a parent's new body? | Yes, at its next send |
| Does a child see a parent's written `vars`? | Yes, until the child writes its own |
| Does a child see a parent's new entries? | The parent can't gain entries |
| Can a surface change? | No |
| Does anything raise at a proven send? | Only the body itself |
