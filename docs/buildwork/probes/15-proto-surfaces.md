# 15. Typed prototypes: forward, rows and surfaces

What must `forward` and the row algebra guarantee for typed prototypes to be plain Telos?

Status: specified 2026-11-05. All candidates here are undecided. Nothing in this file has been
run. Gate **B(proto)** means `B(interception)` plus the candidates below.

## Insight

**The package needs no native code if `forward` can name type parameters.** One small class does
all the composing:

```telos
//! Candidate source: packages/proto/src/proto.telos. The name `proto` below refers to this.

type Late<T> = () -> T

/// Forwarding union. B's entries go to `over`; every other entry of A goes to `base`.
/// `forward` emits one real method per entry (P1). Sealed, so its surface is closed.
@sealed
class Composite<A, B> {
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
@sealed
class Switch<P> {
  mut _target: P
  init Self(_ target: P) { _target = target }
  become(_ target: P) -> Unit { _target = target }
  forward P to _target
}
```

**What this asks of the language.** `proposal-3.md` §4.1 assumed the first item. Ratified text
neither states nor rejects it.

| Candidate | Statement | Cost |
|---|---|---|
| **FWD-PARAMETRIC** | a sealed class may `forward` a type parameter, or a row operator over one. Stubs exist per reified instantiation. The type must not mention the declaring class. | shares the per-`TypeId` class synthesis `Proxy` already needs |
| **`Protocol::Without<Other>`** | row difference by key. `Override<A, B>` becomes the alias `Merge<A::Without<B>, B>`. | net zero intrinsics |
| **SURF-UNIVERSAL** | `Any`'s own members are in no row unless a declaration overrides them. Also answers PS-11. | feeds the `Any`/`Value`/`Object` redesign |
| **SURF-OP-VARS** | row operators reduce under a captured row variable on known keys, with lacks implied by signature formation. | checker work |
| **SURF-OP-TAIL** | `Omit`, pattern `Pick` and `Without` give open rows. `Exact` closes explicitly. | fixes PF-09 and PF-10 |
| **`new { … }`** | anonymous object expression: fresh sealed class instance, capturing like a closure. Spelling open, since `docs/specs/objects/object-declarations.md:120-132` keeps `object` a declaration. | needed only by sketches; also gives target-less mocks |

**Fallback if FWD-PARAMETRIC is rejected:** a native `Proxy.composing<A, B>(base, over)`, with the
same typing. That costs one intrinsic, and everything else stands.

**Defects the candidate exposes in ratified text** (desk):

1. **"Closed" and "exact" are conflated.** `data` surfaces are closed (`surfaces.md:128`). `Omit`'s
   result tail is unstated. If it stays closed, `SURF-WIDTH-SUB` (`surfaces.md:172-175`) makes
   `data D` not a subtype of `Readonly<D>`, which defeats the view. See PF-09.
2. **`forward` rule 1 against `SURF-PICK-EXACT-CLOSED`.** `forward Pick<R, #render(_)> to t` needs
   `U::Surface <:` a closed one-entry row (`typed-interception.md:178-179`), which any richer `U`
   fails. Rule 7 says patterns combine. The rule should be entry-wise. See PF-10.
3. **"Sacred" has no definition.** `SURF-SACRED` says the selector decides, but no list exists.
   `typed-interception.md:149` says identity selectors. TDR-0016 means `Bool` and `Block` control
   flow. See PF-12.
4. **The class row of the surface table omits trait-provided members** (`surfaces.md:129`), though
   `FAM-SNAPSHOT-EFFECTIVE` includes them and such sends type-check today (PC-14). See PF-15.
5. **`Override` over a final entry is unspecified.** See PF-14.
6. **Sketch syntax is stale.** Ratified examples use `private let target`. The parser says "`let`
   is not field syntax; use `_field`" (*observed*).

## Probes

### PF-01. `forward` over a type parameter

- **Gate:** B(interception)
- **Tests:** FWD-PARAMETRIC exists.
- **Required output:** `rex`, `true`.

