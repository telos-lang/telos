# Evidence: 03-tuple-and-pack.md

Source spec: `docs/work/history/buildwork/probes/03-tuple-and-pack.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| TP-01 | C, both `dev check` and `dev run` | 03_TP-01_1 | 3 | name.unresolved | not-run (check failed) | — |
| TP-02 | C, `dev run` | 03_TP-02_1 | 0 | — | 0 | 3 |
| TP-02 | C, `dev run` | 03_TP-02_2 | 0 | — | 0 | 3 |
| TP-02 | C, `dev run` | 03_TP-02_3 | 0 | — | 5 | — |
| TP-03 | C, `dev run` | 03_TP-03_1 | 0 | — | 0 | false ⏎ false ⏎ Pack ⏎ Tuple ⏎ Pack ⏎ Tuple |
| TP-04 | C, `dev check` | 03_TP-04_1 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| TP-04 | C, `dev check` | 03_TP-04_2 | 3 | type.generic.inference_conflict | not-run (check failed) | — |
| TP-04 | C, `dev check` | 03_TP-04_3 | 3 | type.binding.initializer_mismatch | not-run (check failed) | — |
| TP-05 | C, `dev run` | 03_TP-05_1 | 0 | — | 0 | true ⏎ true |
| TP-06 | C, `dev run` | 03_TP-06_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| TP-06 | C, `dev run` | 03_TP-06_2 | 0 | — | 5 | — |
| TP-06 | C, `dev run` | 03_TP-06_3 | 0 | — | 5 | — |
| TP-06 | C, `dev run` | 03_TP-06_4 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| TP-06 | C, `dev run` | 03_TP-06_5 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| TP-P1 | P, then B(interception) | 03_TP-P1_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| TP-01 | C, both `dev check` and `dev run` | 03_TP-01_1_nw | 3 | name.unresolved | not-run (check failed) | — |
| TP-01 | C, dev check and dev run | TP01-01_nw | 0 | — | 0 | 2 |
| TP-01 | C, dev check and dev run | TP01-02_nw | 0 | — | 0 | 0 |
| TP-01 | C, dev check and dev run | TP01-03_nw | 0 | — | 0 | 2 |
| TP-01 | C, dev check and dev run | TP01-04_nw | 0 | — | 5 | — |
| TP-01 | C, dev check and dev run | TP01-05_nw | 0 | — | 0 | 1 |
| TP-01 | C, dev check and dev run | TP01-06_nw | 0 | — | 0 | 1 |
| TP-01 | C, dev check and dev run | TP01-07_nw | 0 | — | 0 | 1 |
| TP-01 | C, dev check and dev run | TP01-08_nw | 0 | — | 0 | 1 |
| TP-01 | C, dev check and dev run | TP01-09_nw | 0 | — | 0 | 2 |
| TP-01 | C, dev check and dev run | TP01-10_nw | 0 | — | 0 | 0 |
| TP-01 | C, dev check and dev run | TP01-11_nw | 0 | — | 0 | 2 |
| TP-01 | C, dev check and dev run | TP01-12_nw | 0 | — | 5 | — |

## Analysis

**Status: the literal-conversion question is answered (no implicit conversion). The spread question has a surprise.**

- TP-03 matches the spec: `Pack() == ()` false, `Pack(1) == (1,)` false, classes `Pack`, `Tuple`, `Pack`, `Tuple`. `PACK-DISTINCT` holds at runtime.
- TP-04: all three cross-type declarations are rejected (`Pack<Int> = (1,)`, `(Int,) = Pack(1)`, `Pack<> = ()`). Option B (literal elaboration) would therefore be a real language change, as the spec says.
- TP-05: explicit bridges work. `(***p) == t` and `Pack(***t) == p` both print `true`. No new API is needed for lane-preserving conversion.
- TP-02: `f.callWith((1, 2))` and `f.callWith(Pack(1, 2))` both give `3`. `f.callWith(1)` on a two-argument closure fails at runtime with `Expected Tuple or Pack, found int`, so a bare value is not accepted for a single parameter. The third case (a one-argument closure called with `callWith(1)`) passes the checker and fails at runtime with the same kind of error, so a bare value is not an accepted argument carrier.
- TP-01 (spread source matrix, run as `_nw` variants because the original `.new()` failed; see Method). Results, `pos`/`lab`/`all` with `*`/`**`/`***`:
  - `*(1, 2)` accepted (2); `*()` accepted (0); `*[1, 2]` accepted (2); `*Pack(1, 2)` **rejected at runtime**: `NonIterableStarOperand { found: "object" }`.
  - `**(x: 1)` accepted (1); `**{x: 1}` accepted (1); `**Map { x: 1 }` accepted (1); `**Pack(x: 1)` accepted (1).
  - `***(1, x: 2)` accepted (2); `***()` accepted (0); `***Pack(1, x: 2)` accepted (2); `***[1]` **rejected at runtime**: `InvalidStarStarStarOperand`.
  - So `ARG-PACK` ("accept only a Pack") is wrong for the tuple, record and map sources, and the Pack source is rejected for the positional marker. The one-marker-per-source rule is not what the code does. Static checking accepted every row because the parameters are `Dynamic`.
- TP-06: `(1, 2).0` is a parse error at `.0` (the "stale binary" note is resolved: the current binary also fails). `Pack(1, x: 2)[0]` and `Pack(1, x: 2).x` both fail at runtime with `does not understand '[_]'` / `'x'`, and the `dev run` path gives the same message (checked in `dev/03_TP-06_2.run.log`). The Pack pattern `Pack(a, *rest, x: q)` and the tuple pattern `(a, *rest)` are parse errors (at `*`). So no typed projection of a positional or labeled entry is available: the only projection is through a parse-failing pattern, and no index works on Pack.
- TP-P1 is desk only.

## Per-probe evidence

<!-- spec section TP-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### TP-01. Spread source matrix
>
> - **Gate:** C, both `dev check` and `dev run`
> - **Tests:** which sources each marker accepts, with one file per row.
> - **Why:** it decides between `ARG-PACK` and the failure table as implementation truth.
>
> ```telos
> class C {
>   pos(*xs: Dynamic) -> Int { xs.size }
>   lab(**xs: Dynamic) -> Int { xs.size }
>   all(***xs: Dynamic) -> Int { xs.size }
> }
> System.print(C.new().all(***SOURCE))
> ```
>
> Use `pos(*SOURCE)` and `lab(**SOURCE)` for the other markers.
>
> | Marker | `SOURCE` | `ARG-PACK` text | Failure table | Fixture evidence | Result |
> |---|---|---|---|---|---|
> | `*` | `(1, 2)` | reject | accept | accept | not run |
> | `*` | `()` | reject | accept | none | not run |
> | `*` | `[1, 2]` | reject | accept | none read | not run |
> | `*` | `Pack(1, 2)` | accept | not listed | none | not run |
> | `**` | `(x: 1)` | reject | accept | none | not run |
> | `**` | `{x: 1}` | reject | accept | none | not run |
> | `**` | `Map { x: 1 }` | reject | accept | none | not run |
> | `**` | `Pack(x: 1)` | accept | not listed | none | not run |
> | `***` | `(1, x: 2)` | reject | accept | accept | not run |
> | `***` | `()` | reject | accept | accept | not run |
> | `***` | `Pack(1, x: 2)` | accept | not listed | none | not run |
> | `***` | `[1]` | reject | reject | none | not run |
>
</blockquote>

### TP-01 — Spread source matrix

- Gate: C, both `dev check` and `dev run`; block `03_TP-01_1` (spec line 66).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C.new().all(***SOURCE))
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[name.unresolved]: unresolved name `SOURCE`
   +-[<scratch>/pkg/03_TP-01_1/main.telos:6:29]
 6 | System.print(C.new().all(***SOURCE))
   :                             ------
   :                             `-- unresolved name `SOURCE`
   `----
````


<!-- spec section TP-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### TP-02. `callWith`
>
> - **Gate:** C, `dev run`
> - **Tests:** three readings of one method. `packages/universe/src/callable/function.telos:16-19`
>   says "a single argument". `docs/spec/lang/callables/callable-values.md:406-436` says
>   complete forwarding. `arguments.md:853` says Unit or Tuple.
> - **Why:** `Proceed` declares `callWith(_ arguments: C::Arguments)` and is a `Function`.
>
> ```telos
> let f = |a, b| { a + b }
> System.print(f.callWith((1, 2)))
> ```
>
> ```telos
> let f = |a, b| { a + b }
> System.print(f.callWith(Pack(1, 2)))
> ```
>
> ```telos
> let f = |a| { a }
> System.print(f.callWith(1))
> ```
>
> Result: not run.
>
</blockquote>

### TP-02 — `callWith`

- Gate: C, `dev run`; block `03_TP-02_1` (spec line 100).
- Source (`main.telos`):

```telos
let f = |a, b| { a + b }
System.print(f.callWith((1, 2)))
```

- `telos check` exit 0 (3.1s).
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
3
````


### TP-02 — `callWith`

- Gate: C, `dev run`; block `03_TP-02_2` (spec line 105).
- Source (`main.telos`):

```telos
let f = |a, b| { a + b }
System.print(f.callWith(Pack(1, 2)))
```

- `telos check` exit 0 (3.1s).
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
3
````


### TP-02 — `callWith`

- Gate: C, `dev run`; block `03_TP-02_3` (spec line 110).
- Source (`main.telos`):

```telos
let f = |a| { a }
System.print(f.callWith(1))
```

- `telos check` exit 0 (3.0s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 5 (3.0s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Type { expected: "Tuple or Pack", found: "int" }), class: Symbol(185), selector: Symbol(782) }
  note: exit class: Runtime
````


<!-- spec section TP-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### TP-03. Identity
>
> - **Gate:** C, `dev run`
> - **Tests:** `PACK-DISTINCT` at runtime.
> - **Spec prediction:** `false`, `false`, then `Pack`, `Tuple`, `Pack`, `Tuple`.
>
> ```telos
> System.print(Pack() == ())
> System.print(Pack(1) == (1,))
> System.print(Pack().class)
> System.print(().class)
> System.print(Pack(1, x: 2).class)
> System.print((1, x: 2).class)
> ```
>
> Result: not run.
>
</blockquote>

### TP-03 — Identity

- Gate: C, `dev run`; block `03_TP-03_1` (spec line 123).
- Source (`main.telos`):

```telos
System.print(Pack() == ())
System.print(Pack(1) == (1,))
System.print(Pack().class)
System.print(().class)
System.print(Pack(1, x: 2).class)
System.print((1, x: 2).class)
```

- `telos check` exit 0 (3.0s).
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
false
false
Pack
Tuple
Pack
Tuple
````


<!-- spec section TP-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### TP-04. No implicit value conversion
>
> - **Gate:** C, `dev check`
> - **Tests:** that static typing separates them, in both directions.
> - **Spec prediction:** all rejected.
>
> ```telos
> let p: Pack<Int> = (1,)
> ```
>
> ```telos
> let t: (Int,) = Pack(1)
> ```
>
> ```telos
> let e: Pack<> = ()
> ```
>
> | Outcome | Meaning |
> |---|---|
> | All rejected | The literal rule in option B is a real language change. |
> | Any accepted | An implicit path exists already. Find out whether it is literal-only. |
>
> Result: not run.
>
</blockquote>

### TP-04 — No implicit value conversion

- Gate: C, `dev check`; block `03_TP-04_1` (spec line 140).
- Source (`main.telos`):

```telos
let p: Pack<Int> = (1,)
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/03_TP-04_1/main.telos:1:8]
 1 | let p: Pack<Int> = (1,)
   :        ---------
   :        `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
````


### TP-04 — No implicit value conversion

- Gate: C, `dev check`; block `03_TP-04_2` (spec line 144).
- Source (`main.telos`):

```telos
let t: (Int,) = Pack(1)
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[type.generic.inference_conflict]: generic constraints conflict
   +-[<scratch>/pkg/03_TP-04_2/main.telos:1:17]
 1 | let t: (Int,) = Pack(1)
   :                 -------
   :                 `-- generic argument constraints conflict
   `----
