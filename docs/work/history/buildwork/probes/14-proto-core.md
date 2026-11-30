# 14. Typed prototypes: the generator core

Can prototypes stand on ordinary function typing, with no trusted rule of their own?

Status: specified 2026-11-05. The design below is a **candidate**, not ratified.
Results marked *observed* came from `dev check` on a binary built from `df5902c23` plus
another session's uncommitted `telos-semantic` edits. **`dev run` was blocked throughout**, so
no runtime behavior has been observed (see [README.md](README.md)).

## Insight

**A prototype is a generator, and delegation is its fixpoint.** Inheritance has long been
modeled as the fixpoint of a function from `self` to a record of methods (Cook and Palsberg,
1989), with mixins as wrappers over `self` and `super` (Bracha and Cook, 1990). The candidate
makes that model the implementation.

```text
type Late<T> = () -> T                   late-bound self, as one layer sees it
layer       = (Late<Me>) -> P            builds one fragment, given late self
override    = (Late<Me>, S) -> P         the same, also given the object so far
Proto<Me,S> = (Late<Me>) -> S            immutable recipe, composed from layers
make()      : S  when S <: Me            ties the knot
```

- **A surface change makes a new value.** `extend` returns a new `Proto` with a new type. No
  object ever changes surface, so `VALUE-TYPE-STABLE` is untouched.
- **Recipe and object are separate** (`pro` and `obj` in Fisher and Mitchell, 1995). An object
  has no route back to its recipe, so holding one grants no power to re-bind `self`.
- **There are two selves, on purpose.** In a layer, `self` is that layer and is early-bound.
  `me()` is the whole object and is late-bound. Open recursion is opt-in per send.
- **`Me` is a single declared type.** Layers ask for what they need through callable subtyping:
  `(Late<Narrow>) -> P` fits where `(Late<Wide>) -> P` is expected when `Wide <: Narrow`.

**The claim under test.** `proto` has no natives, casts, `Dynamic` or dNU. So its soundness
should reduce to three premises:

1. callable subtyping;
2. the `where S <: Me` bound on `make`;
3. the `forward` rule ([15-proto-surfaces.md](15-proto-surfaces.md)).

Each probe here attacks a premise.

**What the record encoding can and can't show.** Records have rows today, so closure-valued
fields stand in for methods. That tests layering, late self and requirement discharge. It can't
test selector rows, stubs or dispatch.

**Why not the alternatives** (desk):

| Alternative | Why not |
|---|---|
| dNU chain walk (the archived `Prototype` in `docs/spec/design/drafts/proxy.md`, at `b95da529c^`) | breaks P1 and `DNU-LINT`; invisible to surfaces |
| `Merge` plus an interception router (`proposal-2.md` §7.3) | `Proxy` can't widen a surface (`INT-TRANSFORM-KEYS`), needs a target, and leaves `self` at the target |
| Flow-typed mutation of an object's shape | breaks `VALUE-TYPE-STABLE` under aliasing |
| `around<Me, C>(me, args)` pre-methods | needs a target-less stub, exhaustive `match C::Sel` and a row-split law; its one gain is no untied window (PC-02) |
| Traits as layers with synthesized conformance | `docs/spec/lang/objects/traits.md:990` forbids runtime-created conformance; class-side requirements have no answer |

## Prelude

Paste this at the top of any probe marked `// prelude`.

```telos
type Late<T> = () -> T

class Knot<T> {
  mut _value: Option<T>
  init Self() { _value = Option::None }
  tie(_ value: T) -> Unit { _value = Option::Some(value) }
  get() -> T { _value.unwrap }
}

data Proto<Me, S>(build: (Late<Me>) -> S)

class Protos {
  // Class-side because of PC-05. This body is rejected until PC-06 is fixed.
  Self.make<Me, S>(_ p: Proto<Me, S>) -> S where S <: Me {
    let knot = Knot<S>()
    let object = p.build.call(|| { knot.get() })
    knot.tie(object)
    object
  }
}
```

## Probes

### PC-01. Late self and resend

- **Gate:** C, both modes
- **Tests:** an earlier layer sees a later layer's entry through `me`. A resend reaches the
  earlier body with `me` still the final object.
- **Required output:** `hello, base`, then `hello, child, super=base`.

```telos
// prelude
type Greeter = { greet: () -> String, name: () -> String }
type NameR = { name: () -> String, ... }
class Demo {
  Self.base(_ me: Late<NameR>) -> Greeter {
    { greet: || { "hello, " + me().name.call() }, name: || { "base" } }
  }
  Self.child(_ me: Late<NameR>) -> Greeter {
    let base = Demo.base(me)
    { greet: base.greet, name: || { "child, super=" + base.name.call() } }
  }
}
let plain: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { Demo.base(me) })
let child: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { Demo.child(me) })
System.print(Protos.make(plain).greet.call())
System.print(Protos.make(child).greet.call())
```

