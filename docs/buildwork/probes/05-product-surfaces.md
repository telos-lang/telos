# 05. Surfaces of products

What is `T::Surface` for Tuple, Record and Pack? Is it sound under width subtyping?

## Insight

**Surfaces are undefined for products.** The table at `surfaces.md:126-135` has no
row for Tuple, Record, Pack, callable types, unions, intersections, `Any`, `Never` or
singletons. Tuple, Pack and Record are `intrinsic data`, so the `data` row seems to
apply: "component getters". But positional entries have no selector, and a
variadic declaration has no named components.

**Label access can't stay where it is.** It is currently a `doesNotUnderstand`
override (`packages/universe/src/collections/tuple.telos:190-199`).
`typed-dispatch.md:130-131` says dNU overrides add nothing to `Surface`, and
`DSP-UNPROVEN-REJECTED` then makes `t.x` a compile error for a statically typed
tuple. `DNU-GENERIC-FORM` (`typed-dispatch.md:141-143`) migrates the override's
signature but doesn't solve this.

**Labels collide with library members.** Labels are arbitrary symbols, and rows
need unique keys. `(first: "s")` has a label `first` and a library method `first`
(`tuple.telos:61`). Current dispatch makes the method win, so `t.first` should give
`Some("s")`. `(size: "s").size` should give the arity.

**A law is missing, and it picks the winner.** Width subtyping is sound only if:

> **SURF-SUB-MONOTONE (proposed).** `T <: U ⟹ T::Surface <: U::Surface`.

Otherwise `let u: U = t; u.m()` is typed by `U`'s route and dispatched by `T`'s.
`surfaces.md` doesn't state it. Test it on `(first: String) <: (**: ...)`:

| Rule | `T::Surface` has | `U::Surface` has | Monotone? |
|---|---|---|---|
| Label wins | `first -> String` | `first -> Option<_>` (library) | **no: unsound** |
| Library wins | `first -> Option<_>` | `first -> Option<_>` | yes |
| Label is a formation error | n/a | n/a | yes, but `**rest` captures arbitrary caller labels, so Pack can't adopt it |

**Candidate (undecided):** library wins on Tuple and Record, as dispatch does today
(P1), with a lint at the colliding label and a typed projection that always reaches
a label. Pack exposes no label getters, since its labels come from callers.

**There is no typed projection at all.** `[_ key: Dynamic] -> Dynamic`
(`tuple.telos:129`), `get`, `rawSlice` and the Pack views all return `Dynamic`.
"One selector has one signature" means `[_]` can vary with a literal index only as a
generic route over a singleton key, which isn't specified. So typed access to a
positional entry goes through `Dynamic` today.

**`exact protocol` may have no ordinary inhabitants.** `exact protocol Pair`
(`surfaces.md:76`) needs a subject with no entries beyond `first` and `second`. A
class surface includes "instance methods through the hierarchy", so `Object`'s members
count. No rule excludes universal or sacred entries from exactness. Only a capability
proxy might qualify. `SURF-PICK-EXACT-CLOSED` depends on equality with exact protocols.
This also feeds the `Any`/`Value`/`Object` redesign.

## Probes

### PS-01. Label collision on Tuple

- **Gate:** C, `dev run`
- **Tests:** the current winner.
- **Prediction from source:** `plain`, `Some(label)`, `3`, `label`.

```telos
let t = (first: "label", size: "label2", x: "plain")
System.print(t.x)
System.print(t.first)
System.print(t.size)
System.print(t[#first])
```

Result: not run.

### PS-02. Label collision on Record

- **Gate:** C, `dev run`
- **Tests:** the same on Record, which has no dNU in
  `packages/universe/src/collections/record.telos`. How `r.x` dispatches wasn't
  established by reading.
- **Prediction:** unknown.

```telos
let r = {size: "label", hash: "h", x: "plain"}
System.print(r.x)
System.print(r.size)
System.print(r.hash)
```

Result: not run.

### PS-03. Is label access statically typed?

- **Gate:** C, `dev check`
- **Tests:** whether a wrong label type is caught.
- **Prediction:** rejected if typed, accepted if it flows through `Dynamic`.

```telos
class P { Self.a() -> Int { (x: "s").x } }
```

```telos
class P { Self.a() -> Int { {x: "s"}.x } }
```

Result: not run.

### PS-04. Unknown label

