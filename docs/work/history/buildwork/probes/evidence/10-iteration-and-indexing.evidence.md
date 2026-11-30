# Evidence: 10-iteration-and-indexing.md

Source spec: `docs/work/history/buildwork/probes/10-iteration-and-indexing.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| II-01 | C, `dev run` | 10_II-01_1 | 0 | — | build-failed:4 | — |
| II-02 | C, `dev run` | 10_II-02_1 | 3 | static.iteration_not_structural | not-run (check failed) | — |
| II-03 | C, both modes | 10_II-03_1 | 0 | — | 0 | — |
| II-03 | C, both modes | 10_II-03_2 | 0 | — | 0 | a |
| II-03 | C, both modes | 10_II-03_3 | 0 | — | 0 | — |
| II-05 | C, `dev run` | 10_II-05_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| II-06 | C, `dev run` | 10_II-06_1 | 3 | match.pattern_unresolved, match.analysis.blocked, name.unresolved | not-run (check failed) | — |
| II-04 | C, dev run | II04-01 | 0 | — | 0 | 2 |
| II-04 | C, dev run | II04-02 | 0 | — | 0 | false |
| II-04 | C, dev run | II04-03 | 0 | — | 5 | — |
| II-04 | C, dev run | II04-04 | 0 | — | 5 | — |
| II-04 | C, dev run | II04-05 | 0 | — | 5 | — |
| II-04 | C, dev run | II04-06 | 0 | — | 5 | — |
| II-04 | C, dev run | II04-07 | 0 | — | 5 | — |
| II-04 | C, dev run | II04-08 | 0 | — | build-failed:3 | — |
| II-05 | C, `dev run` | 10_II-05_1_nw | 3 | type.annotation.unresolved | not-run (check failed) | — |

## Analysis

**Status: runtime indexing counts both lanes (confirmed). Pack has no collection surface beyond size and views. A `Pack.each` used by a corpus fixture is absent.**

- II-01 (runtime lanes): `check` passes but `compile` fails: `artifact.metadata.invalid` ("complete type pack node has wrong entry kind", exit 4). The `dev run` path also exits 70 (its log did not capture the diagnostic; the artifact path is the recorded evidence). So the runtime-lane question is not answered; the build fails on a labeled tuple iteration. This is a real defect report.
- II-02 (static lanes): `static.iteration_not_structural` ("static for requires structural product or pack, but found `T`") because `T` is unconstrained in the probe's alias. The probe needs a `where` bound. Not answered.
- II-03 (index domain): `(1, x: "a")[1]` returns `a` at runtime (linear index over both lanes), and type-level `(Int, x: String)::At<1>` is accepted as `String` (matches sources T0663 / projection.rs). **`At<-1>` is also accepted** (`II-03_3`, exit 0). The spec's "out of range" statement applies only to positive out-of-range indices in the text; a negative index being accepted is a finding.
- II-04 (Pack surface, one file per expression): `Pack(1, 2).size` gives `2`, `.isEmpty` gives `false`. `.count`, `.contains`, `.startsWith`, `.filter` and `.each` are **runtime misses** (`does not understand`). `for v in Pack(1, 2)` fails at build (II04-08; compile path, not runtime). Matches the source reading and shows the ratified-spec method names do not exist.
- II-05 (rest fixture as written): `PositionalPack` unresolved (see 02). The fixture also calls `each`, which fails at runtime (II04-07). The corpus rest fixture has drifted from `pack.telos`.
- II-06 (pack views): `PositionalPackView::Entry(v, rest)` pattern: `cannot resolve explicit variant owner`. Pattern matching on the view is not usable as written. Not tested further.

## Per-probe evidence

<!-- spec section II-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### II-01. Runtime lanes
>
> - **Gate:** C, `dev run`
> - **Tests:** what runtime iteration and size do with labeled entries.
> - **Prediction from source:** `1`, `2`, `2`, `Some(1)`, `Some(2)`.
>
> ```telos
> let t = (1, x: 2)
> for v in t { System.print(v) }
> System.print(t.size)
> System.print(t.first)
> System.print(t.last)
> ```
>
> Result: not run.
>
</blockquote>

### II-01 — Runtime lanes

- Gate: C, `dev run`; block `10_II-01_1` (spec line 64).
- Source (`main.telos`):

```telos
let t = (1, x: 2)
for v in t { System.print(v) }
System.print(t.size)
System.print(t.first)
System.print(t.last)
```

- `telos check` exit 0 (3.8s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 4.

<!-- spec section II-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### II-02. Static lanes
>
> - **Gate:** C, `dev run`
> - **Tests:** the same loop in a static context.
> - **Spec prediction:** a count of `1`, positional only.
>
> ```telos
> type Count<T>: Int {
>   let mut n = 0
>   for v in T { n = n + 1 }
>   n
> }
> const c = Count<(Int, x: String)>
> System.print(c)
> ```
>
> | II-01 and II-02 | Meaning |
> |---|---|
> | Disagree | Choose one lane rule. Candidate: `for v in t` is positional everywhere, with labeled entries through `for [label]: v`. |
> | Agree | The spec text is wrong or the probe misread it. Update the spec. |
>
> Result: not run.
>
</blockquote>

### II-02 — Static lanes

- Gate: C, `dev run`; block `10_II-02_1` (spec line 80).
- Source (`main.telos`):

```telos
type Count<T>: Int {
  let mut n = 0
  for v in T { n = n + 1 }
  n
}
const c = Count<(Int, x: String)>
System.print(c)
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[static.iteration_not_structural]: static for requires structural product or pack, but found `T`
   +-[<scratch>/pkg/10_II-02_1/main.telos:3:12]
 3 |   for v in T { n = n + 1 }
   :            -
   :            `-- static for requires structural product or pack, but found `T`
   `----