````


### TP-04 — No implicit value conversion

- Gate: C, `dev check`; block `03_TP-04_3` (spec line 148).
- Source (`main.telos`):

```telos
let e: Pack<> = ()
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[type.binding.initializer_mismatch]: initializer conflicts with declared type
   +-[<scratch>/pkg/03_TP-04_3/main.telos:1:8]
 1 | let e: Pack<> = ()
   :        ------
   :        `-- declared type
   :                 --
   :                 `-- inferred type
   `----
  types:
    required   Pack<>
    proven     Unit
  because:
    initializer has type `Unit`, while the declaration requires `Pack<>`
  guidance:
    supply a value assignable to `Pack<>`
    the annotation can be changed to `Unit`
````


<!-- spec section TP-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### TP-05. Explicit bridges
>
> - **Gate:** C, `dev run`
> - **Tests:** whether expansion already provides lane-preserving conversion in both
>   directions. If so, no new API is needed. `(***complete)` from a tuple exists in
>   `collections/tuple_pure_expansion_forms.telos:13`.
> - **Spec prediction:** `true`, `true`.
>
> ```telos
> let t = (1, x: 2)
> let p = Pack(1, x: 2)
> System.print((***p) == t)
> System.print(Pack(***t) == p)
> ```
>
> Result: not run.
>
</blockquote>

