# Evidence: 16-proto-sketches.md

Source spec: `docs/work/history/buildwork/probes/16-proto-sketches.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

## Method

- Binary: `target/debug/telos` built from `575b7e6ad` with `cargo build -p telos-cli --bin telos -j 2`.
- Universe: `telos universe ensure` into a scratch state dir (`artifacts` not touched), output `universe.telosc`, ~1m26s, once for all runs.
- Each fenced `telos` block is one package: `main.telos` (the block) plus an empty root `.telos` marker, entry `main`, name `probe`, version `0.1.0`.
- Check: `telos check --package-root D --name probe --version 0.1.0 --entry main --universe U --color never --plain`.
- Run (only when check exits 0): `telos compile ... --output out.telosc --state state`, then `telos run --universe U out.telosc`.
- Deviation from the README: the README names `telos dev check` / `telos dev run`. Those recompile the Universe from source on every call (about 2.5 minutes each, measured), so 170+ blocks were not feasible. The canonical artifact pipeline is used instead. `dev` was spot-checked on six probes (see `README.md` in this directory). Exit codes: 0 ok, 3 check errors, 70 internal/project error, 5 runtime error.
- Original `C.new()` forms fail on both paths with `does not understand 'new()'` (this build; `C()` works). Blocks that used `.new()` were also run as `_nw` variants, where `.new()` is replaced by `()`. Both results are listed; the `_nw` result is the usable one. Rows marked `_nw` are such variants.
- Probe-spec predictions are quoted in each probe below as written by the spec author. They are not results.

## Summary

| Probe | Gate | Block | Check exit | Diagnostic codes | Run exit | Run output (stdout) |
|---|---|---|---|---|---|---|
| PU-1 | None | 16_PU-1_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-2 | None | 16_PU-2_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-3 | None | 16_PU-3_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-4 | None | 16_PU-4_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-5 | None | 16_PU-5_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-6 | None | 16_PU-6_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-7 | None | 16_PU-7_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-8 | None | 16_PU-8_1 | 3 | syntax.invalid_token | not-run (check failed) | — |
| PU-9 | None | 16_PU-9_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-10 | None | 16_PU-10_1 | 3 | type.annotation.unresolved, name.unresolved | not-run (check failed) | — |
| PU-11 | None | 16_PU-11_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PU-12 | None | 16_PU-12_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |

## Analysis

**Status: sketches only. They do not compile at this commit, for the same syntax and surface reasons as 15.**

- PU-1 through PU-9, PU-11, PU-12: parse errors (most at the first `class` or at an object/prototype declaration form). Not analysed beyond that.
- PU-8: `syntax.invalid_token` ("Invalid token"), at a non-ASCII or unsupported token in the sketch.
- PU-10 (a list of recipes with different surfaces): `unresolved type Shape`, `unresolved name circleProto`, `unresolved name squareProto`. The prototype names are not in this build.
- Nothing here changes a decision; treat as design sketches until the proto surface exists.

## Per-probe evidence

<!-- spec section PU-1 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-1. Differential inheritance, late self, resend
>
> ```telos
> protocol Animal { name -> String; sound -> String; speak() -> String }
> data Name(name: String)
> data Sound(sound: String)
>
> let animal = Proto.of<Animal>()
>   .forward(to: Name(name: "?"))
>   .extend(|me| new {
>     speak() -> String { "\(me().name) says \(me().sound)" }
>   })
> // animal.make() is a compile error: the surface lacks `sound`.
>
> let dog = animal
>   .forward(to: Sound(sound: "woof"))
>   .override(|me, base| new {
>     speak() -> String { base.speak() + "!" }
>   })
>
> let rex = dog.override(|_, _| Name(name: "Rex")).make()
> System.print(rex.speak())       // Rex says woof!
> ```
>
> **Why it matters:** the earlier `speak` sees the later `Name`, and the resend keeps the final `me`.
>
> Gaps:
>
> 1. `animal.make()`'s diagnostic must name `sound`, not print a whole row.
> 2. `override(|_, _| …)` replaces `name` with a layer that ignores both parameters. Inference must
>    accept unused closure parameters of known type (PC-15).
>
</blockquote>

### PU-1 — Differential inheritance, late self, resend

- Gate: None; block `16_PU-1_1` (spec line 13).
- Source (`main.telos`):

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

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Animal`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-1_1/main.telos
````


