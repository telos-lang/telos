# Evidence: 07-rest-dispatch.md

Source spec: `docs/work/history/buildwork/probes/07-rest-dispatch.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| RD-01 | C, both modes | 07_RD-01_1 | 3 | type.override.incompatible | not-run (check failed) | — |
| RD-02 | C, both modes | 07_RD-02_1 | 3 | type.override.incompatible | not-run (check failed) | — |
| RD-03 | C, both modes | 07_RD-03_1 | 3 | type.override.incompatible | not-run (check failed) | — |
| RD-04 | C, both modes | 07_RD-04_1 | 0 | — | 5 | — |
| RD-05 | C, `dev check` | 07_RD-05_1 | 3 | impl.conformance.incomplete | not-run (check failed) | — |
| RD-06 | C, `dev run` | 07_RD-06_1 | 0 | — | 5 | — |
| RD-07 | C, `dev check` | 07_RD-07_1 | 0 | — | build-failed:3 | — |
| RD-08 | B(surfaces) | 07_RD-08_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| RD-09 | B(interception) | 07_RD-09_1 | 3 | type.annotation.unresolved, name.unresolved | not-run (check failed) | — |
| RD-01 | C, both modes | 07_RD-01_1_nw | 3 | type.override.incompatible, type.binding.initializer_mismatch | not-run (check failed) | — |
| RD-02 | C, both modes | 07_RD-02_1_nw | 3 | type.override.incompatible, type.call.argument_mismatch | not-run (check failed) | — |
| RD-03 | C, both modes | 07_RD-03_1_nw | 3 | type.override.incompatible, type.call.argument_mismatch | not-run (check failed) | — |
| RD-04 | C, both modes | 07_RD-04_1_nw | 0 | — | 0 | 42 ⏎ 3 |
| RD-06 | C, `dev run` | 07_RD-06_1_nw | 0 | — | 0 | false ⏎ true |
| RD-08 | B(surfaces) | 07_RD-08_1_nw | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| RD-09 | B(interception) | 07_RD-09_1_nw | 3 | type.annotation.unresolved, name.unresolved | not-run (check failed) | — |

## Analysis

**Status: the most serious prediction (rest-route unsoundness, RD-01) is refuted for this shape. The checker rejects the exact-over-rest override at declaration. Other gaps remain.**

- RD-01 (exact `f(_,_)` in child over rest `f(*xs)` in parent): **rejected at `Child`**, `type.override.incompatible`. The spec's "unsound today" prediction does not hold. The "rejected at Child" row of the outcome table applies, so a check exists that the spec authors did not find. Caveat: this is an override check, not the proposed `DSP-REST-OVERLAP`; it was not tested whether a rest-over-rest case with different arity escapes it.
- RD-02 (`route(*xs: String)` over `route(_ fixed: Int, **extra)`): rejected at `Child`, `type.override.incompatible`. Same outcome.
- RD-03 (`f(*xs: String)` over `f(_ x: Int, *r: String)`): rejected at `Child`, `type.override.incompatible`. Same outcome.
- RD-04 (baseline, safe direction): with `.new()` replaced by `()` (variant `07_RD-04_1_nw`), output is `42` then `3`, as predicted.
- RD-05 (`impl Adds for C {}` with rest `sum(*xs)` satisfying `sum(_ a, _ b)`): **rejected**, `impl.conformance.incomplete`. So trait conformance is exact, not resolved. Protocols vs traits disagreement is therefore real.
- RD-06 (`respondsTo` / `understands`): with `()` replacing `.new()`, `c.respondsTo(Symbol.new("sum(_,_)"))` gives `false` and `c.understands(...)` gives `true`. Matches the spec. (Original form failed on `.new()`; variant result is the one to use.)
- RD-07 (one rest method per base): **`dev check` passes (exit 0 in both the artifact check and `dev check`, which was run separately at ~1m41s), but compile fails** with `class.duplicate_rest_family` ("class 'C' already defines rest family 'f'", exit 3). So `check` accepts a program that the artifact build rejects. This is the reverse of the README's `dev run` caveat and is a gate inconsistency to record.
- RD-08 (`Fixed` protocol, `reflect` surface): parse error at `Fixed` (`protocol` syntax). B(surfaces), not reached.
- RD-09 (proxy with rest): `Proxy` unresolved; conformance trait reference unresolved. B(interception), not reached.

## Per-probe evidence

<!-- spec section RD-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-01. Exact child over rest parent
>
> - **Gate:** C, both modes
> - **Tests:** the example above.
> - **Required behavior:** rejected at `Child`.
> - **Prediction today:** accepted, then prints `child` into an `Int` binding.
>
> ```telos
> class Parent { f(*xs: Int) -> Int { xs.size } }
> class Child is Parent { f(_ a: Int, _ b: Int) -> String { "child" } }
> let p: Parent = Child.new()
> let r: Int = p.f(1, 2)
> System.print(r)
> ```
>
> | Outcome | Meaning |
> |---|---|
> | `dev check` passes, prints `child` | Unsound today. The buildwork guarantee needs DSP-REST-OVERLAP. |
> | `dev check` rejects at `Child` | A check exists that wasn't found. Find it, and test RD-02 and RD-03 against it. |
> | Rejected at the send | Typing takes another path. Re-examine `Understands`. |
>
> Result: not run.
>
</blockquote>

### RD-01 — Exact child over rest parent

- Gate: C, both modes; block `07_RD-01_1` (spec line 72).
- Source (`main.telos`):

```telos
class Parent { f(*xs: Int) -> Int { xs.size } }
class Child is Parent { f(_ a: Int, _ b: Int) -> String { "child" } }
let p: Parent = Child.new()
let r: Int = p.f(1, 2)
System.print(r)
```

- `telos check` exit 3 (4.1s).
- check stderr:

````text
error[type.override.incompatible]: override `f(_,_)` is incompatible with the inherited contract from `Parent`
   +-[<scratch>/pkg/07_RD-01_1/main.telos:2:25]
 2 | class Child is Parent { f(_ a: Int, _ b: Int) -> String { "child" } }
   :                         -------------------------------------------
   :                         `-- override `f(_,_)` is incompatible with the inherited contract from `Parent`
   `----
````


<!-- spec section RD-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-02. Partial overlap on parameter types
>
> - **Gate:** C, both modes
> - **Tests:** an argument of the wrong type reaching a typed parameter.
> - **Required behavior:** rejected at `Child`.
>
> ```telos
> class Parent { route(*xs: String) -> Int { xs.size } }
> class Child is Parent { route(_ fixed: Int, **extra: Dynamic) -> Int { fixed + 1 } }
> let p: Parent = Child.new()
> System.print(p.route("a"))
> ```
>
> Result: not run.
>
</blockquote>

### RD-02 — Partial overlap on parameter types

- Gate: C, both modes; block `07_RD-02_1` (spec line 94).
- Source (`main.telos`):

```telos
class Parent { route(*xs: String) -> Int { xs.size } }
class Child is Parent { route(_ fixed: Int, **extra: Dynamic) -> Int { fixed + 1 } }
let p: Parent = Child.new()
System.print(p.route("a"))
```

- `telos check` exit 3 (4.3s).
- check stderr:

````text
error[type.override.incompatible]: override `route(_)` is incompatible with the inherited contract from `Parent`
   +-[<scratch>/pkg/07_RD-02_1/main.telos:2:25]
 2 | class Child is Parent { route(_ fixed: Int, **extra: Dynamic) -> Int { fix...
   :                         -----------------------------------------------------
   :                         `-- override `route(_)` is incompatible with the inherited contract from `Parent`
   `----
````


<!-- spec section RD-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-03. Rest over rest
>
> - **Gate:** C, both modes
> - **Tests:** two rest entries whose acceptance sets overlap.
> - **Required behavior:** rejected at `Child`.
>
> ```telos
> class Parent { f(*xs: String) -> Int { xs.size } }
> class Child is Parent { f(_ x: Int, *r: String) -> Int { x + r.size } }
> let p: Parent = Child.new()
> System.print(p.f("a", "b"))
> ```
>
> Result: not run.
>
</blockquote>

### RD-03 — Rest over rest

- Gate: C, both modes; block `07_RD-03_1` (spec line 109).
- Source (`main.telos`):

```telos
class Parent { f(*xs: String) -> Int { xs.size } }
class Child is Parent { f(_ x: Int, *r: String) -> Int { x + r.size } }
let p: Parent = Child.new()
System.print(p.f("a", "b"))
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.override.incompatible]: override `f(_)` is incompatible with the inherited contract from `Parent`
   +-[<scratch>/pkg/07_RD-03_1/main.telos:2:25]
 2 | class Child is Parent { f(_ x: Int, *r: String) -> Int { x + r.size } }
   :                         ---------------------------------------------
   :                         `-- override `f(_)` is incompatible with the inherited contract from `Parent`
   `----
