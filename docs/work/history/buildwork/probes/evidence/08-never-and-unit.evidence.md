# Evidence: 08-never-and-unit.md

Source spec: `docs/work/history/buildwork/probes/08-never-and-unit.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| NV-01 | C, `dev check` | 08_NV-01_1 | 3 | type.return.mismatch | not-run (check failed) | — |
| NV-01 | C, `dev check` | 08_NV-01_2 | 3 | type.return.mismatch | not-run (check failed) | — |
| NV-01 | C, `dev check` | 08_NV-01_3 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| NV-02 | C, `dev check` | 08_NV-02_1 | 3 | type.annotation.unresolved, type.return.mismatch | not-run (check failed) | — |
| NV-03 | C, `dev check` | 08_NV-03_1 | 3 | type.return.mismatch | not-run (check failed) | — |
| NV-05 | C, `dev check` | 08_NV-05_1 | 3 | match.non_exhaustive | not-run (check failed) | — |
| NV-06 | B(descriptors) | 08_NV-06_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| NV-04 | C, dev check | NV04-01 | 0 | — | 0 | — |
| NV-04 | C, dev check | NV04-02 | 0 | — | 0 | — |
| NV-04 | C, dev check | NV04-03 | 0 | — | build-failed:4 | — |
| NV-04 | C, dev check | NV04-04 | 3 | type.return.mismatch | not-run (check failed) | — |
| NV-04 | C, dev check | NV04-05 | 0 | — | build-failed:4 | — |
| NV-04 | C, dev check | NV04-06 | 3 | type.return.mismatch | not-run (check failed) | — |
| NV-04 | C, dev check | NV04-07 | 3 | type.return.mismatch | not-run (check failed) | — |
| NV-04 | C, dev check | NV04-08 | 0 | — | 0 | — |
| NV-04 | C, dev check | NV04-09 | 3 | type.return.mismatch | not-run (check failed) | — |
| NV-04 | C, dev check | NV04-10 | 3 | type.return.mismatch | not-run (check failed) | — |

## Analysis

**Status: the spec's `Never` collapse law is absent in code. Unit identity is mostly confirmed; two unit subtyping claims fail.**

- NV-01: `(Int, Never)`, `{y: Never}` and `Pack<Never>` returned as `String` are all rejected with `type.return.mismatch` (a tuple/record/pack is not a `String`). This does not isolate the collapse (returning a `Never`-collapsed type as `String` would be accepted, and it is not). Consistent with "no collapse" but the probe is weak. The collapse claim is effectively refuted in the code, as the source reading predicted.
- NV-02: `type First<T> = (Int, T)::At<0>` is rejected with `unresolved type T`: generic type alias parameters are not accepted in this position. The confluence question is untested.
- NV-03: `(Never,)` returned as `(Never, Never)` rejected. So arity is not collapsed under `Never` (T0652 holds, T0668 does not).
- NV-04 (Unit identity, one file per row, rows from the table, S <: T):
  - Holds as spec: `Tuple<> <: Unit` (accepted), `() <: Unit` (accepted), `T<> <: Unit` for `T<*P> = Tuple<*P>` (accepted), `Q<> <: Pack<>` for `Q<*P> = Pack<*P>` (accepted), `Pack<> <: Pack<*: Int>` (accepted), `{} </: Unit` and `Unit </: { ... }` (rejected), `Q<> </: Unit` (rejected).
  - **Fails against spec**: `Unit <: (*: Int)` and `Unit <: (...)` are **both rejected**, but the spec marks them yes. Either Unit is not a subtype of an open tuple in the checker, or the spec is wrong. Needs a decision.
- NV-05: `match` on `Option<(Int, Never)>` with only `None` is rejected as non-exhaustive. No uninhabited-payload reasoning exists today, so the spec's candidate predicate would be new work.
- NV-06: `reflect` of `(Int, Never)`: B(descriptors), not reached (syntax error at `->`).

## Per-probe evidence

<!-- spec section NV-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### NV-01. Does the collapse exist?
>
> - **Gate:** C, `dev check`
> - **Tests:** T0668 and T0720 against the code. Accepted means the entry collapsed to
>   `Never`, which is a subtype of `String`.
> - **Spec prediction:** all accepted except the Pack file.
> - **Prediction from source:** all rejected.
>
> ```telos
> class P { Self.a(_ x: (Int, Never)) -> String { x } }
> ```
>
> ```telos
> class P { Self.a(_ x: {y: Never}) -> String { x } }
> ```
>
> ```telos
> class P { Self.a(_ x: Pack<Never>) -> String { x } }
> ```
>
> Result: not run.
>
</blockquote>

### NV-01 — Does the collapse exist?

- Gate: C, `dev check`; block `08_NV-01_1` (spec line 60).
- Source (`main.telos`):

```telos
class P { Self.a(_ x: (Int, Never)) -> String { x } }
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/08_NV-01_1/main.telos:1:49]
 1 | class P { Self.a(_ x: (Int, Never)) -> String { x } }
   :                                                 -
   :                                                 `-- required `String`
   :                                                 -
   :                                                 `-- assumed `(Int, Never)`
   `----
  types:
    assumed    (Int, Never)
    required   String
  because:
    `(Int, Never)` is not assignable to `String`
````


### NV-01 — Does the collapse exist?

- Gate: C, `dev check`; block `08_NV-01_2` (spec line 64).
- Source (`main.telos`):

```telos
class P { Self.a(_ x: {y: Never}) -> String { x } }
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/08_NV-01_2/main.telos:1:47]
 1 | class P { Self.a(_ x: {y: Never}) -> String { x } }
   :                                               -
   :                                               `-- required `String`
   :                                               -
   :                                               `-- assumed `{y: Never}`
   `----
  types:
    assumed    {y: Never}
    required   String
  because:
    `{y: Never}` is not assignable to `String`
````


### NV-01 — Does the collapse exist?

- Gate: C, `dev check`; block `08_NV-01_3` (spec line 68).
- Source (`main.telos`):

```telos
class P { Self.a(_ x: Pack<Never>) -> String { x } }
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/08_NV-01_3/main.telos:1:23]
 1 | class P { Self.a(_ x: Pack<Never>) -> String { x } }
   :                       -----------
   :                       `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
````


<!-- spec section NV-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### NV-02. Confluence
>
> - **Gate:** C, `dev check`
> - **Tests:** projection across a substituted `Never`.
> - **Required:** accepted, since `First<Never>` should be `Int`.
>
> ```telos
> type First<T> = (Int, T)::At<0>
> class P { Self.a(_ x: First<Never>) -> Int { x } }
> ```
>
> Result: not run.
>
</blockquote>

### NV-02 — Confluence

- Gate: C, `dev check`; block `08_NV-02_1` (spec line 80).
- Source (`main.telos`):

```telos
type First<T> = (Int, T)::At<0>
class P { Self.a(_ x: First<Never>) -> Int { x } }
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `T`
   +-[<scratch>/pkg/08_NV-02_1/main.telos:1:23]
 1 | type First<T> = (Int, T)::At<0>
   :                       -
   :                       `-- unresolved type `T`
   `----
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/08_NV-02_1/main.telos:2:46]
 2 | class P { Self.a(_ x: First<Never>) -> Int { x } }
   :                                              -
   :                                              `-- required `Int`
   :                                              -
   :                                              `-- assumed `First<Never>`
   `----
  types:
    assumed    First<Never>
    required   Int
  because:
    `First<Never>` is not assignable to `Int`
````


<!-- spec section NV-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### NV-03. Arity with `Never`
>
> - **Gate:** C, `dev check`
> - **Tests:** T0668 against T0652 directly.
> - **Under T0668:** accepted. **Under T0652:** rejected.
>
> ```telos
> class P { Self.a(_ x: (Never,)) -> (Never, Never) { x } }
> ```
>
> Result: not run.
>
</blockquote>

### NV-03 — Arity with `Never`

- Gate: C, `dev check`; block `08_NV-03_1` (spec line 93).
- Source (`main.telos`):

```telos
class P { Self.a(_ x: (Never,)) -> (Never, Never) { x } }
```

- `telos check` exit 3 (3.6s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/08_NV-03_1/main.telos:1:53]
 1 | class P { Self.a(_ x: (Never,)) -> (Never, Never) { x } }
   :                                                     -
   :                                                     `-- required `(Never, Never)`
   :                                                     -
   :                                                     `-- assumed `(Never)`
   `----
  types:
    assumed    (Never)
    required   (Never, Never)
  because:
    `(Never)` is not assignable to `(Never, Never)`