```telos
@sealed
class Logged<S> {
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

| Outcome | Meaning |
|---|---|
| Rejected at the declaration | Decide between FWD-PARAMETRIC and the native fallback. |
| Accepted, and `l.name` is a miss | Stubs aren't synthesized per instantiation. |

Result: not run.

### PF-02. Non-regular and self-mentioning `forward`

- **Gate:** B(proto)
- **Tests:** the well-formedness clause. Without it, surfaces are infinite (DC-06).
- **Required:** both rejected at the declaration.

```telos
@sealed class K<A> { _next: K<List<A>>; forward K<List<A>> to _next }
```

```telos
@sealed class J<A> { _next: J<A>; forward J<A> to _next }
```

Result: not run.

### PF-03. Stubs follow static arguments, not the value's class

- **Gate:** B(proto)
- **Tests:** `Composite` routes only what its type arguments state. A richer value hides the rest,
  which is why a prototype's surface stays closed.
- **Required output:** `1`, a raised `MessageNotUnderstood` naming `l` for `d.b`, then `false`.

```telos
protocol A { a -> Int }
data D(a: Int, b: Int)
let l = Logged<A>(D(a: 1, b: 2))
let d: Dynamic = l
System.print(d.a)
System.print(l is protocol { b -> Int })
System.print(d.b)
```

Result: not run.

### PF-04. Stubs are real methods

- **Gate:** B(proto)
- **Tests:** P1. Every reflective route sees the stubs.

| Query on a `make()` result | Required | Result |
|---|---|---|
| `o.respondsTo(#speak())` | `true` | not run |
| `o.class.effectiveMethods.lookup(#speak())` | `Some`, with kind `ForwardStub` | not run |
| `&o.speak()` activation | same result as `o.speak()` | not run |
| a layer's `doesNotUnderstand` on an absent selector | never consulted; the object's default raises | not run |
| inline cache on a monomorphic site | hits on the composite's `TypeId` | not run |

### PF-05. The surface of a composite

- **Gate:** B(proto)
- **Tests:** `Composed<A, B> == A::Surface::Override<B::Surface>::Exact`. Compare by
  `TypeDescriptor.reflect`.

| `A` | `B` | Required result | Result |
|---|---|---|---|
| `{a}` | `{b}` | `exact {a, b}` | not run |
| `{a -> Int}` | `{a -> Int}` | `exact {a -> Int}` | not run |
| `{a -> Number}` | `{a -> Int}` | `exact {a -> Int}` | not run |
| `{a -> Int}` | `{a -> String}` | `exact {a -> String}`; `make` then decides | not run |
| `{a}` | open `Renderer` | `exact {a}` plus `Renderer`'s known entries | not run |
| `exact {}` | `Nothing` | `exact {}` (needs SURF-UNIVERSAL) | not run |

### PF-06. `Without`

- **Gate:** B(proto)
- **Tests:** the difference is by key alone, whatever the routes, flags or presence.

| `P` | `Q` | `P::Without<Q>` | Result |
|---|---|---|---|
| `{a, b}` | `{a}` | `{b}` | not run |
| `{a -> Int}` | `{a -> String}` | `{}` | not run |
| `{a?}` | `{a}` | `{}` | not run |
| `{a}` | `{a?}` | `{}` | not run |
| class surface with `final a` | `{a}` | `a` removed | not run |
| `{a, **R}` | `{a}` | `{**R}` | not run |
| `{**R}` | `{a}` | stuck, unless `R` lacks `a` | not run |

### PF-07. `extend` rejects any collision

- **Gate:** B(proto)
- **Tests:** stricter than `Merge`, which tolerates equal routes (`surfaces.md:110`). An equal route
  is still an accidental override.
- **Required:** both rejected, with a diagnostic naming the selector rather than a raw type equation.

```telos
data A(x: Int)
data B(x: Int)
let p = Proto.of<protocol {}>().forward(to: A(x: 1)).forward(to: B(x: 2))
```

```telos
data A(x: Int)
data B(x: String)
let p = Proto.of<protocol {}>().forward(to: A(x: 1)).forward(to: B(x: "s"))
```

Result: not run.

### PF-08. Row operators under a row variable

- **Gate:** B(proto), and P until then
- **Tests:** SURF-OP-VARS, which PU-2's mixin depends on.

| Expression | Required reduction | Result |
|---|---|---|
| `{a, **R}::Without<{a}>` | `{**R}` | not run |
| `{a, **R}::Override<{a', b}>` | `{a', b, **R}`, with `R` lacking `a`, `b` | not run |
| `{a, **R}::Merge<{b}>` | `{a, b, **R}`, with `R` lacking `b` | not run |
| `{**R}::Merge<{**Q}>` | stuck (PC-11) | not run |
| `exact protocol {a, **R}` | closed once `R` is instantiated by a closed row | not run |

Is lacks implied by the formation of a signature's types? Today's record form suggests so (PC-03).

### PF-09. Views of a closed type

- **Gate:** B(surfaces)
- **Tests:** defect 1.
- **Prediction as written:** rejected. **Required:** accepted, or `Readonly` is no use on sealed
  classes and `data`.

```telos
@sealed
class Account {
  mut _balance: Int
  init Self() { _balance = 0 }
  balance -> Int = _balance
  balance=(_ value: Int) -> Unit { _balance = value }
}
class P { Self.view(_ a: Account) -> Readonly<Account> { a } }
```

Result: not run.

### PF-10. `forward` with a closed `Pick`

- **Gate:** B(interception)
- **Tests:** defect 2.
- **Prediction as written:** the first rejected, the second accepted. **Required:** both accepted.

```telos
protocol R { render() -> Int; name -> String }
@sealed class F { _t: R; init Self(_ t: R) { _t = t }; forward Pick<R, #render()> to _t }
```

```telos
protocol R { render() -> Int; name -> String }
@sealed class F { _t: R; init Self(_ t: R) { _t = t }; forward Pick<R, #render...> to _t }
```

Result: not run.

### PF-11. Universal entries

- **Gate:** B(proto)
- **Tests:** SURF-UNIVERSAL, and the same question as PS-11.

| Check | Required | Result |
|---|---|---|
| `data P(x: Int)` as a layer | surface has exactly `x` | not run |
| two `data` layers, disjoint fields | no collision on `Object` members | not run |
| a layer that declares `toString` | `toString` is an entry and is routed | not run |
| two layers that declare `toString` | collision on `extend`; fine on `override` | not run |
| `D(first: 1, second: 2) is exact Pair` | `true` | not run |

### PF-12. Sacred and identity

- **Gate:** P, then B(proto)
- **Tests:** defect 3. Classify every `Object` member, then test a made object against the list.

| Member | Sacred, universal or routable? | Evidence needed |
|---|---|---|
| `===` | to decide | `const native primitive` today |
| `==`, `!=` | to decide | `Record` overrides `==` today, so not fixed in the code |
| `hash` | to decide | `native primitive` today |
| `class` | to decide | `native primitive` today |
| `toString`, `name` | to decide | |
| `respondsTo`, `understands`, `perform`, `doesNotUnderstand` | to decide | hierarchy redesign moves these |
| `matches` | to decide | |

Then: `o === o` is `true`. Two objects from one recipe are not `==`, even if their `data` layers are.
Is that the intended outcome? It is a limit of the design if `==` is sacred.

Result: not done.

### PF-13. Viewer

- **Gate:** B(proto), two modules
- **Tests:** stubs and `S` use `proto`'s lexical viewpoint, so `S` holds only public entries. See
  WC-03 and WC-04.
- **Required:** `b` is rejected at compile time.

```telos
// module a
from proto import Proto
class Layer { internal secret() -> Int { 1 }; open() -> Int { 2 } }
export make
make() -> protocol { open() -> Int } {
  Proto.of<protocol {}>().extend(|_| Layer()).make()
}
```

```telos
// module b
from a import make
System.print(make().open())
System.print(make().secret())
```

Record whether `Composed<S, Layer>` as evaluated in `a` mentions `secret`. If it does, then
`Merge` and `Composite::Surface` disagree, and `extend`'s result type must be defined through
`Composite`.

Result: not run.

### PF-14. `final`

- **Gate:** B(proto)
- **Tests:** defect 5, and what `final` promises across layers.

| Case | Required | Result |
|---|---|---|
| `override` over a flagged entry in `S` | rejected (row-level `FIN-NO-REDEFINE`) | not run |
| the same, after an upcast to a protocol drops the flag | accepted; the base layer's own `self` sends still get the final body | not run |
| `me().x` where `x` is final in the layer that provides it | direct bind allowed only when statically known | not run |

### PF-15. Trait-provided members

- **Gate:** B(surfaces)
- **Tests:** defect 4.
- **Required output:** `true`, and the layer's `greet` is routed.

```telos
trait Greeter { name -> String; greet() -> String { "hello, " + self.name } }
data Dog(name: String)
impl Greeter for Dog {}
System.print(Dog(name: "rex") is protocol { greet() -> String })
let o = Proto.of<protocol {}>().forward(to: Dog(name: "rex")).make()
System.print(o.greet())
```

Result: not run.

### PF-16. Rest entries

- **Gate:** B(proto), after a decision on [07-rest-dispatch.md](07-rest-dispatch.md)
- **Tests:** rest entries have no row key, so `Without` and `forward` have no defined answer. A layer
  with `sum(*)` over a base with `sum(_)` doesn't shadow it, since exact lookup wins.
- **Candidate:** rest entries are excluded from `proto` until 07 is decided, and a layer with one is
  a compile error. That is better than a silent miss.

Result: not run.

### PF-17. Generic routes

- **Gate:** B(proto)
- **Tests:** generic stubs, type arguments through a composite, and `Dynamic` inference.
- **Required:** `[2, 4]`, with `d.map(...)` following `DSP-DYNAMIC-GENERIC-INFER`.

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

Result: not run.

### PF-18. Optional entries

- **Gate:** B(proto)
- **Tests:** `forward` rule 3, under `SURF-OPTIONAL-SOUND`.

| Layer static type | `o.flush?()` | `o is protocol { flush()? -> Unit }` | Result |
|---|---|---|---|
| required `flush` | `Some(())` | `true` | not run |
| protocol with `flush()?`, value has it | `None`; not stubbed | `true`, since exact and absent | not run |
| protocol with `flush()?`, value lacks it | `None` | `true` | not run |

The second row is surprising: the value has `flush`, yet the object doesn't. Decide if that is acceptable.

### PF-19. The `Dynamic` boundary

- **Gate:** B(proto)
- **Tests:** stubs enforce declared types, so writes can't change a slot's type.

| Send on `d: Dynamic = o` | Required | Result |
|---|---|---|
| `d.x = "s"` where `x -> Int` | `TypeError(site: Argument(…))` | not run |
| `d.absent` | `MessageNotUnderstood(receiver: o)` | not run |
| `Message.of(#x).sendTo(o)` with `R = Int` | checked result | not run |

### PF-20. Interception order

- **Gate:** B(proto)
- **Tests:** what a wrapper sees, stated by where it sits.
- **Required:** a `Tracing` interceptor applied last logs `speak` and the `name` sent through `me()`.
  It does not log a layer's `self.helper()`. An interceptor applied below an `override` doesn't see
  the override, only the resend.

Then test `Proxy.transforming` with `Async<S>` applied in a layer: `make` must be unavailable if `Me`
requires the unmapped route.

Result: not run.

### PF-21. Sealing and path back

- **Gate:** B(proto)
- **Tests:** `PROTO-NO-PATH-BACK` and attenuation.

| Check | Required | Result |
|---|---|---|
| `TypeDescriptor.of(o)` | `Composite<S, P>`; can't be named outside `proto` | not run |
| `o is S` | `true` | not run |
| any reflective route from `o` to its `Proto` | none | not run |
| reading `_base` or `_over` without tooling authority | fails | not run |
| `Capability.attenuate<P, S>(o)`, then `of` | `Surface(…)` | not run |
| a layer's `me()` after attenuation | still the full object | not run |
| `x is protocol { … }` on a layer's `me()` | widens statically typed `R`; static views aren't authority | not run |

Record whether type arguments in `of(o)` leak layer classes in a way that matters.

### PF-22. Recursive surfaces

- **Gate:** B(proto), with DC-05 and DC-06
- **Tests:** `S <: Me` where routes mention a named protocol.
- **Required:** accepted, and `make()` returns a `Counter`.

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

Result: not run.

### PF-23. Cost

- **Gate:** B(proto), `scripts/bench.sh`
- **Measure:** against a hand-written class with the same methods.

| Measure | Why |
|---|---|
| send through depth 1, 4, 16 | each level is one forward stub; decides if flattening is worth it |
| `make()` with 1, 4, 16 layers | two allocations per layer |
| `override` in a loop, same type | `TypeId`s stay finite, but object depth grows |
| distinct `Composite` `TypeId`s in a large program | interning cost, with DC-07 |
| monomorphic site over one recipe | the `TypeId` should act like a Self map, so the cache stays monomorphic |

Result: not run.
