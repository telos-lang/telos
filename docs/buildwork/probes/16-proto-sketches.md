# 16. Typed prototypes: usage sketches and test map

Do nontrivial prototype programs hold together under the candidate in
[14-proto-core.md](14-proto-core.md) and [15-proto-surfaces.md](15-proto-surfaces.md)?

Status: specified 2026-11-05. All sketches are gate P now and should compile at B(proto). Desk results
come from reading the specs and aren't confirmed by a compiler. `new { … }` is a candidate spelling.

## Sketches

### PU-1. Differential inheritance, late self, resend

```telos
protocol Animal { name -> String; sound -> String; speak() -> String }
data Name(name: String)
data Sound(sound: String)

let animal = Proto.of<Animal>()
  .forward(to: Name(name: "?"))
  .extend(|me| new {
    speak() -> String { "\(me().name) says \(me().sound)" }
  })
// animal.make() is a compile error: the surface lacks `sound`.

let dog = animal
  .forward(to: Sound(sound: "woof"))
  .override(|me, base| new {
    speak() -> String { base.speak() + "!" }
  })

let rex = dog.override(|_, _| Name(name: "Rex")).make()
System.print(rex.speak())       // Rex says woof!
```

**Why it matters:** the earlier `speak` sees the later `Name`, and the resend keeps the final `me`.

Gaps:

1. `animal.make()`'s diagnostic must name `sound`, not print a whole row.
2. `override(|_, _| …)` replaces `name` with a layer that ignores both parameters. Inference must
   accept unused closure parameters of known type (PC-15).

### PU-2. A mixin over the rest of a surface

```telos
@sealed
class Counted {
  _base: protocol { run() -> Int }
  mut _runs: Int
  init Self(_ base: protocol { run() -> Int }) { _base = base; _runs = 0 }
  run() -> Int { _runs = _runs + 1; _base.run() }
  runs -> Int = _runs
}

counted<Me, **Rest>(_ p: Proto<Me, exact protocol { run() -> Int, **Rest }>)
  -> Proto<Me, exact protocol { run() -> Int, runs -> Int, **Rest }>
{
  p.override(|_, base| Counted(base))
}
```

Gaps:

1. Needs SURF-OP-VARS (PF-08): `Composed<{run, **Rest}, Counted>` must reduce to the declared row.
2. `exact protocol { …, **Rest }` has no stated meaning yet.
3. `base`'s expected type is the whole row, passed to a parameter wanting only `run`. Fine by width
   subtyping, if `exact` over a variable still allows it.

### PU-3. A method returning the object's own type

There is no `Self` type on protocols. A named recursive protocol does the work.

```telos
protocol Counter { count -> Int; bumped() -> Counter }

data CountSlot(count: Int)

counterAt(_ n: Int) -> Counter {
  Proto.of<protocol { count -> Int }>()
    .forward(to: CountSlot(count: n))
    .extend(|me| new { bumped() -> Counter { counterAt(me().count + 1) } })
    .make()
}

// Reuse at a richer final type, through a factory: F-bounded by hand.
bumper<X>(_ next: (Int) -> X) -> (Late<protocol { count -> Int }>) -> protocol { bumped() -> X } {
  |me| new { bumped() -> X { next(me().count + 1) } }
}
```

**Insight:** no `μ` type former and no higher-kinded `Self` are needed, because the final type is
named by its author. That covers covariant returns. Gap: this depends on recursive protocols
(DC-05, DC-06, PC-13), which the current checker can't yet answer.

### PU-4. A binary method

```telos
protocol Point { x -> Int; plus(_ other: Point) -> Point }
protocol ColorPoint { x -> Int; color -> String; plus(_ other: ColorPoint) -> ColorPoint }
class P { Self.up(_ c: ColorPoint) -> Point { c } }
```

**Required:** `up` rejected. `ColorPoint#plus` narrows a parameter, which is the standard
binary-method result, and it is right. Reusing the `plus` layer for both must still work through a
type-parameterized layer class. Test that this reads acceptably.

### PU-5. Integrity under override