````


<!-- spec section NV-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### NV-05. Exhaustiveness over an uninhabited payload
>
> - **Gate:** C, `dev check`
> - **Tests:** whether the checker already reasons about uninhabited payloads. The
>   candidate predicate would use this path.
> - **Prediction:** unknown.
>
> ```telos
> class P {
>   Self.a(_ x: Option<(Int, Never)>) -> Int {
>     match x {
>       None => 0
>     }
>   }
> }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Accepted | Some uninhabited reasoning exists. Build the predicate on it. |
> | Rejected as non-exhaustive | The predicate is new work, and the collapse law wasn't providing this benefit either. |
>
> Result: not run.
>
</blockquote>

### NV-05 — Exhaustiveness over an uninhabited payload

- Gate: C, `dev check`; block `08_NV-05_1` (spec line 124).
- Source (`main.telos`):

```telos
class P {
  Self.a(_ x: Option<(Int, Never)>) -> Int {
    match x {
      None => 0
    }
  }
}
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[match.non_exhaustive]: non-exhaustive match: reachable values remain uncovered
   +-[<scratch>/pkg/08_NV-05_1/main.telos:3:5]
 3 |     match x {
   :     ---------
   :     `-- non-exhaustive match: reachable values remain uncovered (spans 3 lines)
   `----
  because:
    1 uncovered value-space witness(es) retained
  note: 1 uncovered value-space witness(es) retained
````


<!-- spec section NV-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### NV-06. Descriptor of a `Never`-entry tuple
>
> - **Gate:** B(descriptors)
> - **Tests:** that `reflect` doesn't vary with how a type was reached.
> - **Required:** `true`.
>
> ```telos
> wrap<T>() -> TypeDescriptor { TypeDescriptor.reflect<(Int, T)>() }
> System.print(wrap<Never>() == TypeDescriptor.reflect<(Int, Never)>())
> ```
>
> Result: not run.
>
</blockquote>

### NV-06 — Descriptor of a `Never`-entry tuple

- Gate: B(descriptors); block `08_NV-06_1` (spec line 147).
- Source (`main.telos`):

```telos
wrap<T>() -> TypeDescriptor { TypeDescriptor.reflect<(Int, T)>() }
System.print(wrap<Never>() == TypeDescriptor.reflect<(Int, Never)>())
```

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `->`
    expected: ";", newline
  context: source: <scratch>/pkg/08_NV-06_1/main.telos
````


<!-- spec section NV-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### NV-04. Unit identity and stability
>
> - **Gate:** C, `dev check`, one file per row, using the template from the README.
> - **Tests:** `Unit` laws, and stability under an empty expansion.
>
> | Setup | `S` | `T` | Spec | Result |
> |---|---|---|---|---|
> | | `Tuple<>` | `Unit` | yes | not run |
> | | `()` | `Unit` | yes | not run |
> | `type T<*P> = Tuple<*P>` | `T<>` | `Unit` | yes | not run |
> | `type Q<*P> = Pack<*P>` | `Q<>` | `Unit` | no | not run |
> | `type Q<*P> = Pack<*P>` | `Q<>` | `Pack<>` | yes | not run |
> | | `Unit` | `(*: Int)` | yes | not run |
> | | `Unit` | `(...)` | yes | not run |
> | | `Pack<>` | `Pack<*: Int>` | yes | not run |
> | | `{}` | `Unit` | no | not run |
> | | `Unit` | `{ ... }` | no | not run |
>
</blockquote>

### NV-04 — [row] Tuple<> <: Unit

- Gate: C, dev check; block `NV04-01` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Tuple<>) -> Unit { s } }
```

- `telos check` exit 0 (4.5s).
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
(empty)
````


### NV-04 — [row] () <: Unit

- Gate: C, dev check; block `NV04-02` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: ()) -> Unit { s } }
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
(empty)
````


### NV-04 — [row] T<> <: Unit

- Gate: C, dev check; block `NV04-03` (spec line 0).
- Source (`main.telos`):

```telos
type T<*P> = Tuple<*P>
class Probe { Self.check(_ s: T<>) -> Unit { s } }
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