<!-- spec section PU-2 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-2. A mixin over the rest of a surface
>
> ```telos
> sealed class Counted {
>   _base: protocol { run() -> Int }
>   mut _runs: Int
>   init Self(_ base: protocol { run() -> Int }) { _base = base; _runs = 0 }
>   run() -> Int { _runs = _runs + 1; _base.run() }
>   runs -> Int = _runs
> }
>
> counted<Me, **Rest>(_ p: Proto<Me, exact protocol { run() -> Int, **Rest }>)
>   -> Proto<Me, exact protocol { run() -> Int, runs -> Int, **Rest }>
> {
>   p.override(|_, base| Counted(base))
> }
> ```
>
> Gaps:
>
> 1. Needs SURF-OP-VARS (PF-08): `Composed<{run, **Rest}, Counted>` must reduce to the declared row.
> 2. `exact protocol { …, **Rest }` has no stated meaning yet.
> 3. `base`'s expected type is the whole row, passed to a parameter wanting only `run`. Fine by width
>    subtyping, if `exact` over a variable still allows it.
>
</blockquote>

### PU-2 — A mixin over the rest of a surface

- Gate: None; block `16_PU-2_1` (spec line 45).
- Source (`main.telos`):

```telos
sealed class Counted {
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

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `class`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-2_1/main.telos
````


<!-- spec section PU-3 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-3. A method returning the object's own type
>
> There is no `Self` type on protocols. A named recursive protocol does the work.
>
> ```telos
> protocol Counter { count -> Int; bumped() -> Counter }
>
> data CountSlot(count: Int)
>
> counterAt(_ n: Int) -> Counter {
>   Proto.of<protocol { count -> Int }>()
>     .forward(to: CountSlot(count: n))
>     .extend(|me| new { bumped() -> Counter { counterAt(me().count + 1) } })
>     .make()
> }
>
> // Reuse at a richer final type, through a factory: F-bounded by hand.
> bumper<X>(_ next: (Int) -> X) -> (Late<protocol { count -> Int }>) -> protocol { bumped() -> X } {
>   |me| new { bumped() -> X { next(me().count + 1) } }
> }
> ```
>
> **Insight:** no `μ` type former and no higher-kinded `Self` are needed, because the final type is
> named by its author. That covers covariant returns. Gap: this depends on recursive protocols
> (DC-05, DC-06, PC-13), which the current checker can't yet answer.
>
</blockquote>

### PU-3 — A method returning the object's own type

- Gate: None; block `16_PU-3_1` (spec line 72).
- Source (`main.telos`):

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

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Counter`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-3_1/main.telos
````


<!-- spec section PU-4 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-4. A binary method
>
> ```telos
> protocol Point { x -> Int; plus(_ other: Point) -> Point }
> protocol ColorPoint { x -> Int; color -> String; plus(_ other: ColorPoint) -> ColorPoint }
> class P { Self.up(_ c: ColorPoint) -> Point { c } }
> ```
>
> **Required:** `up` rejected. `ColorPoint#plus` narrows a parameter, which is the standard
> binary-method result, and it is right. Reusing the `plus` layer for both must still work through a
> type-parameterized layer class. Test that this reads acceptably.
>
</blockquote>

### PU-4 — A binary method

- Gate: None; block `16_PU-4_1` (spec line 96).
- Source (`main.telos`):

```telos
protocol Point { x -> Int; plus(_ other: Point) -> Point }
protocol ColorPoint { x -> Int; color -> String; plus(_ other: ColorPoint) -> ColorPoint }
class P { Self.up(_ c: ColorPoint) -> Point { c } }
```

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Point`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-4_1/main.telos
````


<!-- spec section PU-5 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-5. Integrity under override
>
> ```telos
> protocol Auditing { audit(_ message: String) -> Unit }
>
> sealed class Vault {
>   _me: Late<Auditing>
>   _store: Store
>   init Self(_ me: Late<Auditing>, _ store: Store) { _me = me; _store = store }
>   allowed(_ user: User) -> Bool { user.isAdmin }
>   delete(_ user: User, _ key: String) -> Unit {
>     if self.allowed(user) {          // early-bound: an override can't change this
>       _store.delete(key)
>       _me().audit("deleted \(key)")  // late-bound: declared as a specialization point
>     }
>   }
> }
>
> let vault = Proto.of<Auditing>()
>   .extend(|me| Vault(me, store))
>   .extend(|_| new { audit(_ message: String) -> Unit { log.write(message) } })
>
> let forged = vault.override(|_, _| new { allowed(_ user: User) -> Bool { true } })
> forged.make().delete(mallory, "x")   // still denied
> ```
>
> **Insight:** `Me` is the layer's specialization interface (Kiczales and Lamping, 1992), and it shows up
> in the type. Implicit late-bound `self`, as in Self and JavaScript, would let this forgery succeed.
> This is the first thing the capability system should build on.
>
> Gap: `forged.allowed(mallory)` now answers `true` while `delete` denies. A caller could be misled, but
> gains no authority. Is that acceptable?
>
</blockquote>

### PU-5 — Integrity under override

- Gate: None; block `16_PU-5_1` (spec line 108).
- Source (`main.telos`):

```telos
protocol Auditing { audit(_ message: String) -> Unit }

