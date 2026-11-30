# Evidence: 15-proto-surfaces.md

Source spec: `docs/work/history/buildwork/probes/15-proto-surfaces.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| PF-13 | B(proto), two modules | 15_PF-13_1 | not run | multi-module block | — | — |
| PF-13 | B(proto), two modules | 15_PF-13_2 | not run | multi-module block | — | — |
| None | None | 15_pre_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-01 | B(interception) | 15_PF-01_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-02 | B(proto) | 15_PF-02_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-02 | B(proto) | 15_PF-02_2 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-03 | B(proto) | 15_PF-03_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-07 | B(proto) | 15_PF-07_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-07 | B(proto) | 15_PF-07_2 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-09 | B(surfaces) | 15_PF-09_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-10 | B(interception) | 15_PF-10_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-10 | B(interception) | 15_PF-10_2 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-15 | B(surfaces) | 15_PF-15_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-17 | B(proto) | 15_PF-17_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PF-22 | B(proto), with DC-05 and DC-06 | 15_PF-22_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |

## Analysis

**Status: not testable at this commit. Every block in this file fails to parse or depends on the absent `proto` surface. Desk-level gaps only.**

- Nearly all blocks fail with `syntax.unrecognized_token` at the first `class` (PF-01, PF-02, PF-03, PF-07, PF-09, PF-17, PF-22, the file's own `//!` candidate-source note) or at `protocol`/`{` (PF-15). The declaration form used by the proposal (`protocol`, `forward`, `Without`, `extend`, `exact`, `final` members) is not parsed by the current parser in this position.
- PF-10 and PF-16: parse errors at `R` (a row-variable form).
- Nothing in this file should be read as evidence for or against the proposal. The next step is a parser/spec check for the proto declaration syntax, then a rerun.

## Per-probe evidence

### PF-13 — Viewer

- Gate: B(proto), two modules; block `15_PF-13_1` (spec line 354).
- Source (`main.telos`):

```telos
// module a
from proto import Proto
class Layer { internal secret() -> Int { 1 }; open() -> Int { 2 } }
export make
make() -> protocol { open() -> Int } {
  Proto.of<protocol {}>().extend(|_| Layer()).make()
}
```

Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).

### PF-13 — Viewer

- Gate: B(proto), two modules; block `15_PF-13_2` (spec line 364).
- Source (`main.telos`):

```telos
// module b
from a import make
System.print(make().open())
System.print(make().secret())
```

Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).

### None — None

- Gate: None; block `15_pre_1` (spec line 13).
- Source (`main.telos`):