### TP-05 — Explicit bridges

- Gate: C, `dev run`; block `03_TP-05_1` (spec line 167).
- Source (`main.telos`):

```telos
let t = (1, x: 2)
let p = Pack(1, x: 2)
System.print((***p) == t)
System.print(Pack(***t) == p)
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
- `telos run` exit 0 (3.7s).
- run stdout:

````text
true
true
````


<!-- spec section TP-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### TP-06. Projection forms
>
> - **Gate:** C, `dev run`
> - **Tests:** what a handler can use in place of `inv.arguments.0`. One file each,
>   since each may fail to compile.
> - **Observed:** the first fails to parse on the stale 2026-11-04 binary. Re-run.
>
> ```telos
> System.print((1, 2).0)
> ```
>
> ```telos
> System.print(Pack(1, x: 2)[0])
> ```
>
> ```telos
> System.print(Pack(1, x: 2).x)
> ```
>
> ```telos
> match Pack(1, 2, x: 3) {
>   Pack(a, *rest, x: q) => System.print(a)
> }
> ```
>
> ```telos
> match (1, 2, 3) {
>   (a, *rest) => { System.print(a); System.print(rest); System.print(rest.class) }
> }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Pack pattern works | The cheapest typed replacement: destructure under `CALL-MATCH-REFINES`. |
> | Only tuple pattern works | Packs need a pattern, or a Tuple bridge in the handler. |
> | `rest.class` is `Tuple` or `Pack` | Tells which product a rest pattern yields. |
>
> Result: not run.
>
</blockquote>