Result: an equivalent file without `Proto` was accepted by `dev check` (*observed*). Not run.

### PC-02. Forcing self during `make`

- **Gate:** C, `dev run`
- **Tests:** the one runtime failure the design admits (`PROTO-TIE-EXTENT`). It must raise, and
  must never produce a wrong value.
- **Required:** the first file raises. In the second, the stashed `me` also raises afterwards.

```telos
// prelude
type G = { name: () -> String }
let eager: Proto<G, G> = Proto(build: |me: Late<G>| {
  let forced = me().name.call()
  { name: || { forced } }
})
System.print(Protos.make(eager).name.call())
```

```telos
// prelude
type G = { name: () -> String }
class Stash { Self.saved: Option<Late<G>> = Option::None }
let leaky: Proto<G, G> = Proto(build: |me: Late<G>| {
  Stash.saved = Option::Some(me)
  panic("layer failed")
})
// Run make under a catch, then force Stash.saved.
```

| Outcome | Meaning |
|---|---|
| Raises | As designed. The window is checked, not unsound. |
| Static rejection | Better than designed. Record which rule does it. |
| Wrong value | Soundness bug. |

Result: an equivalent of the first file was accepted by `dev check` (*observed*). That is
expected, since no static rule exists. Not run.

### PC-03. Requirement met, with a row-variable mixin

- **Gate:** C, both modes
- **Tests:** the full positive path: root recipe, known-key mixin over `**S`, then `make`.
- **Required output:** `hello, rex`.

```telos
// prelude
type Needs = { name: () -> String, ... }
type NameP = { name: () -> String }
class Mix {
  Self.withGreet<Me, **S>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> () -> String)
    -> Proto<Me, { greet: () -> String, **S }>
  {
    let built = |me: Late<Me>| { { **p.build.call(me), greet: layer.call(me) } }
    Proto(build: built)
  }
}
class Demo {
  Self.root() -> Proto<Needs, NameP> {
    let built = |me: Late<Needs>| { { name: || { "rex" } } }
    Proto(build: built)
  }
  Self.run() -> String {
    let full = Mix.withGreet(Demo.root(), |me: Late<Needs>| { || { "hello, " + me().name.call() } })
    Protos.make(full).greet.call()
  }
}
System.print(Demo.run())
```

Result (*observed*): rejected at the `withGreet` call with
`type.record.row_inference_underconstrained` and `type.generic.inference_conflict`. The definition
of `withGreet` raised no diagnostic. The cause is isolated in PC-19. The prelude's `make` is also
rejected, by PC-06. Not run.

### PC-04. Requirement unmet

- **Gate:** C, `dev check`
- **Tests:** premise 2. `make` is the single check that discharges every layer's requirement.
- **Required:** rejected at the `make` call, with a diagnostic naming the missing field.

```telos
// prelude
type Needs = { name: () -> String, ... }
type GreetP = { greet: () -> String }
class Demo {
  Self.bad(_ p: Proto<Needs, GreetP>) -> GreetP { Protos.make(p) }
}
```

Result (*observed*): rejected at the `make` call with `type.generic.inference_conflict`, "generic
argument constraints conflict". The requirement on the diagnostic isn't met, because it doesn't
name `name`. The same file also shows the prelude's PC-06 error.

### PC-05. `where` over owner parameters

- **Gate:** C, `dev check`, one file per row
- **Tests:** `SURF-CONDITIONAL`, which says a conditional member exists only when its `where`
  holds. The candidate's `make` is written as a conditional member, so this decides whether it
  can be.
- **Required:** every row rejected.

```telos
data B<T>(v: T)
impl<T> B<T> {
  need() -> Int where T <: Int { 1 }
}
class P { Self.bad(_ b: B<String>) -> Int { b.need() } }
```

| Row | Bound | Call | Result |
|---|---|---|---|
| a | `T <: Int` | `B<String>.need()` | **accepted**, no diagnostic (*observed*) |
| b | `T == Int` | `B<String>.need()` | rejected, `type.generic.constraint_unsatisfied` (*observed*) |
| c | `T \|= Tag` | `B<String>.need()` | rejected, `type.generic.constraint_unsatisfied` (*observed*) |
| d | `S <: R` on `B<R, S>` | `B<Int, String>.need()` | **accepted**, no diagnostic (*observed*) |
| e | `S <: R` on a class-side generic | `Ops.need(b)` with `B<Int, String>` | rejected, `type.generic.inference_conflict` (*observed*) |
| f | `S <: R` with structural `R`, `S` | `Box<{x: Int}, {y: Int}>.open()` through aliases | **accepted**, no diagnostic (*observed*) |