```telos
protocol Auditing { audit(_ message: String) -> Unit }

@sealed
class Vault {
  _me: Late<Auditing>
  _store: Store
  init Self(_ me: Late<Auditing>, _ store: Store) { _me = me; _store = store }
  allowed(_ user: User) -> Bool { user.isAdmin }
  delete(_ user: User, _ key: String) -> Unit {
    if self.allowed(user) {          // early-bound: an override can't change this
      _store.delete(key)
      _me().audit("deleted \(key)")  // late-bound: declared as a specialization point
    }
  }
}

let vault = Proto.of<Auditing>()
  .extend(|me| Vault(me, store))
  .extend(|_| new { audit(_ message: String) -> Unit { log.write(message) } })

let forged = vault.override(|_, _| new { allowed(_ user: User) -> Bool { true } })
forged.make().delete(mallory, "x")   // still denied
```

**Insight:** `Me` is the layer's specialization interface (Kiczales and Lamping, 1992), and it shows up
in the type. Implicit late-bound `self`, as in Self and JavaScript, would let this forgery succeed.
This is the first thing the capability system should build on.

Gap: `forged.allowed(mallory)` now answers `true` while `delete` denies. A caller could be misled, but
gains no authority. Is that acceptable?

### PU-6. A typed dynamic parent

```telos
protocol Conn { send(_ bytes: Bytes) -> Unit }
class Closed { send(_ bytes: Bytes) -> Unit { ConnError().raise() } }
class Open { _socket: Socket; send(_ bytes: Bytes) -> Unit { _socket.write(bytes) } }

let parent = Switch<Conn>(Closed())
let conn = Proto.of<protocol {}>().forward<Conn>(to: parent).make()
parent.become(Open(socket))
conn.send(bytes)
```

**The rule this tests:** a surface change makes a new value. A same-surface change is ordinary
mutation of a typed slot. Self's assignable parent slots are then sound, because `P` is fixed.

Gap: if `Conn` declares `become`, `Switch`'s own member takes the stub's place. Hygiene rule needed.

### PU-7. Fresh and shared state

```telos
@sealed
class Counter {
  mut _n: Int
  init Self() { _n = 0 }
  bump() -> Int { _n = _n + 1; _n }
}
let shared = Counter()
let a = Proto.of<protocol {}>().extend(|_| Counter())       // fresh per make
let b = Proto.of<protocol {}>().forward(to: shared)         // shared by every make
```

**Required:** `a.make().bump()` twice gives `1`, `1`. `b.make().bump()` twice gives `1`, `2`.

**Insight:** aliasing is explicit at the construction site. This removes the hazard in
`.agents/skills/language-design/references/object-model.md`, where one write silently changes what
every delegating object sees.

### PU-8. A test double

```telos
protocol Fetcher { fetch(_ key: String) -> String; ttl -> Int }

let real: Proto<Fetcher, _> = …
let stubbed = real.override(|_, _| new { fetch(_ key: String) -> String { "stub" } }).make()
```

**Required:** `ttl` still comes from the real layers, and any of them that call `me().fetch` see the
stub. A target-less mock is `new { … }` alone. Gap: the `_` type hole in the annotation may not exist.

### PU-9. Meeting a trait

Proxies conform to no trait (`INT-RESULT-IS-SURFACE`), and prototype objects are in the same position.

```telos
@sealed
class IterableAdapter<S> {
  _o: S
  init Self(_ o: S) { _o = o }
  forward S to _o
}
impl<S> Iterable for IterableAdapter<S> where S <: protocol { iterator -> Iterator } {}
```

**Required:** works with `forward` stubs as witnesses (automatic reuse of inherent members,
`docs/specs/objects/traits.md:616`). Gap: conditional conformance via a subtype bound hits PC-05.

### PU-10. A list of recipes with different surfaces

```telos
let shapes: List<() -> Shape> = [&circleProto.make(), &squareProto.make()]
```

`Proto` is invariant (PC-09), so `List<Proto<_, Shape>>` is out. A factory is covariant.

Gap: `&p.make()` gives a `Family`. `FAM-UNBOUND-AS-FUNCTION` covers only unbound families, so nothing
says a one-entry bound family is a `() -> S`. Either state that, or closures are required.