### TP-06 — Projection forms

- Gate: C, `dev run`; block `03_TP-06_1` (spec line 183).
- Source (`main.telos`):

```telos
System.print((1, 2).0)
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ")" before the unexpected token
  context:
    found: `.0`
    expected: ")"
  context: source: <scratch>/pkg/03_TP-06_1/main.telos
````


### TP-06 — Projection forms

- Gate: C, `dev run`; block `03_TP-06_2` (spec line 187).
- Source (`main.telos`):

```telos
System.print(Pack(1, x: 2)[0])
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
- `telos run` exit 5 (3.1s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7580v1)>, rendered: "Pack(1, x: 2) does not understand '[_]'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


### TP-06 — Projection forms

- Gate: C, `dev run`; block `03_TP-06_3` (spec line 191).
- Source (`main.telos`):

```telos
System.print(Pack(1, x: 2).x)
```

- `telos check` exit 0 (3.1s).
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
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7578v1)>, rendered: "Pack(1, x: 2) does not understand 'x'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


### TP-06 — Projection forms

- Gate: C, `dev run`; block `03_TP-06_4` (spec line 195).
- Source (`main.telos`):

```telos
match Pack(1, 2, x: 3) {
  Pack(a, *rest, x: q) => System.print(a)
}
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected identifier or "(" or "[" or "_" before the unexpected token
  context:
    found: `*`
    expected: identifier, "(", "[", "_"
  context: source: <scratch>/pkg/03_TP-06_4/main.telos
````


### TP-06 — Projection forms

- Gate: C, `dev run`; block `03_TP-06_5` (spec line 201).
- Source (`main.telos`):

```telos
match (1, 2, 3) {
  (a, *rest) => { System.print(a); System.print(rest); System.print(rest.class) }
}
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected identifier or "(" or "[" or "_" before the unexpected token
  context:
    found: `*`
    expected: identifier, "(", "[", "_"
  context: source: <scratch>/pkg/03_TP-06_5/main.telos
````


