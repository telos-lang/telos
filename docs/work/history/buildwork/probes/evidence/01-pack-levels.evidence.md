# Evidence: 01-pack-levels.md

Source spec: `docs/work/history/buildwork/probes/01-pack-levels.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| PL-01 | C, `dev check` | 01_PL-01_1 | 3 | type.annotation.unresolved, type.annotation.unsupported, associated_type.binding_invalid, associated_type.missing, impl.conformance.incomplete | not-run (check failed) | — |
| PL-02 | C, `dev check` | 01_PL-02_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PL-03 | C, `dev check` | 01_PL-03_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| PL-03 | C, `dev check` | 01_PL-03_2 | 0 | — | 0 | — |
| PL-04 | C, `dev check` | 01_PL-04_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| PL-04 | C, `dev check` | 01_PL-04_2 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PL-04 | C, `dev check` | 01_PL-04_3 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| PL-05 | C, `dev check` | 01_PL-05_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| PL-05 | C, `dev check` | 01_PL-05_2 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PL-06 | C, `dev check` | 01_PL-06_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PL-07 | C, `dev check` | 01_PL-07_1 | 3 | type.kind.expected_type | not-run (check failed) | — |

## Analysis

**Status: mostly blocked by naming and syntax, so the level question is not settled by this run.**

- `CompletePack`, `PositionalPack` and `LabeledPack` are defined in `packages/universe/src/collections/pack.telos:11-13` as aliases, but user packages cannot resolve them (`type.annotation.unresolved` at PL-01, PL-03_1, PL-04_1/3, PL-05_1). Those rejections therefore do not test the `TL-TYPE-VALUE-SEPARATION` rule. The spec's PL-01 prediction ("rejected") is met, but for the wrong reason.
- PL-03_2 (`data N<***A>(_ arguments: Pack<***A>)`) is accepted, matching the spec. PL-03_1 is rejected only because of the unresolved name, so the `Message` form remains untested.
- PL-02 (`type Arguments = Pack(String, debug: Bool)`, a static pack value in a binding) is a parse error at `(`. The spec expected acceptance. The static-value spelling is not parseable in this position.
- PL-04_2 (`K<Pack()>`) is a parse error at `(`. The three-empties question (`()` vs `Pack()` vs `Pack<>`) is untested.
- PL-05_2 (`Pack(*: Int)`) is a parse error at `:`. PL-05_1 unresolved name. The remainder question is untested.
- PL-06_1 (`data M<+A, +R>(...) where A <: Pack<***: ...>`) is a parse error at the `...`/`:` in the `Pack<***: ...>` bound. L1 viability is therefore not established. This blocks the L1 candidate in the parser, not only in the checker.
- PL-07_1: `type constructor used where a proper type is required` for `F<Int>` with `F: Type -> Type` in a method signature. Route generics beyond `Type` are rejected by the checker at this point. Not further tested (`N: Int` and `*Ts` binders were not isolated in this run).

Net: no finding can be drawn about pack levels from the run beyond (a) the parse and naming gaps listed above, and (b) the rejection of route type-constructor parameters (PL-07). Rerun after the names are exported or after the spelling is fixed for each probe.

## Per-probe evidence

<!-- spec section PL-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PL-01. Proper type where a static pack is required
>
> - **Gate:** C, `dev check`
> - **Tests:** whether `TL-TYPE-VALUE-SEPARATION` is enforced at an associated type.
> - **Spec prediction:** rejected.
>
> ```telos
> trait Shape { type Arguments: CompletePack<Type> }
> data A()
> impl Shape for A { type Arguments = Pack<String> }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Rejected | The `CallShape` table is ill-classified as written. L1 needs a new bound form, or L2 a table rewrite. |
> | Accepted | The checker conflates the levels. The rule is unenforced, which is its own finding. |
>
> Result: not run.
>
</blockquote>

### PL-01 — Proper type where a static pack is required

- Gate: C, `dev check`; block `01_PL-01_1` (spec line 80).
- Source (`main.telos`):

```telos
trait Shape { type Arguments: CompletePack<Type> }
data A()
impl Shape for A { type Arguments = Pack<String> }
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `CompletePack`
   +-[<scratch>/pkg/01_PL-01_1/main.telos:1:31]
 1 | trait Shape { type Arguments: CompletePack<Type> }
   :                               ------------
   :                               `-- unresolved type `CompletePack`
   `----
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/01_PL-01_1/main.telos:3:37]
 3 | impl Shape for A { type Arguments = Pack<String> }
   :                                     ------------
   :                                     `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
error[associated_type.binding_invalid]: associated type `Arguments` binding has no usable type
   +-[<scratch>/pkg/01_PL-01_1/main.telos:3:37]
 3 | impl Shape for A { type Arguments = Pack<String> }
   :                                     ------------
   :                                     `-- associated type `Arguments` binding has no usable type
   `----
error[associated_type.missing]: associated type `Arguments` has no conformance binding
   +-[<scratch>/pkg/01_PL-01_1/main.telos:3:1]
 3 | impl Shape for A { type Arguments = Pack<String> }
   : --------------------------------------------------
   : `-- associated type `Arguments` has no conformance binding
   `----
error[impl.conformance.incomplete]: conformance for `Shape` does not satisfy all requirements
   +-[<scratch>/pkg/01_PL-01_1/main.telos:3:1]
 3 | impl Shape for A { type Arguments = Pack<String> }
   : --------------------------------------------------
   : `-- associated type `Arguments`: associated type `Arguments` has no conformance binding
   :                    -----------------------------
   :                    `-- associated type `Arguments`: associated type `Arguments` binding has no usable type
   `----
````


<!-- spec section PL-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PL-02. Static pack value at the same classifier
>
> - **Gate:** C, `dev check`
> - **Tests:** the positive counterpart of PL-01, with both lanes.
> - **Spec prediction:** accepted.
>
> ```telos
> trait Shape { type Arguments: CompletePack<Type> }
> data B()
> impl Shape for B { type Arguments = Pack(String, debug: Bool) }
> ```
>
> Result: not run.
>
</blockquote>

### PL-02 — Static pack value at the same classifier

- Gate: C, `dev check`; block `01_PL-02_1` (spec line 99).
- Source (`main.telos`):

```telos
trait Shape { type Arguments: CompletePack<Type> }
data B()
impl Shape for B { type Arguments = Pack(String, debug: Bool) }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected newline or "}" before the unexpected token
  context:
    found: `(`
    expected: newline, "}"
  context: source: <scratch>/pkg/01_PL-02_1/main.telos
````


<!-- spec section PL-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PL-03. Static pack value in type position
>
> - **Gate:** C, `dev check`
> - **Tests:** whether the `Message` declaration form is legal, against the idiom.
> - **Spec prediction:** the first file is rejected, the second accepted.
>
> ```telos
> data M<A: CompletePack<Type>>(_ arguments: A)
> ```
>
> ```telos
> data N<***A>(_ arguments: Pack<***A>)
> ```
>
> | Outcome | Meaning |
> |---|---|
> | First rejected | `Message` must change, whichever of L1 or L2 is chosen. |
> | First accepted | An implicit lift from pack value to pack type exists. Specify it, since no spec does. |
>
> Result: not run.
>
</blockquote>

### PL-03 — Static pack value in type position

- Gate: C, `dev check`; block `01_PL-03_1` (spec line 113).
- Source (`main.telos`):

```telos
data M<A: CompletePack<Type>>(_ arguments: A)
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `CompletePack`
   +-[<scratch>/pkg/01_PL-03_1/main.telos:1:11]
 1 | data M<A: CompletePack<Type>>(_ arguments: A)
   :           ------------
   :           `-- unresolved type `CompletePack`
   `----
error[type.annotation.unresolved]: unresolved type `A`
   +-[<scratch>/pkg/01_PL-03_1/main.telos:1:44]
 1 | data M<A: CompletePack<Type>>(_ arguments: A)
   :                                            -
   :                                            `-- unresolved type `A`
   `----
````


### PL-03 — Static pack value in type position

- Gate: C, `dev check`; block `01_PL-03_2` (spec line 117).
- Source (`main.telos`):

```telos
data N<***A>(_ arguments: Pack<***A>)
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
(empty)
````


<!-- spec section PL-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PL-04. The three empties at a `G` classifier
>
> - **Gate:** C, `dev check`
> - **Tests:** which spelling fits `PositionalPack<Type>`.
> - **Spec prediction:** only `Pack()` is accepted.
>
> ```telos
> data K<G: PositionalPack<Type>>()
> type X = K<()>
> ```
>
> ```telos
> data K<G: PositionalPack<Type>>()
> type X = K<Pack()>
> ```
>
> ```telos
> data K<G: PositionalPack<Type>>()
> type X = K<Pack<>>
> ```
>
> Result: not run.
>
</blockquote>

### PL-04 — The three empties at a `G` classifier

- Gate: C, `dev check`; block `01_PL-04_1` (spec line 134).
- Source (`main.telos`):

```telos
data K<G: PositionalPack<Type>>()
type X = K<()>
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `PositionalPack`
   +-[<scratch>/pkg/01_PL-04_1/main.telos:1:11]
 1 | data K<G: PositionalPack<Type>>()
   :           --------------
   :           `-- unresolved type `PositionalPack`
   `----
````


### PL-04 — The three empties at a `G` classifier

- Gate: C, `dev check`; block `01_PL-04_2` (spec line 139).
- Source (`main.telos`):

```telos
data K<G: PositionalPack<Type>>()
type X = K<Pack()>
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `(`
    expected: ">"
  context: source: <scratch>/pkg/01_PL-04_2/main.telos
````


### PL-04 — The three empties at a `G` classifier

- Gate: C, `dev check`; block `01_PL-04_3` (spec line 144).
- Source (`main.telos`):

```telos
data K<G: PositionalPack<Type>>()
type X = K<Pack<>>
```

- `telos check` exit 3 (4.2s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `PositionalPack`
   +-[<scratch>/pkg/01_PL-04_3/main.telos:1:11]
 1 | data K<G: PositionalPack<Type>>()
   :           --------------
   :           `-- unresolved type `PositionalPack`
   `----
````


<!-- spec section PL-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PL-05. A static pack can't carry a remainder
>
> - **Gate:** C, `dev check`
> - **Tests:** the claim that L2 can't express `Pack<*: Int>`.
> - **Spec prediction:** both rejected.
>
> ```telos
> const r: CompletePack<Type> = Pack<*: Int>
> ```
>
> ```telos
> const r: CompletePack<Type> = Pack(*: Int)
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Both rejected | L2 is out for rest-capable routes. |
> | Either accepted | Find out what value it denotes. L2 may be viable after all. |
>
> Result: not run.
>
</blockquote>

### PL-05 — A static pack can't carry a remainder

- Gate: C, `dev check`; block `01_PL-05_1` (spec line 157).
- Source (`main.telos`):

```telos
const r: CompletePack<Type> = Pack<*: Int>
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `CompletePack`
   +-[<scratch>/pkg/01_PL-05_1/main.telos:1:10]
 1 | const r: CompletePack<Type> = Pack<*: Int>
   :          ------------
   :          `-- unresolved type `CompletePack`
   `----
error[type.annotation.unresolved]: unresolved type `CompletePack`
   +-[<scratch>/pkg/01_PL-05_1/main.telos:1:10]
 1 | const r: CompletePack<Type> = Pack<*: Int>
   :          ------------
   :          `-- unresolved type `CompletePack`
   `----
````


### PL-05 — A static pack can't carry a remainder

- Gate: C, `dev check`; block `01_PL-05_2` (spec line 161).
- Source (`main.telos`):

```telos
const r: CompletePack<Type> = Pack(*: Int)
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected "true" or "false" or "nil" or "module" or "self" or "super" or identifier or string or number or "(" or "not" or "-" or "|" or "{" before the unexpected token
  context:
    found: `:`
    expected: "true", "false", "nil", "module", "self", "super", identifier, string, number, "(", "not", "-", "|", "{"
  context: source: <scratch>/pkg/01_PL-05_2/main.telos
````


<!-- spec section PL-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PL-06. L1 viability
>
> - **Gate:** C, `dev check`
> - **Tests:** whether a proper type bounded by the Pack top supports `Message`'s
>   needs: bound, covariance, and upcast to a top.
> - **Spec prediction:** accepted under the canonical lane rules. Uses `+` variance
>   markers (`telos-ast/src/parser.rs:3362`).
>
> ```telos
> data M<+A, +R>(_ arguments: A) where A <: Pack<***: ...>
> class Probe {
>   Self.widen(_ m: M<Pack<Int, debug: Bool>, Int>) -> M<Pack<***: Any>, Any> { m }
>   Self.top(_ m: M<Pack<Int>, Int>) -> M<Pack<***: ...>, Any> { m }
> }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Accepted | L1 works today for `Message`. Only the associated-type bound is missing. |
> | `where` on `data` rejected | L1 needs that form too. Add it to the decision's cost. |
> | Upcast rejected | Read with LS-01 in [04-lane-subtyping.md](04-lane-subtyping.md). |
>
> Result: not run.
>
</blockquote>

### PL-06 — L1 viability

- Gate: C, `dev check`; block `01_PL-06_1` (spec line 180).
- Source (`main.telos`):

```telos
data M<+A, +R>(_ arguments: A) where A <: Pack<***: ...>
class Probe {
  Self.widen(_ m: M<Pack<Int, debug: Bool>, Int>) -> M<Pack<***: Any>, Any> { m }
  Self.top(_ m: M<Pack<Int>, Int>) -> M<Pack<***: ...>, Any> { m }
}
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `:`
    expected: ">"
  context: source: <scratch>/pkg/01_PL-06_1/main.telos
````


<!-- spec section PL-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PL-07. Route generics beyond `Type`
>
> - **Gate:** C, `dev check`
> - **Tests:** whether methods can have binders that `G: PositionalPack<Type>`
>   (`surfaces.md:202`) and `TypeParameterDescriptor.kind: Kind`
>   (`reflection.md:32-37`) can't describe.
> - **Spec prediction:** unknown. TDR-0095 §12 doesn't oblige every declaration
>   category to accept value parameters.
>
> ```telos
> class C {
>   f<N: Int>() -> Int { N }
>   g<F: Type -> Type>(_ x: F<Int>) -> F<Int> { x }
>   h<*Ts>(*xs: *Ts) -> Int { 0 }
>   i<**Ls>(**xs: **Ls) -> Int { 0 }
> }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Any accepted | `G` is too narrow, and `CallKey` can't key that route. Candidate: one entry per binder, with `G: PositionalPack<Any>` and pack binders as nested pack values. The descriptor needs `BinderMode` and a classifier. |
> | All rejected | `G` is adequate today. Record it as a restriction on routes. |
>
> Result: not run.
>
</blockquote>

### PL-07 — Route generics beyond `Type`

- Gate: C, `dev check`; block `01_PL-07_1` (spec line 205).
- Source (`main.telos`):

```telos
class C {
  f<N: Int>() -> Int { N }
  g<F: Type -> Type>(_ x: F<Int>) -> F<Int> { x }
  h<*Ts>(*xs: *Ts) -> Int { 0 }
  i<**Ls>(**xs: **Ls) -> Int { 0 }
}
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.kind.expected_type]: type constructor used where a proper type is required
   +-[<scratch>/pkg/01_PL-07_1/main.telos:5:19]
 5 |   i<**Ls>(**xs: **Ls) -> Int { 0 }
   :                   --
   :                   `-- record-row generic binding cannot be used as an ordinary type
   `----
````