### PU-11. `clone` with current state

```telos
protocol Point { x -> Int; x=(_ v: Int) -> Unit; clone() -> Point }

@sealed
class XSlot {
  mut _x: Int
  init Self(_ x: Int) { _x = x }
  x -> Int = _x
  x=(_ v: Int) -> Unit { _x = v }
}

pointAt(_ x: Int) -> Point {
  Proto.of<Point>()
    .extend(|_| XSlot(x))
    .extend(|me| new { clone() -> Point { pointAt(me().x) } })
    .make()
}
```

**Insight:** `make()` runs generators, so it gives fresh initial state, not a copy of live state. Copying
live state is what a layer writes, because state is private to layers. Is it acceptable that no generic
`clone` exists? Self's `clone` copies live slots. This design can't do that without reflective access
to private fields.

### PU-12. Recipes compose

```telos
let walker = Proto.of<Base>().extend(|me| new { walk() -> String { me().name } })
let swimmer = Proto.of<Base>().extend(|me| new { swim() -> String { me().name } })
let duck = walker.extend(swimmer.layer).forward(to: Name(name: "duck")).make()
```

**Required:** one `me` is shared across both recipes, and a collision on `extend` is a compile error, so
there's no linearization order to learn. **Algebra to test:** `Proto.of` is a unit, and `extend` is
associative up to observation. Gap: needs a public `layer -> (Late<Me>) -> S`.

## What the sketches add

| Sketch | New requirement | Related |
|---|---|---|
| PU-1 | selector-naming diagnostic for an unmet `make`; unused closure parameters | PC-04, PC-15 |
| PU-2 | row operators under row variables; meaning of `exact` with a tail variable | PF-08 |
| PU-3 | recursive protocols | PC-13, PF-22 |
| PU-5 | `Me` as a specialization interface | capability system |
| PU-6 | hygiene for a forwarder's own members | PF-01 |
| PU-9 | `where` enforcement at conformance | PC-05 |
| PU-10 | one-entry bound family as a function | families.md |
| PU-11 | decide: no generic `clone` | new |
| PU-12 | public `layer` member; monoid laws | new |

## Limits to confirm

These are deliberate. Each should be decided, not discovered.

- No slots with runtime-computed names. A class with dNU serves `Dynamic` interop (`DNU-LINT` permits it).
- No conformance on made objects. Adapt with `forward` (PU-9).
- No `Self` type on protocols. Use named recursive protocols (PU-3).
- One extra stub per depth until flattening is measured (PF-23).
- `me()` can raise during `make` (PC-02).
- Rest entries are excluded until probe 07 is decided (PF-16).

## Test map

When `packages/proto` exists, each invariant gets a test under `packages/proto/tests/runtime` or, for
rejections, a `dev check` fixture. Wire them into `scripts/test.sh invariants`.

| Invariant (candidate) | Statement | Tests |
|---|---|---|
| PROTO-NEW-VALUE | a surface change makes a new `Proto` with a new type; no object changes surface | PU-1, PF-19 |
| PROTO-REAL-METHODS | every route is a real method; no dNU and no search | PF-01, PF-04 |
| PROTO-LATE-EXPLICIT | only `me()` is late-bound; a layer's `self` is early-bound | PC-01, PU-5 |
| PROTO-REQ-DISCHARGE | `make` exists only when `S <: Me`, and that check covers every layer | PC-03, PC-04, PC-05 |
| PROTO-INVARIANT | `Proto` is invariant, so reified and static `S` agree | PC-08, PC-09 |
| PROTO-TIE-EXTENT | `me()` fails only during `make`, by raising; never a wrong value | PC-02 |
| PROTO-NO-PATH-BACK | no route from an object to its recipe | PF-21 |
| PROTO-DISJOINT | `extend` and `forward` reject any key collision; only `override` replaces | PF-07, PC-10 |
| PROTO-CLOSED | a made object's surface is closed by construction | PF-03, PF-05 |
| PROTO-EXPLICIT-ALIAS | `extend` state is per object; `forward` state is shared | PU-7 |
| PROTO-NO-INTRINSIC | the package holds no `native`, `Dynamic`, cast or dNU | source scan |