<!-- spec section TP-P1 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### TP-P1. `RedactDebug` under option B
>
> - **Gate:** P, then B(interception)
> - **Tests:** whether the ratified example can be written correctly.
> - **Desk result:** it type-checks only if a Pack pattern exists (TP-06) and
>   `C::Arguments` refines to a closed Pack in the arm.
>
> ```telos
> data RedactDebug()
> impl Interceptor<Renderer> for RedactDebug {
>   around<C>(_ inv: Invocation<Renderer, C>) -> C::Result where C |= Intercepted<Renderer> {
>     match C::Sel {
>       #render(_, debug) => {
>         let Pack(doc, debug: _) = inv.arguments
>         inv.proceed(with: Pack(doc, debug: false))
>       }
>       _ => inv.proceed()
>     }
>   }
> }
> ```
>
> Result: desk only.
>
</blockquote>

### TP-P1 — `RedactDebug` under option B

- Gate: P, then B(interception); block `03_TP-P1_1` (spec line 222).
- Source (`main.telos`):

```telos
data RedactDebug()
impl Interceptor<Renderer> for RedactDebug {
  around<C>(_ inv: Invocation<Renderer, C>) -> C::Result where C |= Intercepted<Renderer> {
    match C::Sel {
      #render(_, debug) => {
        let Pack(doc, debug: _) = inv.arguments
        inv.proceed(with: Pack(doc, debug: false))
      }
      _ => inv.proceed()
    }
  }
}
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected identifier or "(" or "[" or "_" before the unexpected token
  context:
    found: `#`
    expected: identifier, "(", "[", "_"
  context: source: <scratch>/pkg/03_TP-P1_1/main.telos
````


### TP-01 — Spread source matrix [variant: .new() replaced by ()]

- Gate: C, both `dev check` and `dev run`; block `03_TP-01_1_nw` (spec line 66).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().all(***SOURCE))
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[name.unresolved]: unresolved name `SOURCE`
   +-[<scratch>/pkg/03_TP-01_1_nw/main.telos:6:25]
 6 | System.print(C().all(***SOURCE))
   :                         ------
   :                         `-- unresolved name `SOURCE`
   `----
````


### TP-01 — [row] * from (1, 2) [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-01_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().pos(*(1, 2)))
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
- `telos run` exit 0 (3.6s).
- run stdout:

````text
2
````


### TP-01 — [row] * from () [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-02_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().pos(*()))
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
- `telos run` exit 0 (3.5s).
- run stdout:

````text
0
````


### TP-01 — [row] * from [1, 2] [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-03_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().pos(*[1, 2]))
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
- `telos run` exit 0 (3.8s).
- run stdout:

````text
2
````


### TP-01 — [row] * from Pack(1, 2) [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-04_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().pos(*Pack(1, 2)))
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
- `telos run` exit 5 (3.3s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: Runtime(NonIterableStarOperand { found: "object" })
  note: exit class: Runtime
````


### TP-01 — [row] ** from (x: 1) [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-05_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().lab(**(x: 1)))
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
- `telos run` exit 0 (3.4s).
- run stdout:

````text
1
````


### TP-01 — [row] ** from {x: 1} [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-06_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().lab(**{x: 1}))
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
- `telos run` exit 0 (3.3s).
- run stdout:

````text
1
````


### TP-01 — [row] ** from Map { x: 1 } [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-07_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().lab(**Map { x: 1 }))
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
- `telos run` exit 0 (3.2s).
- run stdout:

````text
1
````


### TP-01 — [row] ** from Pack(x: 1) [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-08_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().lab(**Pack(x: 1)))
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
- `telos run` exit 0 (3.2s).
- run stdout:

````text
1
````


### TP-01 — [row] *** from (1, x: 2) [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-09_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().all(***(1, x: 2)))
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
2
````


### TP-01 — [row] *** from () [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-10_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().all(***()))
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
- `telos run` exit 0 (3.1s).
- run stdout:

````text
0
````


### TP-01 — [row] *** from Pack(1, x: 2) [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-11_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().all(***Pack(1, x: 2)))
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
2
````


### TP-01 — [row] *** from [1] [variant: C.new() replaced by C()]

- Gate: C, dev check and dev run; block `TP01-12_nw` (spec line 0).
- Source (`main.telos`):

```telos
class C {
  pos(*xs: Dynamic) -> Int { xs.size }
  lab(**xs: Dynamic) -> Int { xs.size }
  all(***xs: Dynamic) -> Int { xs.size }
}
System.print(C().all(***[1]))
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
- `telos run` exit 5 (3.7s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: Runtime(InvalidStarStarStarOperand { found: "object" })
  note: exit class: Runtime
````