```telos
//! Candidate source: packages/proto/src/proto.telos. The name `proto` below refers to this.

type Late<T> = () -> T

/// Forwarding union. B's entries go to `over`; every other entry of A goes to `base`.
/// `forward` emits one real method per entry (P1). Sealed, so its surface is closed.
sealed class Composite<A, B> {
  _base: A
  _over: B
  init Self(base: A, over: B) { _base = base; _over = over }
  forward A::Surface::Without<B::Surface> to _base
  forward B to _over
}

type Composed<A, B> = Composite<A, B>::Surface

data UntiedSelf()
impl Error for UntiedSelf { message -> String { "me() forced before make() returned" } }

class Knot<T> {
  mut _value: Option<T>
  init Self() { _value = Option::None }
  tie(_ value: T) -> Unit { _value = Option::Some(value) }
  get() -> T {
    match _value {
      Option::Some(value) => value
      Option::None => UntiedSelf().raise()
    }
  }
}

data Nothing()

/// Immutable recipe. Me is the type of `me()`, S the surface so far. Invariant in both.
data Proto<Me, S> internal(_build: (Late<Me>) -> S) where S |= Protocol

impl<Me, S> Proto<Me, S> {
  Self.of<M>() -> Proto<M, exact protocol {}> { Proto(|_| Nothing()) }

  /// Adds entries, with late self. A key collision is a compile error.
  extend<P>(_ layer: (Late<Me>) -> P) -> Proto<Me, Composed<S, P>>
    where S::Surface::Without<P::Surface> == S::Surface
  {
    Proto(|me| Composite(base: _build.call(me), over: layer(me)))
  }

  /// Adds entries served by an existing object, with its own self and state.
  forward<P>(to target: P) -> Proto<Me, Composed<S, P>>
    where S::Surface::Without<P::Surface> == S::Surface
  {
    Proto(|me| Composite(base: _build.call(me), over: target))
  }

  /// Replaces entries. `base` is the object so far, so a send to it is a resend.
  override<P>(_ layer: (Late<Me>, S) -> P) -> Proto<Me, Composed<S, P>> {
    Proto(|me| {
      let base = _build.call(me)
      Composite(base: base, over: layer(me, base))
    })
  }

  /// Wraps every route of the object so far.
  around<I>(_ interceptor: I) -> Proto<Me, S> where I |= Interceptor<S> {
    Proto(|me| Proxy.of(_build.call(me), via: interceptor))
  }

  /// Same layers, stronger self.
  needing<M>() -> Proto<M, S> where M <: Me {
    Proto(|me: Late<M>| _build.call(me))
  }

  /// Ties the knot. Absent until the surface meets Me.
  make() -> S where S <: Me {
    let knot = Knot<S>()
    let object = _build.call(|| knot.get())
    knot.tie(object)
    object
  }
}

/// Typed dynamic parent: same surface, so the parent may change.
sealed class Switch<P> {
  mut _target: P
  init Self(_ target: P) { _target = target }
  become(_ target: P) -> Unit { _target = target }
  forward P to _target
}
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `class`
    expected: ";", newline
  context: source: <scratch>/pkg/15_pre_1/main.telos
````


<!-- spec section PF-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-01. `forward` over a type parameter
>
> - **Gate:** B(interception)
> - **Tests:** FWD-PARAMETRIC exists.
> - **Required output:** `rex`, `true`.
>
> ```telos
> sealed class Logged<S> {
>   _target: S
>   init Self(_ target: S) { _target = target }
>   forward S to _target
> }
> protocol Named { name -> String }
> data Dog(name: String)
> let l = Logged<Named>(Dog(name: "rex"))
> System.print(l.name)
> System.print(l.respondsTo(#name))
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Rejected at the declaration | Decide between FWD-PARAMETRIC and the native fallback. |
> | Accepted, and `l.name` is a miss | Stubs aren't synthesized per instantiation. |
>
> Result: not run.
>
</blockquote>

### PF-01 — `forward` over a type parameter

- Gate: B(interception); block `15_PF-01_1` (spec line 143).
- Source (`main.telos`):

```telos
sealed class Logged<S> {
  _target: S
  init Self(_ target: S) { _target = target }
  forward S to _target
}
protocol Named { name -> String }
data Dog(name: String)
let l = Logged<Named>(Dog(name: "rex"))
System.print(l.name)
System.print(l.respondsTo(#name))
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `class`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-01_1/main.telos
````


<!-- spec section PF-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-02. Non-regular and self-mentioning `forward`
>
> - **Gate:** B(proto)
> - **Tests:** the well-formedness clause. Without it, surfaces are infinite (DC-06).
> - **Required:** both rejected at the declaration.
>
> ```telos
> sealed class K<A> { _next: K<List<A>>; forward K<List<A>> to _next }
> ```
>
> ```telos
> sealed class J<A> { _next: J<A>; forward J<A> to _next }
> ```
>
> Result: not run.
>
</blockquote>

### PF-02 — Non-regular and self-mentioning `forward`

- Gate: B(proto); block `15_PF-02_1` (spec line 169).
- Source (`main.telos`):

```telos
sealed class K<A> { _next: K<List<A>>; forward K<List<A>> to _next }
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `class`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-02_1/main.telos
````


### PF-02 — Non-regular and self-mentioning `forward`

- Gate: B(proto); block `15_PF-02_2` (spec line 173).
- Source (`main.telos`):

```telos
sealed class J<A> { _next: J<A>; forward J<A> to _next }
```

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `class`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-02_2/main.telos
````


<!-- spec section PF-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-03. Stubs follow static arguments, not the value's class
>
> - **Gate:** B(proto)
> - **Tests:** `Composite` routes only what its type arguments state. A richer value hides the rest,
>   which is why a prototype's surface stays closed.
> - **Required output:** `1`, a raised `MessageNotUnderstood` naming `l` for `d.b`, then `false`.
>
> ```telos
> protocol A { a -> Int }
> data D(a: Int, b: Int)
> let l = Logged<A>(D(a: 1, b: 2))
> let d: Dynamic = l
> System.print(d.a)
> System.print(l is protocol { b -> Int })
> System.print(d.b)
> ```
>
> Result: not run.
>
</blockquote>

### PF-03 — Stubs follow static arguments, not the value's class

- Gate: B(proto); block `15_PF-03_1` (spec line 186).
- Source (`main.telos`):

```telos
protocol A { a -> Int }
data D(a: Int, b: Int)
let l = Logged<A>(D(a: 1, b: 2))
let d: Dynamic = l
System.print(d.a)
System.print(l is protocol { b -> Int })
System.print(d.b)
```

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `A`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-03_1/main.telos
````


<!-- spec section PF-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-07. `extend` rejects any collision
>
> - **Gate:** B(proto)
> - **Tests:** stricter than `Merge`, which tolerates equal routes (`surfaces.md:110`). An equal route
>   is still an accidental override.
> - **Required:** both rejected, with a diagnostic naming the selector rather than a raw type equation.
>
> ```telos
> data A(x: Int)
> data B(x: Int)
> let p = Proto.of<protocol {}>().forward(to: A(x: 1)).forward(to: B(x: 2))
> ```
>
> ```telos
> data A(x: Int)
> data B(x: String)
> let p = Proto.of<protocol {}>().forward(to: A(x: 1)).forward(to: B(x: "s"))
> ```
>
> Result: not run.
>
</blockquote>

### PF-07 — `extend` rejects any collision

- Gate: B(proto); block `15_PF-07_1` (spec line 248).
- Source (`main.telos`):

```telos
data A(x: Int)
data B(x: Int)
let p = Proto.of<protocol {}>().forward(to: A(x: 1)).forward(to: B(x: 2))
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `{`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-07_1/main.telos
````


### PF-07 — `extend` rejects any collision

- Gate: B(proto); block `15_PF-07_2` (spec line 254).
- Source (`main.telos`):

```telos
data A(x: Int)
data B(x: String)
let p = Proto.of<protocol {}>().forward(to: A(x: 1)).forward(to: B(x: "s"))
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `{`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-07_2/main.telos
````


<!-- spec section PF-09 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-09. Views of a closed type
>
> - **Gate:** B(surfaces)
> - **Tests:** defect 1.
> - **Prediction as written:** rejected. **Required:** accepted, or `Readonly` is no use on sealed
>   classes and `data`.
>
> ```telos
> sealed class Account {
>   mut _balance: Int
>   init Self() { _balance = 0 }
>   balance -> Int = _balance
>   balance=(_ value: Int) -> Unit { _balance = value }
> }
> class P { Self.view(_ a: Account) -> Readonly<Account> { a } }
> ```
>
> Result: not run.
>
</blockquote>

### PF-09 — Views of a closed type

- Gate: B(surfaces); block `15_PF-09_1` (spec line 284).
- Source (`main.telos`):

```telos
sealed class Account {
  mut _balance: Int
  init Self() { _balance = 0 }
  balance -> Int = _balance
  balance=(_ value: Int) -> Unit { _balance = value }
}
class P { Self.view(_ a: Account) -> Readonly<Account> { a } }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `class`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-09_1/main.telos
````


<!-- spec section PF-10 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-10. `forward` with a closed `Pick`
>
> - **Gate:** B(interception)
> - **Tests:** defect 2.
> - **Prediction as written:** the first rejected, the second accepted. **Required:** both accepted.
>
> ```telos
> protocol R { render() -> Int; name -> String }
> sealed class F { _t: R; init Self(_ t: R) { _t = t }; forward Pick<R, #render()> to _t }
> ```
>
> ```telos
> protocol R { render() -> Int; name -> String }
> sealed class F { _t: R; init Self(_ t: R) { _t = t }; forward Pick<R, #render...> to _t }
> ```
>
> Result: not run.
>
</blockquote>

### PF-10 — `forward` with a closed `Pick`

- Gate: B(interception); block `15_PF-10_1` (spec line 302).
- Source (`main.telos`):

```telos
protocol R { render() -> Int; name -> String }
sealed class F { _t: R; init Self(_ t: R) { _t = t }; forward Pick<R, #render()> to _t }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `R`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-10_1/main.telos
````


### PF-10 — `forward` with a closed `Pick`

- Gate: B(interception); block `15_PF-10_2` (spec line 307).
- Source (`main.telos`):

```telos
protocol R { render() -> Int; name -> String }
sealed class F { _t: R; init Self(_ t: R) { _t = t }; forward Pick<R, #render...> to _t }
```

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `R`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-10_2/main.telos
````


<!-- spec section PF-15 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-15. Trait-provided members
>
> - **Gate:** B(surfaces)
> - **Tests:** defect 4.
> - **Required output:** `true`, and the layer's `greet` is routed.
>
> ```telos
> trait Greeter { name -> String; greet() -> String { "hello, " + self.name } }
> data Dog(name: String)
> impl Greeter for Dog {}
> System.print(Dog(name: "rex") is protocol { greet() -> String })
> let o = Proto.of<protocol {}>().forward(to: Dog(name: "rex")).make()
> System.print(o.greet())
> ```
>
> Result: not run.
>
</blockquote>

### PF-15 — Trait-provided members

- Gate: B(surfaces); block `15_PF-15_1` (spec line 394).
- Source (`main.telos`):

```telos
trait Greeter { name -> String; greet() -> String { "hello, " + self.name } }
data Dog(name: String)
impl Greeter for Dog {}
System.print(Dog(name: "rex") is protocol { greet() -> String })
let o = Proto.of<protocol {}>().forward(to: Dog(name: "rex")).make()
System.print(o.greet())
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected "{" or newline or member terminator before the unexpected token
  context:
    found: `;`
    expected: "{", newline or member terminator
  context: source: <scratch>/pkg/15_PF-15_1/main.telos
````


<!-- spec section PF-17 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-17. Generic routes
>
> - **Gate:** B(proto)
> - **Tests:** generic stubs, type arguments through a composite, and `Dynamic` inference.
> - **Required:** `[2, 4]`, with `d.map(...)` following `DSP-DYNAMIC-GENERIC-INFER`.
>
> ```telos
> protocol Doubler { map<U>(_ f: (Int) -> U) -> List<U> }
> class L {
>   map<U>(_ f: (Int) -> U) -> List<U> { List<U>.from([f.call(1), f.call(2)]) }
> }
> let o = Proto.of<protocol {}>().extend(|_| L()).make()
> System.print(o.map(|x| { x * 2 }))
> let d: Dynamic = o
> System.print(d.map(|x| { x * 2 }))
> ```
>
> Result: not run.
>
</blockquote>

### PF-17 — Generic routes

- Gate: B(proto); block `15_PF-17_1` (spec line 421).
- Source (`main.telos`):

```telos
protocol Doubler { map<U>(_ f: (Int) -> U) -> List<U> }
class L {
  map<U>(_ f: (Int) -> U) -> List<U> { List<U>.from([f.call(1), f.call(2)]) }
}
let o = Proto.of<protocol {}>().extend(|_| L()).make()
System.print(o.map(|x| { x * 2 }))
let d: Dynamic = o
System.print(d.map(|x| { x * 2 }))
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Doubler`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-17_1/main.telos
````


<!-- spec section PF-22 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PF-22. Recursive surfaces
>
> - **Gate:** B(proto), with DC-05 and DC-06
> - **Tests:** `S <: Me` where routes mention a named protocol.
> - **Required:** accepted, and `make()` returns a `Counter`.
>
> ```telos
> protocol Counter { count -> Int; bumped() -> Counter }
> data CountSlot(count: Int)
> class Make {
>   Self.at(_ n: Int) -> Counter {
>     Proto.of<protocol { count -> Int }>()
>       .forward(to: CountSlot(count: n))
>       .extend(|me| new { bumped() -> Counter { Make.at(me().count + 1) } })
>       .make()
>   }
> }
> System.print(Make.at(1).bumped().count)
> ```
>
> Result: not run.
>
</blockquote>

### PF-22 — Recursive surfaces

- Gate: B(proto), with DC-05 and DC-06; block `15_PF-22_1` (spec line 494).
- Source (`main.telos`):

```telos
protocol Counter { count -> Int; bumped() -> Counter }
data CountSlot(count: Int)
class Make {
  Self.at(_ n: Int) -> Counter {
    Proto.of<protocol { count -> Int }>()
      .forward(to: CountSlot(count: n))
      .extend(|me| new { bumped() -> Counter { Make.at(me().count + 1) } })
      .make()
  }
}
System.print(Make.at(1).bumped().count)
```

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Counter`
    expected: ";", newline
  context: source: <scratch>/pkg/15_PF-22_1/main.telos
````


