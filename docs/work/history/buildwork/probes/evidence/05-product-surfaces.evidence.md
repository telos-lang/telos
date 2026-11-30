# Evidence: 05-product-surfaces.md

Source spec: `docs/work/history/buildwork/probes/05-product-surfaces.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| PS-01 | C, `dev run` | 05_PS-01_1 | 0 | — | 0 | plain ⏎ Some(label) ⏎ 3 ⏎ label |
| PS-02 | C, `dev run` | 05_PS-02_1 | 0 | — | 5 | — |
| PS-03 | C, `dev check` | 05_PS-03_1 | 0 | — | 0 | — |
| PS-03 | C, `dev check` | 05_PS-03_2 | 0 | — | 0 | — |
| PS-04 | C, both `dev check` and `dev run` | 05_PS-04_1 | 0 | — | 5 | — |
| PS-05 | C, `dev check` | 05_PS-05_1 | 0 | — | 0 | — |
| PS-06 | C, `dev check` | 05_PS-06_1 | 0 | — | 0 | — |
| PS-06 | C, `dev check` | 05_PS-06_2 | 0 | — | 0 | — |
| PS-07 | C, `dev run` | 05_PS-07_1 | 0 | — | 0 | Some(s) ⏎ Some(s) |
| PS-08 | C, `dev run` | 05_PS-08_1 | 0 | — | 5 | — |
| PS-10 | B(surfaces) | 05_PS-10_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PS-11 | B(surfaces) | 05_PS-11_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PS-08 | C, `dev run` | 05_PS-08_1_nw | 0 | — | 0 | 1 |

## Analysis

_Analysis pending._

## Per-probe evidence

<!-- spec section PS-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-01. Label collision on Tuple
>
> - **Gate:** C, `dev run`
> - **Tests:** the current winner.
> - **Prediction from source:** `plain`, `Some(label)`, `3`, `label`.
>
> ```telos
> let t = (first: "label", size: "label2", x: "plain")
> System.print(t.x)
> System.print(t.first)
> System.print(t.size)
> System.print(t[#first])
> ```
>
> Result: not run.
>
</blockquote>

### PS-01 — Label collision on Tuple

- Gate: C, `dev run`; block `05_PS-01_1` (spec line 63).
- Source (`main.telos`):

```telos
let t = (first: "label", size: "label2", x: "plain")
System.print(t.x)
System.print(t.first)
System.print(t.size)
System.print(t[#first])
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

- `telos compile` exit 0.
- `telos run` exit 0 (3.4s).
- run stdout:

````text
plain
Some(label)
3
label
````


<!-- spec section PS-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-02. Label collision on Record
>
> - **Gate:** C, `dev run`
> - **Tests:** the same on Record, which has no dNU in
>   `packages/universe/src/collections/record.telos`. How `r.x` dispatches wasn't
>   established by reading.
> - **Prediction:** unknown.
>
> ```telos
> let r = {size: "label", hash: "h", x: "plain"}
> System.print(r.x)
> System.print(r.size)
> System.print(r.hash)
> ```
>
> Result: not run.
>
</blockquote>

### PS-02 — Label collision on Record

- Gate: C, `dev run`; block `05_PS-02_1` (spec line 81).
- Source (`main.telos`):

```telos
let r = {size: "label", hash: "h", x: "plain"}
System.print(r.x)
System.print(r.size)
System.print(r.hash)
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
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7581v1)>, rendered: "<record> does not understand 'x'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


<!-- spec section PS-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-03. Is label access statically typed?
>
> - **Gate:** C, `dev check`
> - **Tests:** whether a wrong label type is caught.
> - **Prediction:** rejected if typed, accepted if it flows through `Dynamic`.
>
> ```telos
> class P { Self.a() -> Int { (x: "s").x } }
> ```
>
> ```telos
> class P { Self.a() -> Int { {x: "s"}.x } }
> ```
>
> Result: not run.
>
</blockquote>

### PS-03 — Is label access statically typed?

- Gate: C, `dev check`; block `05_PS-03_1` (spec line 96).
- Source (`main.telos`):

```telos
class P { Self.a() -> Int { (x: "s").x } }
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
- `telos run` exit 0 (3.3s).
- run stdout:

````text
(empty)
````


### PS-03 — Is label access statically typed?

- Gate: C, `dev check`; block `05_PS-03_2` (spec line 100).
- Source (`main.telos`):

```telos
class P { Self.a() -> Int { {x: "s"}.x } }
```

- `telos check` exit 0 (3.2s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 0 (3.6s).
- run stdout:

````text
(empty)
````


<!-- spec section PS-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-04. Unknown label
>
> - **Gate:** C, both `dev check` and `dev run`
> - **Tests:** `DSP-UNPROVEN-REJECTED` on products.
> - **Spec prediction:** compile error under buildwork. Today it may be a runtime miss.
>
> ```telos
> System.print((x: 1).y)
> ```
>
> Result: not run.
>
</blockquote>

### PS-04 — Unknown label

- Gate: C, both `dev check` and `dev run`; block `05_PS-04_1` (spec line 112).
- Source (`main.telos`):

```telos
System.print((x: 1).y)
```

- `telos check` exit 0 (4.7s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 5 (3.5s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7585v1)>, rendered: "Tuple does not understand #y", traceback: None, help: None }), class: Symbol(304), selector: Symbol(904) }
  note: exit class: Runtime
````


<!-- spec section PS-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-05. Index typing
>
> - **Gate:** C, `dev check`
> - **Tests:** whether a wrong index type escapes the checker. This measures the size
>   of the unchecked path.
> - **Prediction from source:** accepted, since `[_]` returns `Dynamic`.
>
> ```telos
> class P { Self.a() -> Int { (1, "a")[1] } }
> ```
>
> Result: not run.
>
</blockquote>

### PS-05 — Index typing

- Gate: C, `dev check`; block `05_PS-05_1` (spec line 125).
- Source (`main.telos`):

```telos
class P { Self.a() -> Int { (1, "a")[1] } }
```

- `telos check` exit 0 (5.2s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 0 (3.5s).
- run stdout:

````text
(empty)
````


<!-- spec section PS-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-06. Open tuple access
>
> - **Gate:** C, `dev check`
> - **Tests:** a fixed label is available on an open type, and an unknown one isn't.
> - **Spec prediction:** the first accepted, the second rejected.
>
> ```telos
> class P { Self.a(_ t: (x: Int, **: String)) -> Int { t.x } }
> ```
>
> ```telos
> class P { Self.b(_ t: (x: Int, **: String)) -> String { t.y } }
> ```
>
> Result: not run.
>
</blockquote>

### PS-06 — Open tuple access

- Gate: C, `dev check`; block `05_PS-06_1` (spec line 137).
- Source (`main.telos`):

```telos
class P { Self.a(_ t: (x: Int, **: String)) -> Int { t.x } }
```

- `telos check` exit 0 (3.6s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 0 (3.1s).
- run stdout:

````text
(empty)
````


### PS-06 — Open tuple access

- Gate: C, `dev check`; block `05_PS-06_2` (spec line 141).
- Source (`main.telos`):

```telos
class P { Self.b(_ t: (x: Int, **: String)) -> String { t.y } }
```

- `telos check` exit 0 (3.2s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 0 (3.1s).
- run stdout:

````text
(empty)
````


<!-- spec section PS-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-07. Monotonicity at runtime
>
> - **Gate:** C, `dev run`
> - **Tests:** the same selector gives the same answer through a widened static type.
> - **Prediction:** `Some(s)` twice under library wins.
>
> ```telos
> class P { Self.f(_ u: (**: ...)) -> Dynamic { u.first } }
> let t = (first: "s")
> System.print(t.first)
> System.print(P.f(t))
> ```
>
> Result: not run.
>
</blockquote>

### PS-07 — Monotonicity at runtime

- Gate: C, `dev run`; block `05_PS-07_1` (spec line 153).
- Source (`main.telos`):

```telos
class P { Self.f(_ u: (**: ...)) -> Dynamic { u.first } }
let t = (first: "s")
System.print(t.first)
System.print(P.f(t))
```

- `telos check` exit 0 (3.2s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 0 (3.1s).
- run stdout:

````text
Some(s)
Some(s)
````


<!-- spec section PS-08 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-08. Pack labels from callers
>
> - **Gate:** C, `dev run`
> - **Tests:** that a caller's labels can collide with Pack members, so labels can't
>   be reserved on Pack.
> - **Prediction:** prints the arity `1`, not `label`.
>
> ```telos
> class C { lab(**xs: Dynamic) -> Dynamic { xs.size } }
> System.print(C.new().lab(size: "label"))
> ```
>
> Result: not run.
>
</blockquote>

### PS-08 — Pack labels from callers

- Gate: C, `dev run`; block `05_PS-08_1` (spec line 169).
- Source (`main.telos`):

```telos
class C { lab(**xs: Dynamic) -> Dynamic { xs.size } }
System.print(C.new().lab(size: "label"))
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

- `telos compile` exit 0.
- `telos run` exit 5 (3.2s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7586v1)>, rendered: "<class C> does not understand 'new()'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


<!-- spec section PS-10 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-10. Protocol tests against products
>
> - **Gate:** B(surfaces)
> - **Tests:** `REIFY-TYPETEST` on structural subjects, and the collision rule.
> - **Prediction under library wins:** `true`, `true`, `true`, `false`, `false`.
>
> ```telos
> data P(x: Int)
> protocol HasX { x -> Int }
> protocol FirstString { first -> String }
> System.print((x: 1) is HasX)
> System.print({x: 1} is HasX)
> System.print(P(x: 1) is HasX)
> System.print(Pack(x: 1) is HasX)
> System.print((first: "s") is FirstString)
> ```
>
> Result: not run.
>
</blockquote>

### PS-10 — Protocol tests against products

- Gate: B(surfaces); block `05_PS-10_1` (spec line 202).
- Source (`main.telos`):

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

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `HasX`
    expected: ";", newline
  context: source: <scratch>/pkg/05_PS-10_1/main.telos
````


<!-- spec section PS-11 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PS-11. Who inhabits an exact protocol?
>
> - **Gate:** B(surfaces)
> - **Tests:** whether anything but a capability proxy satisfies `exact protocol`.
>
> ```telos
> exact protocol Pair { first -> Int; second -> Int }
> data D(first: Int, second: Int)
> System.print(D(first: 1, second: 2) is Pair)
> ```
>
> | Outcome | Meaning |
> |---|---|
> | `true` | Universal entries are excluded from exactness. Write down that rule, and specify which entries. |
> | `false` | `exact protocol` is proxy-only. Either accept that and say so, or add the rule. |
>
> Result: not run.
>
</blockquote>

### PS-11 — Who inhabits an exact protocol?

- Gate: B(surfaces); block `05_PS-11_1` (spec line 220).
- Source (`main.telos`):

```telos
exact protocol Pair { first -> Int; second -> Int }
data D(first: Int, second: Int)
System.print(D(first: 1, second: 2) is Pair)
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `protocol`
    expected: ";", newline
  context: source: <scratch>/pkg/05_PS-11_1/main.telos
````


### PS-08 — Pack labels from callers [variant: .new() replaced by ()]

- Gate: C, `dev run`; block `05_PS-08_1_nw` (spec line 169).
- Source (`main.telos`):

```telos
class C { lab(**xs: Dynamic) -> Dynamic { xs.size } }
System.print(C().lab(size: "label"))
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

- `telos compile` exit 0.
- `telos run` exit 0 (3.7s).
- run stdout:

````text
1
````