- **Gate:** C, both `dev check` and `dev run`
- **Tests:** `DSP-UNPROVEN-REJECTED` on products.
- **Spec prediction:** compile error under buildwork. Today it may be a runtime miss.

```telos
System.print((x: 1).y)
```

Result: not run.

### PS-05. Index typing

- **Gate:** C, `dev check`
- **Tests:** whether a wrong index type escapes the checker. This measures the size
  of the unchecked path.
- **Prediction from source:** accepted, since `[_]` returns `Dynamic`.

```telos
class P { Self.a() -> Int { (1, "a")[1] } }
```

Result: not run.

### PS-06. Open tuple access

- **Gate:** C, `dev check`
- **Tests:** a fixed label is available on an open type, and an unknown one isn't.
- **Spec prediction:** the first accepted, the second rejected.

```telos
class P { Self.a(_ t: (x: Int, **: String)) -> Int { t.x } }
```

```telos
class P { Self.b(_ t: (x: Int, **: String)) -> String { t.y } }
```

Result: not run.

### PS-07. Monotonicity at runtime

- **Gate:** C, `dev run`
- **Tests:** the same selector gives the same answer through a widened static type.
- **Prediction:** `Some(s)` twice under library wins.

```telos
class P { Self.f(_ u: (**: ...)) -> Dynamic { u.first } }
let t = (first: "s")
System.print(t.first)
System.print(P.f(t))
```

Result: not run.

### PS-08. Pack labels from callers

- **Gate:** C, `dev run`
- **Tests:** that a caller's labels can collide with Pack members, so labels can't
  be reserved on Pack.
- **Prediction:** prints the arity `1`, not `label`.

```telos
class C { lab(**xs: Dynamic) -> Dynamic { xs.size } }
System.print(C.new().lab(size: "label"))
```

Result: not run.

### PS-09. Surface table for products

- **Gate:** B(surfaces)
- **Tests:** a defined answer for every structural form, once a rule exists.
  `SURF-REIFIED-AGREES` then requires the runtime query to match.

| Subject | Must include | Tail | Result |
|---|---|---|---|
| `(x: Int)` | `x -> Int` plus library | closed | not run |
| `(Int, String)` | library only, plus whatever positional access is chosen | closed | not run |
| `(x: Int, **: String)` | `x -> Int` plus library | open | not run |
| `Pack<x: Int>` | library only | closed | not run |
| `{x: Int}` | `x -> Int` plus library | closed | not run |
| `{x?: Int}` | `x? -> Int` plus library | closed | not run |
| `{"a b": Int}` | library only, since String keys have no getter | closed | not run |
| `{x: Int, ...}` | `x -> Int` plus library | open | not run |
| `Int \| String` | the entries both have | to decide | not run |
| `Never` | to decide: `Never <: P` for every `P` | to decide | not run |
| `Any` | universal entries only | open | not run |

### PS-10. Protocol tests against products

- **Gate:** B(surfaces)
- **Tests:** `REIFY-TYPETEST` on structural subjects, and the collision rule.
- **Prediction under library wins:** `true`, `true`, `true`, `false`, `false`.

```telos
data P(x: Int)
protocol HasX { x -> Int }
protocol FirstString { first -> String }
System.print((x: 1) is HasX)
System.print({x: 1} is HasX)
System.print(P(x: 1) is HasX)
System.print(Pack(x: 1) is HasX)
System.print((first: "s") is FirstString)
```

Result: not run.

### PS-11. Who inhabits an exact protocol?

- **Gate:** B(surfaces)
- **Tests:** whether anything but a capability proxy satisfies `exact protocol`.

```telos
exact protocol Pair { first -> Int; second -> Int }
data D(first: Int, second: Int)
System.print(D(first: 1, second: 2) is Pair)
```

| Outcome | Meaning |
|---|---|
| `true` | Universal entries are excluded from exactness. Write down that rule, and specify which entries. |
| `false` | `exact protocol` is proxy-only. Either accept that and say so, or add the rule. |

Result: not run.

### PS-12. Monotonicity as a property

- **Gate:** B(surfaces), Rust test
- **Tests:** SURF-SUB-MONOTONE over the shape domain of LS-05, plus a sample of
  class and `data` pairs.
- **Failure means:** a route exists in `U` that `T`'s dispatch can violate.

Result: not run.
