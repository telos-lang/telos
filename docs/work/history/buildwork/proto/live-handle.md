# The live handle: `Live`

Status: proposed 2026-11-05. Module: `live`.

The split comes from Self's mirrors, applied to authority:

- **The object** is plain and typed by its surface. Holding it lets you use it.
- **The handle** is a `Live<S, P, PP>`. Holding it lets you change the object.

```telos
/// Management handle for one object. Written in Telos. Invariant in all parameters.
/// S: declared self type. P: the object's surface. PP: a lower bound on the parent's surface.
class Live<S, P, PP> where S |= Protocol, P |= Protocol, PP |= Protocol {
  /// A new parentless object. It may have unmet requirements.
  Self.of<U>(_ proto: Proto<S, P, U>) -> Live<S, P, protocol {}>
    where protocol {} <: U

  /// A new object delegating to this one, adding its own entries.
  spawn<S2, P2, U2>(_ own: Proto<S2, P2, U2>) -> Live<S2, Refine<P, P2>, P>
    where S2 <: S, P <: U2

  /// A new object delegating to this one, adding nothing.
  spawn() -> Live<S, P, P>

  /// A new object with the same parent and entries, and copies of own slot values.
  clone() -> Live<S, P, PP>

  /// Replaces own entries. The surface doesn't change.
  redefine<S2, P2, U2>(_ fragment: Proto<S2, P2, U2>) -> Unit
    where S <: S2, P2 |= FitsIn<P>, PP <: U2

  /// Drops an own entry, falling back to the inherited route.
  clearOwn<Sel: Selector>(_ name: Sel) -> Unit
    where P |= Responds<Sel>, PP |= Responds<Sel>, RouteOf<P, Sel> == RouteOf<PP, Sel>

  /// Changes the parent. Raises ParentCycle if parent's chain contains this object.
  setParent<S2, P2, PP2>(_ parent: Live<S2, P2, PP2>) -> Unit
    where P2 <: PP, S <: S2

  /// The object at its surface type. Always the same object.
  object() -> P where P <: S

  surface -> SurfaceDescriptor
  ownEntries -> SurfaceDescriptor
  parentSurface -> Option<SurfaceDescriptor>
}

data ParentCycle(selfSurface: SurfaceDescriptor, parentSurface: SurfaceDescriptor)
impl Error for ParentCycle { message -> String { … } }
```

## Rules

- **PROTO-LIVE-INVARIANT.** `Live` is invariant in `S`, `P` and `PP`. So a handle can't
  hide part of its object's actual `S` or `P`, and static checks read actual rows.
  `PP` is a lower bound on the actual parent's surface, because `setParent` can move to
  a narrower parent. That's enough, since every check needing `PP` wants a lower bound.
- **PROTO-SURFACE-FIXED.** An object's surface is the `P` it was created with, for its
  whole lifetime. No operation changes it.
- **PROTO-DESCENDANT-SUB.** A child's surface is a subtype of its parent's: it's either
  `P` itself or `Refine<P, P2>`, and `Refine<P, P2> <: P` (ROW-REFINE).
- **PROTO-SELF-NARROWS.** Along a parent chain, `S` only narrows: `spawn` requires
  `S2 <: S`, and `setParent` requires `S <: S2`.
- **PROTO-NO-STALE.** Every operation preserves the handle's type, or returns a new
  object's handle. Aliased handles of one object never disagree, which is why
  `redefine`, `clearOwn` and `setParent` return `Unit`.
- **PROTO-ABSTRACT.** An object whose `P` isn't a subtype of its `S` is abstract.
  `object()` isn't callable on it, and no reference to it exists outside its handle.
  Its bodies only ever run with a concrete descendant as `me`.
- **PROTO-IDENTITY.** `object()` returns the same object every time, and `is`
  identity holds across calls.
- **PROTO-REDEFINE-FORM.** `redefine` accepts any section. Keys must already be in `P`,
  through `FitsIn`. A slot section declares a new slot
  ([object-semantics.md](object-semantics.md)).
- **PROTO-CLEAR-PAIR.** `clearOwn` on the getter of an own slot also clears its setter,
  and requires equal routes for both. `clearOwn` of a key with no own entry does
  nothing.
- **PROTO-REIFIED-GUARD.** Each `Live` and `Proto` member re-evaluates its `where`
  clauses from its reified type arguments before changing anything, and raises
  `TypeError` on failure. A proven call can never raise it. It exists because all
  shape checks here are static, while `Message#sendTo`, `DynamicMethod#invoke` and
  Dynamic sends may enter without them. Results are memoized per `TypeId` pair.

## Failure model

| Operation | Can raise | When |
|---|---|---|
| `Live.of`, `spawn(_)` | whatever a thunk raises | a slot initializer raises; no object is created |
| `spawn()`, `object()`, `clearOwn`, surface queries | nothing | |
| `clone` | nothing | no thunks run |
| `redefine` | whatever a thunk raises | a slot initializer raises; nothing changes |
| `setParent` | `ParentCycle` | the new parent's chain contains this object; nothing changes |
| any member, not proven | `TypeError` | PROTO-REIFIED-GUARD |

- **PROTO-ATOMIC.** Every operation either commits fully or changes nothing. Thunks run
  before the kernel installs anything, and the cycle check and link are one kernel step
  (KRN-LINK-SERIAL).

- **PROTO-V1-NOT-PROMISED.** Two v1 behaviors aren't promises to later versions, so
  growth can return without a break in contract ([deferred.md](deferred.md)):
  - that a failing type test stays false;
  - that `setParent` raises only `ParentCycle`.

Why no `ShapeConflict`:

- `redefine` can't break an object or any descendant. Its bodies need only `S2`, and
  every descendant's self type is a subtype of `S`, hence of `S2`.
- `setParent` can't either. A descendant inherits `S <: S2` through PROTO-SELF-NARROWS,
  and its surface is unaffected because `P2 <: PP` and surfaces are fixed.
- `object()` can't raise, since requirements never grow behind a handle.

So mutation needs no walk over descendants, and the graph has no child links.

## Uses

Self-style and JavaScript-style instances:

```telos
let copy = circleLive.clone().object()
let derived = circleLive.spawn().object()
```

Fixing a bug for every descendant:

```telos
shapeLive.redefine(
  Proto.of<Shape>().methods({ #describe(): |me| "area: \(me.area)" })
)
```

State pattern:

```telos
protocol Connection {
  status -> String
  send(_ text: String) -> Unit
}

let closedState = Live.of(
  Proto.of<Connection>()
    .lets({ #status: || "closed" })
    .methods({ #send(_): |me, text| raiseClosed() })
)

let openState = Live.of(
  Proto.of<Connection>()
    .lets({ #status: || "open" })
    .methods({ #send(_): |me, text| { … } })
)

let connectionLive = closedState.spawn()
let connection = connectionLive.object()

connectionLive.setParent(openState)
connection.status                        // "open"
```