````


<!-- spec section RD-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-04. Safe direction, as a baseline
>
> - **Gate:** C, both modes
> - **Tests:** an inherited exact beats a child's rest, and typing agrees.
> - **Prediction:** prints `42` and `3`, matching the rule and `rest/rest_lanes.telos:28-35`.
>
> ```telos
> class Parent { choose(_ a: Int, _ b: Int) -> Int { 42 } }
> class Child is Parent { choose(*xs: Int) -> Int { xs.size } }
> let c = Child.new()
> System.print(c.choose(1, 2))
> System.print(c.choose(1, 2, 3))
> ```
>
> Result: not run.
>
</blockquote>

### RD-04 — Safe direction, as a baseline

- Gate: C, both modes; block `07_RD-04_1` (spec line 124).
- Source (`main.telos`):

```telos
class Parent { choose(_ a: Int, _ b: Int) -> Int { 42 } }
class Child is Parent { choose(*xs: Int) -> Int { xs.size } }
let c = Child.new()
System.print(c.choose(1, 2))
System.print(c.choose(1, 2, 3))
```

- `telos check` exit 0 (3.3s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 5 (3.1s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7593v1)>, rendered: "<class Child> does not understand 'new()'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


<!-- spec section RD-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-05. Trait requirement satisfied by rest
>
> - **Gate:** C, `dev check`
> - **Tests:** whether conformance uses exact or resolved lookup.
>
> ```telos
> trait Adds { sum(_ a: Int, _ b: Int) -> Int }
> class C { sum(*xs: Int) -> Int { xs.size } }
> impl Adds for C {}
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Rejected | Conformance is exact. Protocols must then decide whether to agree with traits or with sends. |
> | Accepted | Resolved lookup already exists for conformance. Reuse it. |
>
> Result: not run.
>
</blockquote>

### RD-05 — Trait requirement satisfied by rest

- Gate: C, `dev check`; block `07_RD-05_1` (spec line 139).
- Source (`main.telos`):

```telos
trait Adds { sum(_ a: Int, _ b: Int) -> Int }
class C { sum(*xs: Int) -> Int { xs.size } }
impl Adds for C {}
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[impl.conformance.incomplete]: conformance for `Adds` does not satisfy all requirements
   +-[<scratch>/pkg/07_RD-05_1/main.telos:3:1]
 3 | impl Adds for C {}
   : ------------------
   : `-- requirement `sum(_,_)`: inherent selector conflicts with requirement: selector, dispatch side, or parameter count differs
   `----
````


<!-- spec section RD-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-06. `respondsTo` and `understands`
>
> - **Gate:** C, `dev run`
> - **Tests:** whether runtime queries split as `Responds` and `Understands` do.
> - **Spec prediction:** `false`, `true`.
>
> ```telos
> class C { sum(*xs: Int) -> Int { xs.size } }
> let c = C.new()
> System.print(c.respondsTo(Symbol.new("sum(_,_)")))
> System.print(c.understands(Symbol.new("sum(_,_)")))
> ```
>
> Result: not run.
>
</blockquote>

### RD-06 — `respondsTo` and `understands`

- Gate: C, `dev run`; block `07_RD-06_1` (spec line 158).
- Source (`main.telos`):

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
let c = C.new()
System.print(c.respondsTo(Symbol.new("sum(_,_)")))
System.print(c.understands(Symbol.new("sum(_,_)")))
```

- `telos check` exit 0 (3.3s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 5 (3.1s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7587v1)>, rendered: "<class C> does not understand 'new()'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


<!-- spec section RD-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-07. One rest method per base
>
> - **Gate:** C, `dev check`
> - **Tests:** whether two lanes can coexist under one base, which decides the row key's
>   shape. The VM's `get_rest_method(base)` suggests at most one per class.
>
> ```telos
> class C {
>   f(*xs: Int) -> Int { xs.size }
>   f(**ks: Int) -> Int { ks.size }
> }
> ```
>
> Result: not run.
>
</blockquote>

### RD-07 — One rest method per base

- Gate: C, `dev check`; block `07_RD-07_1` (spec line 173).
- Source (`main.telos`):

```telos
class C {
  f(*xs: Int) -> Int { xs.size }
  f(**ks: Int) -> Int { ks.size }
}
```

- `telos check` exit 0 (3.4s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 3.

<!-- spec section RD-08 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-08. Rest entries in a surface
>
> - **Gate:** B(surfaces)
> - **Tests:** what `Lookup`, `Resolve` and reflection report, and whether `<:` follows
>   `Resolve`.
>
> ```telos
> class C { sum(*xs: Int) -> Int { xs.size } }
> protocol Fixed { sum(_ a: Int, _ b: Int) -> Int }
> System.print(C.new() is Fixed)
> System.print(TypeDescriptor.reflect<C>().surface(viewedFrom: here))
> ```
>
> Result: not run.
>
</blockquote>

### RD-08 — Rest entries in a surface

- Gate: B(surfaces); block `07_RD-08_1` (spec line 188).
- Source (`main.telos`):

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
protocol Fixed { sum(_ a: Int, _ b: Int) -> Int }
System.print(C.new() is Fixed)
System.print(TypeDescriptor.reflect<C>().surface(viewedFrom: here))
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Fixed`
    expected: ";", newline
  context: source: <scratch>/pkg/07_RD-08_1/main.telos
````


<!-- spec section RD-09 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RD-09. Rest entries through a proxy and `forward`
>
> - **Gate:** B(interception)
> - **Tests:** `INT-STUB-PER-ROUTE` for rest entries. Its text covers monomorphic and
>   generic stubs but not rest-capable ones. `forward` likewise has no rest rule.
>
> ```telos
> class C { sum(*xs: Int) -> Int { xs.size } }
> data Pass()
> impl<S> Interceptor<S> for Pass {
>   around<K>(_ inv: Invocation<S, K>) -> K::Result where K |= Intercepted<S> { inv.proceed() }
> }
> System.print(Proxy.of(C.new(), via: Pass()).sum(1, 2, 3))
> ```
>
> Result: not run.
>
</blockquote>

### RD-09 — Rest entries through a proxy and `forward`

- Gate: B(interception); block `07_RD-09_1` (spec line 203).
- Source (`main.telos`):

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
data Pass()
impl<S> Interceptor<S> for Pass {
  around<K>(_ inv: Invocation<S, K>) -> K::Result where K |= Intercepted<S> { inv.proceed() }
}
System.print(Proxy.of(C.new(), via: Pass()).sum(1, 2, 3))
```

- `telos check` exit 3 (3.5s).
- check stderr:

````text
error[type.annotation.unresolved]: conformance trait reference could not be resolved
   +-[<scratch>/pkg/07_RD-09_1/main.telos:3:9]
 3 | impl<S> Interceptor<S> for Pass {
   :         --------------
   :         `-- conformance trait reference could not be resolved
   `----
error[name.unresolved]: unresolved name `Proxy`
   +-[<scratch>/pkg/07_RD-09_1/main.telos:6:14]
 6 | System.print(Proxy.of(C.new(), via: Pass()).sum(1, 2, 3))
   :              -----
   :              `-- unresolved name `Proxy`
   `----
````


### RD-01 — Exact child over rest parent [variant: .new() replaced by ()]

- Gate: C, both modes; block `07_RD-01_1_nw` (spec line 72).
- Source (`main.telos`):

```telos
class Parent { f(*xs: Int) -> Int { xs.size } }
class Child is Parent { f(_ a: Int, _ b: Int) -> String { "child" } }
let p: Parent = Child()
let r: Int = p.f(1, 2)
System.print(r)
```

- `telos check` exit 3 (5.0s).
- check stderr:

````text
error[type.override.incompatible]: override `f(_,_)` is incompatible with the inherited contract from `Parent`
   +-[<scratch>/pkg/07_RD-01_1_nw/main.telos:2:25]
 2 | class Child is Parent { f(_ a: Int, _ b: Int) -> String { "child" } }
   :                         -------------------------------------------
   :                         `-- override `f(_,_)` is incompatible with the inherited contract from `Parent`
   `----
error[type.binding.initializer_mismatch]: initializer conflicts with declared type
   +-[<scratch>/pkg/07_RD-01_1_nw/main.telos:4:8]
 4 | let r: Int = p.f(1, 2)
   :        ---
   :        `-- declared type
   :              ---------
   :              `-- inferred type
   `----
  types:
    required   Int
    proven     String
  because:
    initializer has type `String`, while the declaration requires `Int`
  guidance:
    supply a value assignable to `Int`
    the annotation can be changed to `String`
````


### RD-02 — Partial overlap on parameter types [variant: .new() replaced by ()]

- Gate: C, both modes; block `07_RD-02_1_nw` (spec line 94).
- Source (`main.telos`):

```telos
class Parent { route(*xs: String) -> Int { xs.size } }
class Child is Parent { route(_ fixed: Int, **extra: Dynamic) -> Int { fixed + 1 } }
let p: Parent = Child()
System.print(p.route("a"))
```

- `telos check` exit 3 (3.9s).
- check stderr:

````text
error[type.override.incompatible]: override `route(_)` is incompatible with the inherited contract from `Parent`
   +-[<scratch>/pkg/07_RD-02_1_nw/main.telos:2:25]
 2 | class Child is Parent { route(_ fixed: Int, **extra: Dynamic) -> Int { fix...
   :                         -----------------------------------------------------
   :                         `-- override `route(_)` is incompatible with the inherited contract from `Parent`
   `----
error[type.call.argument_mismatch]: argument conflicts with parameter type
   +-[<scratch>/pkg/07_RD-02_1_nw/main.telos:4:22]
 4 | System.print(p.route("a"))
   :                      ---
   :                      `-- argument at position 1 does not match expected parameter type `fixed`
   `----
````


### RD-03 — Rest over rest [variant: .new() replaced by ()]

- Gate: C, both modes; block `07_RD-03_1_nw` (spec line 109).
- Source (`main.telos`):

```telos
class Parent { f(*xs: String) -> Int { xs.size } }
class Child is Parent { f(_ x: Int, *r: String) -> Int { x + r.size } }
let p: Parent = Child()
System.print(p.f("a", "b"))
```

- `telos check` exit 3 (4.5s).
- check stderr:

````text
error[type.override.incompatible]: override `f(_)` is incompatible with the inherited contract from `Parent`
   +-[<scratch>/pkg/07_RD-03_1_nw/main.telos:2:25]
 2 | class Child is Parent { f(_ x: Int, *r: String) -> Int { x + r.size } }
   :                         ---------------------------------------------
   :                         `-- override `f(_)` is incompatible with the inherited contract from `Parent`
   `----
error[type.call.argument_mismatch]: argument conflicts with parameter type
   +-[<scratch>/pkg/07_RD-03_1_nw/main.telos:4:18]
 4 | System.print(p.f("a", "b"))
   :                  ---
   :                  `-- argument at position 1 does not match expected parameter type `x`
   `----
````


### RD-04 — Safe direction, as a baseline [variant: .new() replaced by ()]

- Gate: C, both modes; block `07_RD-04_1_nw` (spec line 124).
- Source (`main.telos`):

```telos
class Parent { choose(_ a: Int, _ b: Int) -> Int { 42 } }
class Child is Parent { choose(*xs: Int) -> Int { xs.size } }
let c = Child()
System.print(c.choose(1, 2))
System.print(c.choose(1, 2, 3))
```

- `telos check` exit 0 (4.8s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 0 (4.2s).
- run stdout:

````text
42
3
````


### RD-06 — `respondsTo` and `understands` [variant: .new() replaced by ()]

- Gate: C, `dev run`; block `07_RD-06_1_nw` (spec line 158).
- Source (`main.telos`):

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
let c = C()
System.print(c.respondsTo(Symbol("sum(_,_)")))
System.print(c.understands(Symbol("sum(_,_)")))
```

- `telos check` exit 0 (4.2s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 0 (4.0s).
- run stdout:

````text
false
true
````


### RD-08 — Rest entries in a surface [variant: .new() replaced by ()]

- Gate: B(surfaces); block `07_RD-08_1_nw` (spec line 188).
- Source (`main.telos`):

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
protocol Fixed { sum(_ a: Int, _ b: Int) -> Int }
System.print(C() is Fixed)
System.print(TypeDescriptor.reflect<C>().surface(viewedFrom: here))
```

- `telos check` exit 3 (4.2s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Fixed`
    expected: ";", newline
  context: source: <scratch>/pkg/07_RD-08_1_nw/main.telos
````


### RD-09 — Rest entries through a proxy and `forward` [variant: .new() replaced by ()]

- Gate: B(interception); block `07_RD-09_1_nw` (spec line 203).
- Source (`main.telos`):

```telos
class C { sum(*xs: Int) -> Int { xs.size } }
data Pass()
impl<S> Interceptor<S> for Pass {
  around<K>(_ inv: Invocation<S, K>) -> K::Result where K |= Intercepted<S> { inv.proceed() }
}
System.print(Proxy.of(C(), via: Pass()).sum(1, 2, 3))
```

- `telos check` exit 3 (4.7s).
- check stderr:

````text
error[type.annotation.unresolved]: conformance trait reference could not be resolved
   +-[<scratch>/pkg/07_RD-09_1_nw/main.telos:3:9]
 3 | impl<S> Interceptor<S> for Pass {
   :         --------------
   :         `-- conformance trait reference could not be resolved
   `----
error[name.unresolved]: unresolved name `Proxy`
   +-[<scratch>/pkg/07_RD-09_1_nw/main.telos:6:14]
 6 | System.print(Proxy.of(C(), via: Pass()).sum(1, 2, 3))
   :              -----
   :              `-- unresolved name `Proxy`
   `----
````