So only the `<:` form is unenforced, and only for a member's `where` over owner parameters. The
same gap affects `build()` and `object()` in [proto.md](../proto/proto.md), whose
`where P <: Q` has this form.

Then measure the damage. This variant relies on the bound in its body.

- **Gate:** C, both modes
- **Required:** rejected at check.

```telos
data B<T>(v: T)
impl<T> B<T> {
  inc() -> Int where T <: Int { v + 1 }
}
System.print(B<String>(v: "s").inc())
```

| Outcome | Meaning |
|---|---|
| Rejected | Row a's gap is only in the unused case. Find out why. |
| Accepted, then a runtime miss | A proven send reached the wrong receiver. A checker soundness bug. |

Result: not run.

### PC-06. Lifting a bound through a callable

- **Gate:** C, `dev check`, one file each
- **Tests:** whether `where S <: R` reaches nested positions. The candidate's `make` needs
  `() -> S` to fit `() -> R`.
- **Required:** all accepted.

```telos
class P { Self.up<R, S>(_ x: S) -> R where S <: R { x } }
```

```telos
class P { Self.thunk<R, S>(_ x: () -> S) -> () -> R where S <: R { x } }
```

```telos
class P { Self.param<R, S>(_ x: (R) -> Int) -> (S) -> Int where S <: R { x } }
```

```telos
class Box<+T> { }
class P { Self.box<R, S>(_ x: Box<S>) -> Box<R> where S <: R { x } }
```

Baseline, with the same shape and no type parameters:

```telos
type XY = { x: Int, y: Int }
type XO = { x: Int, ... }
class P { Self.thunk(_ f: () -> XY) -> () -> XO { f } }
```

Result (*observed*): `up` and the baseline accepted. `thunk` rejected with
`type.return.mismatch`, `required () -> R`, `assumed () -> S`. `param` and `box` not run. The
assumption is used at the top level but not below it, so the relation seems to lose its
environment in nested positions.

Three workarounds for `make`'s thunk also failed (*observed*):

| Thunk body | Diagnostic |
|---|---|
| `let upcast: Me = knot.get(); upcast` | `type.call.argument_mismatch`: still `() -> S` against `() -> Me` |
| `Protos.up(knot.get())` | `type.generic.inference_conflict`: the assumed `S <: Me` doesn't discharge `up`'s own bound |
| `Protos.up<Me, S>(knot.get())` | `type.annotation.unresolved`, "unresolved type `Protos`" (see PC-16) |

So **`make` with `Me` distinct from `S` can't be typed on today's checker.** Probes using the prelude
need this fixed first. A `make` over `Proto<S, S>` needs no bound, and may serve meanwhile (not checked).

### PC-07. A layer asking for less

- **Gate:** C, `dev check`
- **Tests:** premise 1, the rule that lets `Me` be one declared type.
- **Required:** accepted.

```telos
type Late<T> = () -> T
type Wide = { a: Int, b: Int, ... }
type Narrow = { a: Int, ... }
class P {
  Self.fit(_ layer: (Late<Narrow>) -> Int) -> (Late<Wide>) -> Int { layer }
}
```

Result (*observed*): accepted.

### PC-08. `Proto` is invariant

- **Gate:** C, `dev check`
- **Tests:** an undeclared parameter of `data` defaults to invariant.
- **Required:** rejected.

```telos
type Late<T> = () -> T
data Proto<Me, S>(build: (Late<Me>) -> S)
class P {
  Self.widen(_ p: Proto<{ ... }, { x: Int, y: Int }>) -> Proto<{ ... }, { x: Int, ... }> { p }
}
```

Result (*observed*): rejected with `type.return.mismatch`.

### PC-09. Why covariance in `S` would be a lie

- **Gate:** P, then B(reify)
- **Tests:** whether `Proto<Me, +S>` could be allowed. Function typing alone suggests it could,
  because `build` returns `S`.

**Desk result: it can't be allowed.** Take `T = Proto<M, {a, b}>` and `U = Proto<M, {a}>`.

1. `T`'s `extend` returns `Proto<M, exact {a, b, c}>`, and `U`'s returns `Proto<M, exact {a, c}>`.
2. Closed rows with extra entries aren't subtypes (`SURF-WIDTH-SUB`), so the route isn't
   covariant. The declaration is rejected.