sealed class Vault {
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

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Auditing`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-5_1/main.telos
````


<!-- spec section PU-6 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-6. A typed dynamic parent
>
> ```telos
> protocol Conn { send(_ bytes: Bytes) -> Unit }
> class Closed { send(_ bytes: Bytes) -> Unit { ConnError().raise() } }
> class Open { _socket: Socket; send(_ bytes: Bytes) -> Unit { _socket.write(bytes) } }
>
> let parent = Switch<Conn>(Closed())
> let conn = Proto.of<protocol {}>().forward<Conn>(to: parent).make()
> parent.become(Open(socket))
> conn.send(bytes)
> ```
>
> **The rule this tests:** a surface change makes a new value. A same-surface change is ordinary
> mutation of a typed slot. Self's assignable parent slots are then sound, because `P` is fixed.
>
> Gap: if `Conn` declares `become`, `Switch`'s own member takes the stub's place. Hygiene rule needed.
>
</blockquote>

### PU-6 — A typed dynamic parent

- Gate: None; block `16_PU-6_1` (spec line 141).
- Source (`main.telos`):

```telos
protocol Conn { send(_ bytes: Bytes) -> Unit }
class Closed { send(_ bytes: Bytes) -> Unit { ConnError().raise() } }
class Open { _socket: Socket; send(_ bytes: Bytes) -> Unit { _socket.write(bytes) } }

let parent = Switch<Conn>(Closed())
let conn = Proto.of<protocol {}>().forward<Conn>(to: parent).make()
parent.become(Open(socket))
conn.send(bytes)
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Conn`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-6_1/main.telos
````


<!-- spec section PU-7 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-7. Fresh and shared state
>
> ```telos
> sealed class Counter {
>   mut _n: Int
>   init Self() { _n = 0 }
>   bump() -> Int { _n = _n + 1; _n }
> }
> let shared = Counter()
> let a = Proto.of<protocol {}>().extend(|_| Counter())       // fresh per make
> let b = Proto.of<protocol {}>().forward(to: shared)         // shared by every make
> ```
>
> **Required:** `a.make().bump()` twice gives `1`, `1`. `b.make().bump()` twice gives `1`, `2`.
>
> **Insight:** aliasing is explicit at the construction site. This removes the hazard in
> `.agents/skills/language-design/references/object-model.md`, where one write silently changes what
> every delegating object sees.
>
</blockquote>

### PU-7 — Fresh and shared state

- Gate: None; block `16_PU-7_1` (spec line 159).
- Source (`main.telos`):

```telos
sealed class Counter {
  mut _n: Int
  init Self() { _n = 0 }
  bump() -> Int { _n = _n + 1; _n }
}
let shared = Counter()
let a = Proto.of<protocol {}>().extend(|_| Counter())       // fresh per make
let b = Proto.of<protocol {}>().forward(to: shared)         // shared by every make
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `class`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-7_1/main.telos
````


<!-- spec section PU-8 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-8. A test double
>
> ```telos
> protocol Fetcher { fetch(_ key: String) -> String; ttl -> Int }
>
> let real: Proto<Fetcher, _> = …
> let stubbed = real.override(|_, _| new { fetch(_ key: String) -> String { "stub" } }).make()
> ```
>
> **Required:** `ttl` still comes from the real layers, and any of them that call `me().fetch` see the
> stub. A target-less mock is `new { … }` alone. Gap: the `_` type hole in the annotation may not exist.
>
</blockquote>

### PU-8 — A test double

- Gate: None; block `16_PU-8_1` (spec line 178).
- Source (`main.telos`):

```telos
protocol Fetcher { fetch(_ key: String) -> String; ttl -> Int }

let real: Proto<Fetcher, _> = …
let stubbed = real.override(|_, _| new { fetch(_ key: String) -> String { "stub" } }).make()
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.invalid_token]: Invalid token
  context: source: <scratch>/pkg/16_PU-8_1/main.telos
````


<!-- spec section PU-9 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-9. Meeting a trait
>
> Proxies conform to no trait (`INT-RESULT-IS-SURFACE`), and prototype objects are in the same position.
>
> ```telos
> sealed class IterableAdapter<S> {
>   _o: S
>   init Self(_ o: S) { _o = o }
>   forward S to _o
> }
> impl<S> Iterable for IterableAdapter<S> where S <: protocol { iterator -> Iterator } {}
> ```
>
> **Required:** works with `forward` stubs as witnesses (automatic reuse of inherent members,
> `docs/spec/lang/objects/traits.md:616`). Gap: conditional conformance via a subtype bound hits PC-05.
>
</blockquote>

### PU-9 — Meeting a trait

- Gate: None; block `16_PU-9_1` (spec line 192).
- Source (`main.telos`):

```telos
sealed class IterableAdapter<S> {
  _o: S
  init Self(_ o: S) { _o = o }
  forward S to _o
}
impl<S> Iterable for IterableAdapter<S> where S <: protocol { iterator -> Iterator } {}
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `class`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-9_1/main.telos
````


<!-- spec section PU-10 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-10. A list of recipes with different surfaces
>
> ```telos
> let shapes: List<() -> Shape> = [&circleProto.make(), &squareProto.make()]
> ```
>
> `Proto` is invariant (PC-09), so `List<Proto<_, Shape>>` is out. A factory is covariant.
>
> Gap: `&p.make()` gives a `Family`. `FAM-UNBOUND-AS-FUNCTION` covers only unbound families, so nothing
> says a one-entry bound family is a `() -> S`. Either state that, or closures are required.
>
</blockquote>

### PU-10 — A list of recipes with different surfaces

- Gate: None; block `16_PU-10_1` (spec line 206).
- Source (`main.telos`):

```telos
let shapes: List<() -> Shape> = [&circleProto.make(), &squareProto.make()]
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `Shape`
   +-[<scratch>/pkg/16_PU-10_1/main.telos:1:24]
 1 | let shapes: List<() -> Shape> = [&circleProto.make(), &squareProto.make()]
   :                        -----
   :                        `-- unresolved type `Shape`
   `----
error[name.unresolved]: unresolved name `circleProto`
   +-[<scratch>/pkg/16_PU-10_1/main.telos:1:35]
 1 | let shapes: List<() -> Shape> = [&circleProto.make(), &squareProto.make()]
   :                                   -----------
   :                                   `-- unresolved name `circleProto`
   `----
error[name.unresolved]: unresolved name `squareProto`
   +-[<scratch>/pkg/16_PU-10_1/main.telos:1:56]
 1 | let shapes: List<() -> Shape> = [&circleProto.make(), &squareProto.make()]
   :                                                        -----------
   :                                                        `-- unresolved name `squareProto`
   `----
````


<!-- spec section PU-11 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-11. `clone` with current state
>
> ```telos
> protocol Point { x -> Int; x=(_ v: Int) -> Unit; clone() -> Point }
>
> sealed class XSlot {
>   mut _x: Int
>   init Self(_ x: Int) { _x = x }
>   x -> Int = _x
>   x=(_ v: Int) -> Unit { _x = v }
> }
>
> pointAt(_ x: Int) -> Point {
>   Proto.of<Point>()
>     .extend(|_| XSlot(x))
>     .extend(|me| new { clone() -> Point { pointAt(me().x) } })
>     .make()
> }
> ```
>
> **Insight:** `make()` runs generators, so it gives fresh initial state, not a copy of live state. Copying
> live state is what a layer writes, because state is private to layers. Is it acceptable that no generic
> `clone` exists? Self's `clone` copies live slots. This design can't do that without reflective access
> to private fields.
>
</blockquote>

### PU-11 — `clone` with current state

- Gate: None; block `16_PU-11_1` (spec line 217).
- Source (`main.telos`):

```telos
protocol Point { x -> Int; x=(_ v: Int) -> Unit; clone() -> Point }

sealed class XSlot {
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

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Point`
    expected: ";", newline
  context: source: <scratch>/pkg/16_PU-11_1/main.telos
````


<!-- spec section PU-12 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PU-12. Recipes compose
>
> ```telos
> let walker = Proto.of<Base>().extend(|me| new { walk() -> String { me().name } })
> let swimmer = Proto.of<Base>().extend(|me| new { swim() -> String { me().name } })
> let duck = walker.extend(swimmer.layer).forward(to: Name(name: "duck")).make()
> ```
>
> **Required:** one `me` is shared across both recipes, and a collision on `extend` is a compile error, so
> there's no linearization order to learn. **Algebra to test:** `Proto.of` is a unit, and `extend` is
> associative up to observation. Gap: needs a public `layer -> (Late<Me>) -> S`.
>
> ## What the sketches add
>
> | Sketch | New requirement | Related |
> |---|---|---|
> | PU-1 | selector-naming diagnostic for an unmet `make`; unused closure parameters | PC-04, PC-15 |
> | PU-2 | row operators under row variables; meaning of `exact` with a tail variable | PF-08 |
> | PU-3 | recursive protocols | PC-13, PF-22 |
> | PU-5 | `Me` as a specialization interface | capability system |
> | PU-6 | hygiene for a forwarder's own members | PF-01 |
> | PU-9 | `where` enforcement at conformance | PC-05 |
> | PU-10 | one-entry bound family as a function | families.md |
> | PU-11 | decide: no generic `clone` | new |
> | PU-12 | public `layer` member; monoid laws | new |
>
> ## Limits to confirm
>
> These are deliberate. Each should be decided, not discovered.
>
> - No slots with runtime-computed names. A class with dNU serves `Dynamic` interop (`DNU-LINT` permits it).
> - No conformance on made objects. Adapt with `forward` (PU-9).
> - No `Self` type on protocols. Use named recursive protocols (PU-3).
> - One extra stub per depth until flattening is measured (PF-23).
> - `me()` can raise during `make` (PC-02).
> - Rest entries are excluded until probe 07 is decided (PF-16).
>
> ## Test map
>
> When `packages/proto` exists, each invariant gets a test under `packages/proto/tests/runtime` or, for
> rejections, a `dev check` fixture. Wire them into `scripts/test.sh invariants`.
>
> | Invariant (candidate) | Statement | Tests |
> |---|---|---|
> | PROTO-NEW-VALUE | a surface change makes a new `Proto` with a new type; no object changes surface | PU-1, PF-19 |
> | PROTO-REAL-METHODS | every route is a real method; no dNU and no search | PF-01, PF-04 |
> | PROTO-LATE-EXPLICIT | only `me()` is late-bound; a layer's `self` is early-bound | PC-01, PU-5 |
> | PROTO-REQ-DISCHARGE | `make` exists only when `S <: Me`, and that check covers every layer | PC-03, PC-04, PC-05 |
> | PROTO-INVARIANT | `Proto` is invariant, so reified and static `S` agree | PC-08, PC-09 |
> | PROTO-TIE-EXTENT | `me()` fails only during `make`, by raising; never a wrong value | PC-02 |
> | PROTO-NO-PATH-BACK | no route from an object to its recipe | PF-21 |
> | PROTO-DISJOINT | `extend` and `forward` reject any key collision; only `override` replaces | PF-07, PC-10 |
> | PROTO-CLOSED | a made object's surface is closed by construction | PF-03, PF-05 |
> | PROTO-EXPLICIT-ALIAS | `extend` state is per object; `forward` state is shared | PU-7 |
> | PROTO-NO-INTRINSIC | the package holds no `native`, `Dynamic`, cast or dNU | source scan |
>
</blockquote>

### PU-12 — Recipes compose

- Gate: None; block `16_PU-12_1` (spec line 242).
- Source (`main.telos`):

```telos
let walker = Proto.of<Base>().extend(|me| new { walk() -> String { me().name } })
let swimmer = Proto.of<Base>().extend(|me| new { swim() -> String { me().name } })
let duck = walker.extend(swimmer.layer).forward(to: Name(name: "duck")).make()
```

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ")" before the unexpected token
  context:
    found: `{`
    expected: ")"
  context: source: <scratch>/pkg/16_PU-12_1/main.telos
````


