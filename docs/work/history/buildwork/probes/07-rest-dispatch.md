# 07. Rest entries and dispatch soundness

Can a proven send reach a rest-related route of the wrong type?

## Insight

**Probably yes. This is the most serious finding in the set, because it would defeat
"a proven send performs no runtime checks".**

Two rules combine:

1. Dispatch does exact lookup across the whole hierarchy first, then takes the nearest
   compatible rest-capable method (`docs/spec/lang/dispatch/README.md:192-214`,
   `telos-core/src/vm/dispatch.rs:367-383`).
2. `DSP-OVERRIDE-VARIANCE` applies when "the selector is identical"
   (`typed-dispatch.md:22-30`). The checker compares entries with matching parameter
   counts, labels and rest modes (`telos-semantic/src/checker/declaration.rs:97-102`).

An exact `f(_,_)` and a rest `f(*)` have different selectors, so nothing relates them,
though both accept the shape `f(_,_)`:

```text
Parent: f(*xs: Int) -> Int
Child:  f(_ a: Int, _ b: Int) -> String

let p: Parent = Child.new()
p.f(1, 2)
```

Static typing takes `Parent`'s route at that shape, returning `Int`. Dispatch finds
`Child`'s exact method, returning `String`. No check exists on a proven send.

The fixture `rest/rest_inherited_nonaccepting_fallback.telos` shows the partial overlap
is legal shape-wise: a parent's `route(*items)` with a child's
`route(_ fixed: Int, **extra)`.

**Rest entries have no row key.** `Selector` (`selectors.md:24-38`) has only positional
and labeled slots. `SurfaceEntry.selector: Selector` can't name `sum(*)`. The VM keys
rest methods by base name (`class.get_rest_method(base)`,
`telos-core/src/vm/dispatch.rs:376`) and has "legacy rest-family markers such as
`name(fixed,**)`", which "are not exact source selectors"
(`telos-common/src/selector.rs:700-702`). The `sum(*)` in `surfaces.md:51` isn't a value
of any declared type.

**`Understands` and `<:` disagree.** Send typing accepts `x.sum(1, 2)` through
`Understands` (`surfaces.md:305`). `SURF-WIDTH-SUB` requires required entries to be
"present" (`surfaces.md:173`), which reads as exact. So a value can answer a send and
fail the protocol that describes that send.

## Candidate resolution (undecided)

> **DSP-REST-OVERLAP.** For a descendant entry `D` and an ancestor entry `E`, if some
> shape is accepted by both and dispatch would select `D` for it, then `D`'s route at
> that shape must be a subtype of `E`'s route at that shape.

This is decidable, since rest shapes are a fixed prefix plus a lane. It covers exact
over rest, and rest over rest with partial overlap. A row then needs a second key form
for rest-capable entries, keyed by base, fixed prefix and lane.

`SURF-WIDTH-SUB` should use `Resolve` rather than exact lookup, so that `Understands`
and `<:` agree. That follows the principle that static typing mirrors dispatch.

## Probes

### RD-01. Exact child over rest parent

- **Gate:** C, both modes
- **Tests:** the example above.
- **Required behavior:** rejected at `Child`.
- **Prediction today:** accepted, then prints `child` into an `Int` binding.

```telos
class Parent { f(*xs: Int) -> Int { xs.size } }
class Child is Parent { f(_ a: Int, _ b: Int) -> String { "child" } }
let p: Parent = Child.new()
let r: Int = p.f(1, 2)
System.print(r)
```

| Outcome | Meaning |
|---|---|
| `dev check` passes, prints `child` | Unsound today. The buildwork guarantee needs DSP-REST-OVERLAP. |
| `dev check` rejects at `Child` | A check exists that wasn't found. Find it, and test RD-02 and RD-03 against it. |
| Rejected at the send | Typing takes another path. Re-examine `Understands`. |

Result: not run.

### RD-02. Partial overlap on parameter types

- **Gate:** C, both modes
- **Tests:** an argument of the wrong type reaching a typed parameter.
- **Required behavior:** rejected at `Child`.

```telos
class Parent { route(*xs: String) -> Int { xs.size } }
class Child is Parent { route(_ fixed: Int, **extra: Dynamic) -> Int { fixed + 1 } }
let p: Parent = Child.new()
System.print(p.route("a"))
```

Result: not run.

### RD-03. Rest over rest

- **Gate:** C, both modes
- **Tests:** two rest entries whose acceptance sets overlap.
- **Required behavior:** rejected at `Child`.

```telos
class Parent { f(*xs: String) -> Int { xs.size } }
class Child is Parent { f(_ x: Int, *r: String) -> Int { x + r.size } }
let p: Parent = Child.new()
System.print(p.f("a", "b"))
```

Result: not run.

### RD-04. Safe direction, as a baseline

- **Gate:** C, both modes
- **Tests:** an inherited exact beats a child's rest, and typing agrees.
- **Prediction:** prints `42` and `3`, matching the rule and `rest/rest_lanes.telos:28-35`.

```telos
class Parent { choose(_ a: Int, _ b: Int) -> Int { 42 } }
class Child is Parent { choose(*xs: Int) -> Int { xs.size } }
let c = Child.new()
System.print(c.choose(1, 2))
System.print(c.choose(1, 2, 3))
```

Result: not run.

### RD-05. Trait requirement satisfied by rest

- **Gate:** C, `dev check`
- **Tests:** whether conformance uses exact or resolved lookup.

```telos
trait Adds { sum(_ a: Int, _ b: Int) -> Int }
class C { sum(*xs: Int) -> Int { xs.size } }
impl Adds for C {}
```

| Outcome | Meaning |
|---|---|
| Rejected | Conformance is exact. Protocols must then decide whether to agree with traits or with sends. |
| Accepted | Resolved lookup already exists for conformance. Reuse it. |

Result: not run.

### RD-06. `respondsTo` and `understands`

- **Gate:** C, `dev run`
- **Tests:** whether runtime queries split as `Responds` and `Understands` do.
- **Spec prediction:** `false`, `true`.

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
let c = C.new()
System.print(c.respondsTo(Symbol.new("sum(_,_)")))
System.print(c.understands(Symbol.new("sum(_,_)")))
```

Result: not run.

### RD-07. One rest method per base

- **Gate:** C, `dev check`
- **Tests:** whether two lanes can coexist under one base, which decides the row key's
  shape. The VM's `get_rest_method(base)` suggests at most one per class.

```telos
class C {
  f(*xs: Int) -> Int { xs.size }
  f(**ks: Int) -> Int { ks.size }
}
```

Result: not run.

### RD-08. Rest entries in a surface

- **Gate:** B(surfaces)
- **Tests:** what `Lookup`, `Resolve` and reflection report, and whether `<:` follows
  `Resolve`.

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
protocol Fixed { sum(_ a: Int, _ b: Int) -> Int }
System.print(C.new() is Fixed)
System.print(TypeDescriptor.reflect<C>().surface(viewedFrom: here))
```

Result: not run.

### RD-09. Rest entries through a proxy and `forward`

- **Gate:** B(interception)
- **Tests:** `INT-STUB-PER-ROUTE` for rest entries. Its text covers monomorphic and
  generic stubs but not rest-capable ones. `forward` likewise has no rest rule.

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
data Pass()
impl<S> Intercept<S> for Pass {
  intercept<K>(around invocation: Invocation<S, K>) -> K::Result where K |= Intercepted<S> { inv.proceed() }
}
System.print(Proxy(of: C.new(), via: Pass()).sum(1, 2, 3))
```

Result: not run.