3. Even with that check waived, the method body runs with the receiver's reified `S`. A value
   statically `exact {a, c}` would really have `b`, so `x is S` disagrees with the static type.

This recovers Fisher and Mitchell's restriction by another route. Their reason was the hole in
PC-12. Here the requirement is tracked separately in `Me`, so that hole is closed anyway, and the
reason is agreement between static and reified types. **Invariance protects reification.**

At B(reify), test that `Proto<M, S>` declared covariant is rejected at the declaration.

Result: desk only.

### PC-10. Mixin collision

- **Gate:** C, `dev check`
- **Tests:** the row solver's lacks constraint guards a mixin whose base already has the key.
- **Required:** rejected, naming `greet`.

```telos
type Late<T> = () -> T
data Proto<Me, S>(build: (Late<Me>) -> S)
class Mix {
  Self.withGreet<Me, **S>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> () -> String)
    -> Proto<Me, { greet: () -> String, **S }>
  {
    let built = |me: Late<Me>| { { **p.build.call(me), greet: layer.call(me) } }
    Proto(build: built)
  }
}
type Base = { greet: () -> Int }
class Demo {
  Self.bad(_ p: Proto<{ ... }, Base>, _ l: (Late<{ ... }>) -> () -> String) -> Unit {
    Mix.withGreet(p, l)
  }
}
```

Result (*observed*): rejected, but for the wrong reason. It gives the same row-inference errors as
PC-03 and doesn't name `greet`. Re-run after PC-19 is fixed.

A plain record of the same shape, `C.add({ x: 1, y: 2 })` against `{ x: Int, y: String, **R }`,
was rejected with `type.record.row_lacks_violation` (*observed*, and the shape of RR-04). It also
reported a spurious `type.record.row_inference_underconstrained` at the same span.

### PC-11. Concatenating two row variables

- **Gate:** C, `dev check`
- **Tests:** whether a generic `extend` over two abstract rows can be written with row variables.

```telos
type Late<T> = () -> T
data Proto<Me, S>(build: (Late<Me>) -> S)
class Protos {
  Self.extend<Me, **S, **P>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> { **P })
    -> Proto<Me, { **S, **P }> { ??? }
}
```

Result (*observed*): `syntax.message`, "record row tail or remainder must be the last entry in
record type". So generic `extend` needs a type operator, not row syntax. On protocols that means
`Merge` and `Without` ([15-proto-surfaces.md](15-proto-surfaces.md)). On records it is the gap
RR-P1 already names.

### PC-12. Width subtyping, then spread

- **Gate:** C, both modes
- **Tests:** the classic hole, on records, today. Widening hides `y`, and the spread then adds a
  `y` at another type.

```telos
class C {
  Self.widen(_ r: { x: Int, y: Int }) -> { x: Int, ... } { r }
  Self.add(_ r: { x: Int, ... }) -> { x: Int, y: String, ... } { { **r, y: "s" } }
}
System.print(C.add(C.widen({ x: 1, y: 2 })))
```

| Outcome | Meaning |
|---|---|
| Rejected at `add` | The rule exists, and the *observed* acceptance below is a bug. |
| Raises at runtime | A proven expression fails. Spreading an open row should be a static error. |
| Prints `y: "s"` | Overwrite, against `docs/spec/lang/product/recognized-products.md:477-478` ("never overwrite/last-write-wins"). |

Result (*observed*): `dev check` accepts it. Not run. **Independent of `proto`, this looks like a
live hole in the record rules.**

### PC-13. Recursive structural types

- **Gate:** C, `dev check`, one file each
- **Tests:** the shape of `bumped() -> Counter`, which the candidate uses in place of a `Self`
  type. See DC-05.

```telos
type L = { next: Option<L> }
type M = { next: Option<M> }
class P { Self.a(_ x: L) -> M { x } }
```

```telos
type Counter = { count: Int, bumped: () -> Counter }
class P {
  Self.make(_ n: Int) -> Counter { { count: n, bumped: || { P.make(n + 1) } } }
}
System.print(P.make(1).bumped.call().count)
```

Required: the first accepted, or a located diagnostic. The second prints `2`.

Result (*observed*): the first stops with `Check error: semantic update blocked:
SuppressedDependency`, with no source location. That is not a usable answer. The second stops with the same error. So recursive structural aliases
can't currently be checked at all.

### PC-14. Baselines

- **Gate:** C, both modes
- **Tests:** two facts the candidate leans on. A trait default reaches a witness through abstract
  `Self`, and a local thunk can be called directly as `me()`.
- **Required output:** `hello, rex`, then `42`.