````


<!-- spec section II-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### II-03. Index domain
>
> - **Gate:** C, both modes
> - **Tests:** the three statements of `N`, at type and value level.
> - **Prediction from source:** `String` at type level, `"a"` at runtime.
>
> ```telos
> class P { Self.a(_ x: (Int, x: String)::At<1>) -> String { x } }
> ```
>
> ```telos
> System.print((1, x: "a")[1])
> ```
>
> ```telos
> class P { Self.b(_ x: (Int, x: String)::At<-1>) -> String { x } }
> ```
>
> Result: not run.
>
</blockquote>

### II-03 — Index domain

- Gate: C, both modes; block `10_II-03_1` (spec line 103).
- Source (`main.telos`):

```telos
class P { Self.a(_ x: (Int, x: String)::At<1>) -> String { x } }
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
- `telos run` exit 0 (3.0s).
- run stdout:

````text
(empty)
````


### II-03 — Index domain

- Gate: C, both modes; block `10_II-03_2` (spec line 107).
- Source (`main.telos`):

```telos
System.print((1, x: "a")[1])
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
- `telos run` exit 0 (3.0s).
- run stdout:

````text
a
````


### II-03 — Index domain

- Gate: C, both modes; block `10_II-03_3` (spec line 111).
- Source (`main.telos`):

```telos
class P { Self.b(_ x: (Int, x: String)::At<-1>) -> String { x } }
```

- `telos check` exit 0 (3.5s).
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


<!-- spec section II-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### II-05. Rest fixture as written
>
> - **Gate:** C, `dev run`
> - **Tests:** whether the `each` in `rest_coexistence.telos` still works. If not, the
>   corpus has drifted from `pack.telos`, and other rest fixtures need review.
> - **Expected per fixture:** `-1`, then `6`.
>
> ```telos
> class Adder {
>   sum(_ a: Int, _ b: Int) -> Int { return -1 }
>   sum(*numbers: PositionalPack<Int>) -> Int {
>     let mut total = 0
>     numbers.each(|n| { total = total + n })
>     return total
>   }
> }
> let a = Adder.new()
> System.print(a.sum(1, 2))
> System.print(a.sum(1, 2, 3))
> ```
>
> Result: not run.
>
</blockquote>

### II-05 — Rest fixture as written

- Gate: C, `dev run`; block `10_II-05_1` (spec line 143).
- Source (`main.telos`):

```telos
class Adder {
  sum(_ a: Int, _ b: Int) -> Int { return -1 }
  sum(*numbers: PositionalPack<Int>) -> Int {
    let mut total = 0
    numbers.each(|n| { total = total + n })
    return total
  }
}
let a = Adder.new()
System.print(a.sum(1, 2))
System.print(a.sum(1, 2, 3))
```