- `telos compile` exit 4.

### NV-04 — [row] Q<> <: Unit

- Gate: C, dev check; block `NV04-04` (spec line 0).
- Source (`main.telos`):

```telos
type Q<*P> = Pack<*P>
class Probe { Self.check(_ s: Q<>) -> Unit { s } }
```

- `telos check` exit 3 (5.5s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/NV04-04/main.telos:2:46]
 2 | class Probe { Self.check(_ s: Q<>) -> Unit { s } }
   :                                              -
   :                                              `-- required `Unit`
   :                                              -
   :                                              `-- assumed `Pack<>`
   `----
  types:
    assumed    Pack<>
    required   Unit
  because:
    `Pack<>` is not assignable to `Unit`
````


### NV-04 — [row] Q<> <: Pack<>

- Gate: C, dev check; block `NV04-05` (spec line 0).
- Source (`main.telos`):

```telos
type Q<*P> = Pack<*P>
class Probe { Self.check(_ s: Q<>) -> Pack<> { s } }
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

- `telos compile` exit 4.

### NV-04 — [row] Unit <: (*: Int)

- Gate: C, dev check; block `NV04-06` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Unit) -> (*: Int) { s } }
```

- `telos check` exit 3 (3.9s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/NV04-06/main.telos:1:51]
 1 | class Probe { Self.check(_ s: Unit) -> (*: Int) { s } }
   :                                                   -
   :                                                   `-- required `(*: Int)`
   :                                                   -
   :                                                   `-- assumed `Unit`
   `----
  types:
    assumed    Unit
    required   (*: Int)
  because:
    `Unit` is not assignable to `(*: Int)`