```telos
trait Greeter {
  name -> String
  greet() -> String { "hello, " + self.name }
}
class Dog {
  _name: String
  init Self(name: String) { _name = name }
  name -> String = _name
}
impl Greeter for Dog {}
System.print(Dog(name: "rex").greet())
```

```telos
class P { Self.run(_ me: () -> Int) -> Int { me() + 1 } }
System.print(P.run(|| { 41 }))
```

Result (*observed*): both accepted by `dev check`. Not run.

### PC-15. Inference into layers

- **Gate:** C, `dev check`, one file each
- **Tests:** `extend(|me| ...)` should need no annotation, since `Me` is known and `P` comes from
  the body.
- **Required:** all accepted.

```telos
type Late<T> = () -> T
class C<Me> {
  ext<P>(_ layer: (Late<Me>) -> P) -> Int { 0 }
}
class D { Self.run(_ c: C<Int>) -> Int { c.ext(|me| { me() + 1 }) } }
```

```telos
type Late<T> = () -> T
data Proto<Me, S>(build: (Late<Me>) -> S)
type Needs = { name: () -> String, ... }
type GreetP = { greet: () -> String }
class D {
  Self.run() -> Proto<Needs, GreetP> {
    Proto(build: |me: Late<Needs>| { { greet: || { me().name.call() } } })
  }
}
```

Result (*observed*): the second form, with a `let` annotation in place of a return type, gave
`type.generic.underconstrained` and `type.generic.inference_conflict`. Binding the closure to a
`let` first is accepted, per PC-03's shape. The first file: not run.

### PC-16. Generic arguments in expressions

- **Gate:** C, `dev check`
- **Tests:** two side findings on explicit generic arguments. Record types fail to parse in an
  expression, though they work through an alias. A class-side call with explicit arguments, made
  from inside its own class, fails to resolve the class.
- **Required:** both accepted.

```telos
data Box<R, S>(value: S)
System.print(Box<{ x: Int }, { x: Int }>(value: { x: 1 }))
```

```telos
class P {
  Self.up<R, S>(_ x: S) -> R where S <: R { x }
  Self.a<R, S>(_ x: S) -> R where S <: R { P.up<R, S>(x) }
}
```

Result (*observed*): the first gives `syntax.unrecognized_token`, `expected ";" or newline`, found `,`.
An equivalent of the second, inside a closure, gives `type.annotation.unresolved`, "unresolved type".

### PC-17. Reification baseline

- **Gate:** C now, then B(reify)
- **Tests:** the handoff's unverified belief that `List<Int>` reification is already in the code.

```telos
let a = List<Int>()
System.print(a is List<Int>)
System.print(a is List<String>)
let d: Dynamic = a
System.print(d is List<String>)
```

Result (*observed*): **reification isn't in the code.** Both tests against `List<String>` give
`type-test.erased-specialization`, "the runtime value identifies its class, but its type-argument
specialization is erased here". At B(reify) the required output is `true`, `false`, `false`.

### PC-18. Intersection types

- **Gate:** C, `dev check`
- **Tests:** whether `Proto<R & R2, S>` could accumulate requirements, the rejected alternative to
  a declared `Me`.

```telos
class P { Self.f<A, B>(_ x: A) -> A & B { ??? } }
```

Result (*observed*): `syntax.unrecognized_token`, `expected ">"`, found `&`, on the equivalent in
type-argument position. No `Intersection` exists in `telos-ast`, `telos-semantic` or `telos-core`.
Yet `docs/spec/lang/typing/type/type.intersection.md` is normative, while
`docs/spec/lang/typing/generic-constraints.md:866` lists intersection types as excluded, and `TypeDescriptor`
has no variant. **The specs disagree.** The candidate avoids `&`, but this needs a decision either
way.

### PC-19. Row inference through a generic argument

- **Gate:** C, `dev check`
- **Tests:** whether a row variable is solved when it sits inside a type argument. Every row-polymorphic
  signature over `Proto<_, { **S }>` needs this.
- **Required:** accepted.

```telos
data Box<T>(value: T)
type XR = { x: Int }
class C {
  Self.direct<**S>(_ r: { **S }) -> { **S } { r }
  Self.nested<**S>(_ b: Box<{ **S }>) -> Box<{ **S }> { b }
  Self.a(_ r: XR) -> XR { C.direct(r) }
  Self.b(_ b: Box<XR>) -> Box<XR> { C.nested(b) }
}
```

Result (*observed*): `a` accepted. `b` rejected with `type.record.row_inference_underconstrained` and
`type.generic.inference_conflict`. The definitions raised no diagnostic.