- `telos check` exit 3 (3.5s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `PositionalPack`
   +-[<scratch>/pkg/10_II-05_1/main.telos:3:17]
 3 |   sum(*numbers: PositionalPack<Int>) -> Int {
   :                 --------------
   :                 `-- unresolved type `PositionalPack`
   `----
````


<!-- spec section II-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### II-06. Pack views
>
> - **Gate:** C, `dev run`
> - **Tests:** view behavior across lanes, and that rest in one lane preserves the other
>   (`docs/spec/lang/product/recognized-products.md:138`).
>
> ```telos
> let p = Pack(1, 2, x: 3)
> match p.positionalView {
>   PositionalPackView::Entry(v, rest) => {
>     System.print(v)
>     System.print(rest.positionalSize)
>     System.print(rest.labeledSize)
>   }
>   PositionalPackView::Empty => System.print("empty")
> }
> ```
>
> - **Spec prediction:** `1`, `1`, `1`. The declared `rest` type is
>   `PositionalPack<T>`, whose labeled lane is closed, so a `labeledSize` of `1` would
>   contradict the view's type.
>
> Result: not run.
>
</blockquote>

### II-06 — Pack views

- Gate: C, `dev run`; block `10_II-06_1` (spec line 165).
- Source (`main.telos`):

```telos
let p = Pack(1, 2, x: 3)
match p.positionalView {
  PositionalPackView::Entry(v, rest) => {
    System.print(v)
    System.print(rest.positionalSize)
    System.print(rest.labeledSize)
  }
  PositionalPackView::Empty => System.print("empty")
}
```

- `telos check` exit 3 (4.8s).
- check stderr:

````text
error[match.pattern_unresolved]: cannot resolve explicit variant owner `PositionalPackView::Entry`
   +-[<scratch>/pkg/10_II-06_1/main.telos:3:3]
 3 |   PositionalPackView::Entry(v, rest) => {
   :   ----------------------------------
   :   `-- cannot resolve explicit variant owner `PositionalPackView::Entry`
   `----
error[match.pattern_unresolved]: cannot resolve explicit variant owner `PositionalPackView::Empty`
   +-[<scratch>/pkg/10_II-06_1/main.telos:8:3]
 8 |   PositionalPackView::Empty => System.print("empty")
   :   -------------------------
   :   `-- cannot resolve explicit variant owner `PositionalPackView::Empty`
   `----
error[match.analysis.blocked]: match analysis could not establish executable coverage
   +-[<scratch>/pkg/10_II-06_1/main.telos:2:1]
 2 | match p.positionalView {
   : ------------------------
   : `-- match analysis could not establish executable coverage (spans 8 lines)
   `----
  because:
    coverage proof blocked: UnknownType(DynamicMessageSend)
  note: coverage proof blocked: UnknownType(DynamicMessageSend)
error[name.unresolved]: unresolved name `v`
   +-[<scratch>/pkg/10_II-06_1/main.telos:4:18]
 4 |     System.print(v)
   :                  -
   :                  `-- unresolved name `v`
   `----
error[name.unresolved]: unresolved name `rest`
   +-[<scratch>/pkg/10_II-06_1/main.telos:5:18]
 5 |     System.print(rest.positionalSize)
   :                  ----
   :                  `-- unresolved name `rest`
   `----
error[name.unresolved]: unresolved name `rest`
   +-[<scratch>/pkg/10_II-06_1/main.telos:6:18]
 6 |     System.print(rest.labeledSize)
   :                  ----
   :                  `-- unresolved name `rest`
   `----
````


<!-- spec section II-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### II-04. Pack's actual surface
>
> - **Gate:** C, `dev run`, one file per row
> - **Tests:** which members buildwork assumes actually exist.
> - **Prediction from source:** only `size` and `isEmpty` work on Pack. `each` is unknown.
>
> | Expression | Assumed by | Result |
> |---|---|---|
> | `Pack(1, 2).size` | `pack.telos` | not run |
> | `Pack(1, 2).isEmpty` | `pack.telos` | not run |
> | `Pack(1, 2).count` | `selectors.md:49` | not run |
> | `Pack(1, 2).contains(1)` | `selectors.md:94` | not run |
> | `Pack(1, 2).startsWith(Pack(1))` | `selectors.md:86` | not run |
> | `Pack(1, 2).filter(\|x\| { x > 1 })` | `methods.md:87` | not run |
> | `Pack(1, 2).each(\|x\| { System.print(x) })` | `rest_coexistence.telos:15` | not run |
>
> Also run `for v in Pack(1, 2) { System.print(v) }`. `TAIL-NOT-ITERABLE` allows it for
> finite entries, but only static iteration is specified.
>
</blockquote>

### II-04 — [row] Pack(1, 2).size

- Gate: C, dev run; block `II04-01` (spec line 0).
- Source (`main.telos`):

```telos
System.print(Pack(1, 2).size)
```

- `telos check` exit 0 (3.5s).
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
2
````


### II-04 — [row] Pack(1, 2).isEmpty

- Gate: C, dev run; block `II04-02` (spec line 0).
- Source (`main.telos`):

```telos
System.print(Pack(1, 2).isEmpty)
```

- `telos check` exit 0 (3.7s).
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
false
````


### II-04 — [row] Pack(1, 2).count

- Gate: C, dev run; block `II04-03` (spec line 0).
- Source (`main.telos`):

```telos
System.print(Pack(1, 2).count)
```

- `telos check` exit 0 (4.4s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 5 (4.1s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7578v1)>, rendered: "Pack(1, 2) does not understand 'count'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


### II-04 — [row] Pack(1, 2).contains(1)

- Gate: C, dev run; block `II04-04` (spec line 0).
- Source (`main.telos`):

```telos
System.print(Pack(1, 2).contains(1))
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
- `telos run` exit 5 (4.0s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7580v1)>, rendered: "Pack(1, 2) does not understand 'contains(_)'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


### II-04 — [row] Pack(1, 2).startsWith(Pack(1))

- Gate: C, dev run; block `II04-05` (spec line 0).
- Source (`main.telos`):

```telos
System.print(Pack(1, 2).startsWith(Pack(1)))
```

- `telos check` exit 0 (3.7s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 5 (3.6s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7581v1)>, rendered: "Pack(1, 2) does not understand 'startsWith(_)'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


### II-04 — [row] Pack(1, 2).filter(|x| { x > 1 })

- Gate: C, dev run; block `II04-06` (spec line 0).
- Source (`main.telos`):

```telos
System.print(Pack(1, 2).filter(|x| { x > 1 }))
```

- `telos check` exit 0 (4.3s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 5 (3.4s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7583v1)>, rendered: "Pack(1, 2) does not understand 'filter(_)'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


### II-04 — [row] Pack(1, 2).each(|x| { System.print(x) })

- Gate: C, dev run; block `II04-07` (spec line 0).
- Source (`main.telos`):

```telos
System.print(Pack(1, 2).each(|x| { System.print(x) }))
```

- `telos check` exit 0 (3.9s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 5 (3.7s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7583v1)>, rendered: "Pack(1, 2) does not understand 'each(_)'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


### II-04 — [row] for v in Pack(1, 2)

- Gate: C, dev run; block `II04-08` (spec line 0).
- Source (`main.telos`):

```telos
for v in Pack(1, 2) { System.print(v) }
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

- `telos compile` exit 3.

### II-05 — Rest fixture as written [variant: .new() replaced by ()]

- Gate: C, `dev run`; block `10_II-05_1_nw` (spec line 143).
- Source (`main.telos`):

```telos
class Adder {
  sum(_ a: Int, _ b: Int) -> Int { return -1 }
  sum(*numbers: PositionalPack<Int>) -> Int {
    let mut total = 0
    numbers.each(|n| { total = total + n })
    return total
  }
}
let a = Adder()
System.print(a.sum(1, 2))
System.print(a.sum(1, 2, 3))
```

- `telos check` exit 3 (4.0s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `PositionalPack`
   +-[<scratch>/pkg/10_II-05_1_nw/main.telos:3:17]
 3 |   sum(*numbers: PositionalPack<Int>) -> Int {
   :                 --------------
   :                 `-- unresolved type `PositionalPack`
   `----
````