````


### NV-04 — [row] Unit <: (...)

- Gate: C, dev check; block `NV04-07` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Unit) -> (...) { s } }
```

- `telos check` exit 3 (3.6s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/NV04-07/main.telos:1:48]
 1 | class Probe { Self.check(_ s: Unit) -> (...) { s } }
   :                                                -
   :                                                `-- required `(*:, **:)`
   :                                                -
   :                                                `-- assumed `Unit`
   `----
  types:
    assumed    Unit
    required   (*:, **:)
  because:
    `Unit` is not assignable to `(*:, **:)`
````


### NV-04 — [row] Pack<> <: Pack<*: Int>

- Gate: C, dev check; block `NV04-08` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<>) -> Pack<*: Int> { s } }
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
- `telos run` exit 0 (4.4s).
- run stdout:

````text
(empty)
````


### NV-04 — [row] {} <: Unit

- Gate: C, dev check; block `NV04-09` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {}) -> Unit { s } }
```

- `telos check` exit 3 (5.4s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/NV04-09/main.telos:1:45]
 1 | class Probe { Self.check(_ s: {}) -> Unit { s } }
   :                                             -
   :                                             `-- required `Unit`
   :                                             -
   :                                             `-- assumed `{}`
   `----
  types:
    assumed    {}
    required   Unit
  because:
    `{}` is not assignable to `Unit`
````


### NV-04 — [row] Unit <: { ... }

- Gate: C, dev check; block `NV04-10` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Unit) -> { ... } { s } }
```

- `telos check` exit 3 (3.7s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/NV04-10/main.telos:1:50]
 1 | class Probe { Self.check(_ s: Unit) -> { ... } { s } }
   :                                                  -
   :                                                  `-- required `{**[Int | Bool | String | Symbol]: ...}`
   :                                                  -
   :                                                  `-- assumed `Unit`
   `----
  types:
    assumed    Unit
    required   {**[Int | Bool | String | Symbol]: ...}
  because:
    `Unit` is not assignable to `{**[Int | Bool | String | Symbol]: ...}`
````


