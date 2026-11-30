# Evidence: 04-lane-subtyping.md

Source spec: `docs/work/history/buildwork/probes/04-lane-subtyping.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| LS-03 | C, `dev check` and `dev run` | 04_LS-03_1 | 0 | — | 0 | true ⏎ true ⏎ true ⏎ true |
| LS-03 | C, `dev check` and `dev run` | 04_LS-03_2 | 0 | — | 0 | — |
| LS-01 | C, dev check | LS01-01 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-02 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-03 | 0 | — | 0 | — |
| LS-01 | C, dev check | LS01-04 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-05 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-06 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-07 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-08 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-09 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-10 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| LS-01 | C, dev check | LS01-11 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-02 | C, dev check | LS02-01 | 0 | — | 0 | — |
| LS-02 | C, dev check | LS02-02 | 0 | — | 0 | — |
| LS-02 | C, dev check | LS02-03 | 0 | — | 0 | — |
| LS-02 | C, dev check | LS02-04 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-02 | C, dev check | LS02-05 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-02 | C, dev check | LS02-06 | 0 | — | 0 | — |
| LS-02 | C, dev check | LS02-07 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-02 | C, dev check | LS02-08 | 0 | — | 0 | — |
| LS-02 | C, dev check | LS02-09 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-02 | C, dev check | LS02-10 | 0 | — | 0 | — |
| LS-02 | C, dev check | LS02-11 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-03 | C, dev check | LS03-01 | 0 | — | 0 | — |
| LS-03 | C, dev check | LS03-02 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-03 | C, dev check | LS03-03 | 0 | — | 0 | — |
| LS-03 | C, dev check | LS03-04 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-03 | C, dev check | LS03-05 | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-03 | C, dev check | LS03-06 | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-01a | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-01b | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-01c | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-02a | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-02b | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-02c | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-03a | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-03b | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-03c | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-04a | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-04b | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-04c | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-05a | 0 | — | 0 | — |
| LS-04 | C, dev check | LS04-05b | 3 | type.return.mismatch | not-run (check failed) | — |
| LS-04 | C, dev check | LS04-05c | 0 | — | 0 | — |

## Analysis

**Status: the lane relation for tuples and records is largely confirmed. Pack rows are blocked by syntax and by unexpected rejections.**

- LS-01 (Pack matrix, `class Probe { Self.check(_ s: S) -> T { s } }`; accepted = `S <: T`):
  - Accepted: row 3 `Pack<*: Int> <: Pack<***: Any>` (spec: yes).
  - Rejected, as spec: row 9 `Pack<***: ...> <: Pack<***: Any>` (spec "row 9 fails"), row 11 `Pack<*: Int> <: Pack<**: Int>`.
  - Blocked: rows 1, 4, 8, 10 (`Pack<*: ...>` / `Pack<*: Int>` in type argument position give `type.annotation.unsupported`, "generic pack contributions require an explicit `*`"); rows 2, 5, 6, 7 are parse errors at `:` inside `Pack<...>` with labels.
  - So rows 1, 6 and 8 (the cases the spec says `PACK-SUB` undersells) cannot be checked here. The row 9 failure is observed.
- LS-02 (tuple parity, with `Pack<...>` mapped to tuple spellings; mapping is in the row list in the harness):
  - Accepted: (Int, Int) <: (*: Int); (Int, x: Int) <: (*: Any, **: Any); (*: Int) <: (*: Any, **: Any); (Int,) <: (*: ...); (x: Int, y: Int) <: (x: Int, **: Int); (Int,) <: (Number,). Rejected: (*: Int) <: (Int,), (x: Int, y: Int) <: (y: Int, x: Int), (x: Int, y: Int) <: (y: Int, **: Int), (*: ..., **: ...) <: (*: Any, **: Any), and (*: Int) <: (**: Int).
  - Observed: `(*: ..., **: ...) <: (*: Any, **: Any)` **rejected**, the same as row 9 for Pack. So the Tuple side agrees with the Pack side: `...` does not subtype `Any` under the lane rule. Both sides agree with each other, which is the parity result the spec asked for.
  - `(x: Int, y: Int) <: (x: Int, **: Int)` accepted, `(x, y) <: (y, **: Int)` rejected, as the lane rule predicts.
- LS-03 (`...` against `Any`), all six rows match the spec: `(*: Any) <: (*: ...)` yes; reverse no; `{ **: Any } <: { ... }` yes; reverse no; `{ ... } <: { x?: Any, ... }` no; `{ **: Any } <: { x?: Any, ... }` yes. Runtime: see `04_LS-03_1` (`true`, `true`, `true`, `true`).
  - Note the runtime values: `(1,"a") is (*: ...)` and `{x:1} is { ... }` are both `true`, so the inhabitants do agree. The static gap remains (LS-03 rows 1-2).
- LS-04 (record matrix): all triples satisfy transitivity. The row 5 `A <: C` (`{x: Int} <: {x: Int, y?: String, ...}`) is accepted, although the spec marks it n/a.
- LS-05 (property test) not written (desk plan only).
- LS-06 (callable vs pack) not run; `(*: Int) -> Int` spelling is rejected in parameter position (see 02 CS-06), so the row cannot be expressed.

## Per-probe evidence

<!-- spec section LS-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### LS-03. `...` against `Any`
>
> - **Gate:** C, `dev check` and `dev run`
> - **Tests:** static non-equivalence against runtime agreement, and any other
>   observable difference.
>
> Subtype rows, one file each, using the template:
>
> | `S` | `T` | Spec | Result |
> |---|---|---|---|
> | `(*: Any)` | `(*: ...)` | yes | not run |
> | `(*: ...)` | `(*: Any)` | no | not run |
> | `{ **: Any }` | `{ ... }` | yes | not run |
> | `{ ... }` | `{ **: Any }` | no | not run |
> | `{ ... }` | `{ x?: Any, ... }` | no (T0711) | not run |
> | `{ **: Any }` | `{ x?: Any, ... }` | yes (T0711) | not run |
>
> Runtime:
>
> ```telos
> let t = (1, "a")
> System.print(t is (*: Any))
> System.print(t is (*: ...))
> System.print({x: 1} is { **: Any })
> System.print({x: 1} is { ... })
> ```
>
> Projection:
>
> ```telos
> class Probe {
>   Self.a(_ x: (*: Any)::Element) -> Any { x }
>   Self.b(_ x: (*: ...)::Element) -> Any { x }
> }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Inhabitants agree, only `Element` differs | Normalize `...` to `Any`, or give `Element` a value and drop the distinction. |
> | A real value separates them | Record the value. The candidate fails. |
>
</blockquote>

### LS-03 — `...` against `Any`

- Gate: C, `dev check` and `dev run`; block `04_LS-03_1` (spec line 108).
- Source (`main.telos`):

```telos
let t = (1, "a")
System.print(t is (*: Any))
System.print(t is (*: ...))
System.print({x: 1} is { **: Any })
System.print({x: 1} is { ... })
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
true
true
true
true
````


### LS-03 — `...` against `Any`

- Gate: C, `dev check` and `dev run`; block `04_LS-03_2` (spec line 118).
- Source (`main.telos`):

```telos
class Probe {
  Self.a(_ x: (*: Any)::Element) -> Any { x }
  Self.b(_ x: (*: ...)::Element) -> Any { x }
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

- `telos compile` exit 0.
- `telos run` exit 0 (4.2s).
- run stdout:

````text
(empty)
````


<!-- spec section LS-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### LS-01. Pack matrix
>
> - **Gate:** C, `dev check`, one file per row, using the template from the README.
> - **Tests:** implemented behavior against `PACK-SUB` and the lane rule.
>
> | # | `S` | `T` | Lane rule | `PACK-SUB` | Result |
> |---|---|---|---|---|---|
> | 1 | `Pack<Int, Int>` | `Pack<*: Int>` | yes | not derivable | not run |
> | 2 | `Pack<Int, x: Int>` | `Pack<***: Any>` | yes | yes | not run |
> | 3 | `Pack<*: Int>` | `Pack<***: Any>` | yes | yes | not run |
> | 4 | `Pack<*: Int>` | `Pack<Int>` | no | no | not run |
> | 5 | `Pack<x: Int, y: Int>` | `Pack<y: Int, x: Int>` | no | no | not run |
> | 6 | `Pack<x: Int, y: Int>` | `Pack<x: Int, **: Int>` | yes | not derivable | not run |
> | 7 | `Pack<x: Int, y: Int>` | `Pack<y: Int, **: Int>` | no | no | not run |
> | 8 | `Pack<Int>` | `Pack<*: ...>` | yes | not derivable | not run |
> | 9 | `Pack<***: ...>` | `Pack<***: Any>` | **no** | **yes** | not run |
> | 10 | `Pack<Int>` | `Pack<Number>` | yes | yes | not run |
> | 11 | `Pack<*: Int>` | `Pack<**: Int>` | no | no | not run |
>
> | Outcome | Meaning |
> |---|---|
> | Rows 1, 6, 8 hold | `PACK-SUB` undersells the code. Replace it with the lane rule. |
> | Row 9 fails | `AnyMessage` over `Pack<***: Any>` misses `Pack<***: ...>`. Read with LS-03. |
>
</blockquote>

### LS-01 — [row] Pack<Int, Int> <: Pack<*: Int>

- Gate: C, dev check; block `LS01-01` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<Int, Int>) -> Pack<*: Int> { s } }
```

- `telos check` exit 3 (4.0s).
- check stderr:

````text
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/LS01-01/main.telos:1:31]
 1 | class Probe { Self.check(_ s: Pack<Int, Int>) -> Pack<*: Int> { s } }
   :                               --------------
   :                               `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
````


### LS-01 — [row] Pack<Int, x: Int> <: Pack<***: Any>

- Gate: C, dev check; block `LS01-02` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<Int, x: Int>) -> Pack<***: Any> { s } }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `:`
    expected: ">"
  context: source: <scratch>/pkg/LS01-02/main.telos
````


### LS-01 — [row] Pack<*: Int> <: Pack<***: Any>

- Gate: C, dev check; block `LS01-03` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<*: Int>) -> Pack<***: Any> { s } }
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
- `telos run` exit 0 (3.1s).
- run stdout:

````text
(empty)
````


### LS-01 — [row] Pack<*: Int> <: Pack<Int>

- Gate: C, dev check; block `LS01-04` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<*: Int>) -> Pack<Int> { s } }
```

- `telos check` exit 3 (3.6s).
- check stderr:

````text
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/LS01-04/main.telos:1:48]
 1 | class Probe { Self.check(_ s: Pack<*: Int>) -> Pack<Int> { s } }
   :                                                ---------
   :                                                `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
````


### LS-01 — [row] Pack<x: Int, y: Int> <: Pack<y: Int, x: Int>

- Gate: C, dev check; block `LS01-05` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<x: Int, y: Int>) -> Pack<y: Int, x: Int> { s } }
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `:`
    expected: ">"
  context: source: <scratch>/pkg/LS01-05/main.telos
````


### LS-01 — [row] Pack<x: Int, y: Int> <: Pack<x: Int, **: Int>

- Gate: C, dev check; block `LS01-06` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<x: Int, y: Int>) -> Pack<x: Int, **: Int> { s } }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `:`
    expected: ">"
  context: source: <scratch>/pkg/LS01-06/main.telos
````


### LS-01 — [row] Pack<x: Int, y: Int> <: Pack<y: Int, **: Int>

- Gate: C, dev check; block `LS01-07` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<x: Int, y: Int>) -> Pack<y: Int, **: Int> { s } }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `:`
    expected: ">"
  context: source: <scratch>/pkg/LS01-07/main.telos
````


### LS-01 — [row] Pack<Int> <: Pack<*: ...>

- Gate: C, dev check; block `LS01-08` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<Int>) -> Pack<*: ...> { s } }
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/LS01-08/main.telos:1:31]
 1 | class Probe { Self.check(_ s: Pack<Int>) -> Pack<*: ...> { s } }
   :                               ---------
   :                               `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
````


### LS-01 — [row] Pack<***: ...> <: Pack<***: Any>

- Gate: C, dev check; block `LS01-09` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<***: ...>) -> Pack<***: Any> { s } }
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS01-09/main.telos:1:67]
 1 | class Probe { Self.check(_ s: Pack<***: ...>) -> Pack<***: Any> { s } }
   :                                                                   -
   :                                                                   `-- required `Pack<*: Any, **: Any>`
   :                                                                   -
   :                                                                   `-- assumed `Pack<*:, **:>`
   `----
  types:
    assumed    Pack<*:, **:>
    required   Pack<*: Any, **: Any>
  because:
    `Pack<*:, **:>` is not assignable to `Pack<*: Any, **: Any>`
````


### LS-01 — [row] Pack<Int> <: Pack<Number>

- Gate: C, dev check; block `LS01-10` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<Int>) -> Pack<Number> { s } }
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/LS01-10/main.telos:1:31]
 1 | class Probe { Self.check(_ s: Pack<Int>) -> Pack<Number> { s } }
   :                               ---------
   :                               `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
error[type.annotation.unsupported]: generic pack contributions require an explicit `*`, `**`, or `***` expansion
   +-[<scratch>/pkg/LS01-10/main.telos:1:45]
 1 | class Probe { Self.check(_ s: Pack<Int>) -> Pack<Number> { s } }
   :                                             ------------
   :                                             `-- generic pack contributions require an explicit `*`, `**`, or `***` expansion
   `----
````


### LS-01 — [row] Pack<*: Int> <: Pack<**: Int>

- Gate: C, dev check; block `LS01-11` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: Pack<*: Int>) -> Pack<**: Int> { s } }
```

- `telos check` exit 3 (3.5s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS01-11/main.telos:1:64]
 1 | class Probe { Self.check(_ s: Pack<*: Int>) -> Pack<**: Int> { s } }
   :                                                                -
   :                                                                `-- required `Pack<**: Int>`
   :                                                                -
   :                                                                `-- assumed `Pack<*: Int>`
   `----
  types:
    assumed    Pack<*: Int>
    required   Pack<**: Int>
  because:
    `Pack<*: Int>` is not assignable to `Pack<**: Int>`
````


<!-- spec section LS-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### LS-02. Tuple parity
>
> - **Gate:** C, `dev check`
> - **Tests:** the same 11 rows with `Pack<...>` written as `(...)`. Results must match
>   LS-01. `(Int,)` stands for `Pack<Int>`.
> - **Why:** it pins "one lane relation" before anything depends on it.
>
> Result: not run.
>
</blockquote>

### LS-02 — [row] (Int, Int) <: (*: Int)

- Gate: C, dev check; block `LS02-01` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (Int, Int)) -> (*: Int) { s } }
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
(empty)
````


### LS-02 — [row] (Int, x: Int) <: (*: Any, **: Any)

- Gate: C, dev check; block `LS02-02` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (Int, x: Int)) -> (*: Any, **: Any) { s } }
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


### LS-02 — [row] (*: Int) <: (*: Any, **: Any)

- Gate: C, dev check; block `LS02-03` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (*: Int)) -> (*: Any, **: Any) { s } }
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
- `telos run` exit 0 (3.1s).
- run stdout:

````text
(empty)
````


### LS-02 — [row] (*: Int) <: (Int,)

- Gate: C, dev check; block `LS02-04` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (*: Int)) -> (Int,) { s } }
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS02-04/main.telos:1:53]
 1 | class Probe { Self.check(_ s: (*: Int)) -> (Int,) { s } }
   :                                                     -
   :                                                     `-- required `(Int)`
   :                                                     -
   :                                                     `-- assumed `(*: Int)`
   `----
  types:
    assumed    (*: Int)
    required   (Int)
  because:
    `(*: Int)` is not assignable to `(Int)`
````


### LS-02 — [row] (x: Int, y: Int) <: (y: Int, x: Int)

- Gate: C, dev check; block `LS02-05` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (x: Int, y: Int)) -> (y: Int, x: Int) { s } }
```

- `telos check` exit 3 (4.7s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS02-05/main.telos:1:71]
 1 | class Probe { Self.check(_ s: (x: Int, y: Int)) -> (y: Int, x: Int) { s } }
   :                                                                       -
   :                                                                       `-- required `(y: Int, x: Int)`
   :                                                                       -
   :                                                                       `-- assumed `(x: Int, y: Int)`
   `----
  types:
    assumed    (x: Int, y: Int)
    required   (y: Int, x: Int)
  because:
    `(x: Int, y: Int)` is not assignable to `(y: Int, x: Int)`
````


### LS-02 — [row] (x: Int, y: Int) <: (x: Int, **: Int)

- Gate: C, dev check; block `LS02-06` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (x: Int, y: Int)) -> (x: Int, **: Int) { s } }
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
- `telos run` exit 0 (3.9s).
- run stdout:

````text
(empty)
````


### LS-02 — [row] (x: Int, y: Int) <: (y: Int, **: Int)

- Gate: C, dev check; block `LS02-07` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (x: Int, y: Int)) -> (y: Int, **: Int) { s } }
```

- `telos check` exit 3 (4.2s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS02-07/main.telos:1:72]
 1 | class Probe { Self.check(_ s: (x: Int, y: Int)) -> (y: Int, **: Int) { s } }
   :                                                                        -
   :                                                                        `-- required `(y: Int, **: Int)`
   :                                                                        -
   :                                                                        `-- assumed `(x: Int, y: Int)`
   `----
  types:
    assumed    (x: Int, y: Int)
    required   (y: Int, **: Int)
  because:
    `(x: Int, y: Int)` is not assignable to `(y: Int, **: Int)`
````


### LS-02 — [row] (Int,) <: (*: ...)

- Gate: C, dev check; block `LS02-08` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (Int,)) -> (*: ...) { s } }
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
(empty)
````


### LS-02 — [row] (*: ..., **: ...) <: (*: Any, **: Any)

- Gate: C, dev check; block `LS02-09` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (*: ..., **: ...)) -> (*: Any, **: Any) { s } }
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS02-09/main.telos:1:73]
 1 | class Probe { Self.check(_ s: (*: ..., **: ...)) -> (*: Any, **: Any) { s } }
   :                                                                         -
   :                                                                         `-- required `(*: Any, **: Any)`
   :                                                                         -
   :                                                                         `-- assumed `(*:, **:)`
   `----
  types:
    assumed    (*:, **:)
    required   (*: Any, **: Any)
  because:
    `(*:, **:)` is not assignable to `(*: Any, **: Any)`
````


### LS-02 — [row] (Int,) <: (Number,)

- Gate: C, dev check; block `LS02-10` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (Int,)) -> (Number,) { s } }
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
(empty)
````


### LS-02 — [row] (*: Int) <: (**: Int)

- Gate: C, dev check; block `LS02-11` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (*: Int)) -> (**: Int) { s } }
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS02-11/main.telos:1:56]
 1 | class Probe { Self.check(_ s: (*: Int)) -> (**: Int) { s } }
   :                                                        -
   :                                                        `-- required `(**: Int)`
   :                                                        -
   :                                                        `-- assumed `(*: Int)`
   `----
  types:
    assumed    (*: Int)
    required   (**: Int)
  because:
    `(*: Int)` is not assignable to `(**: Int)`
````


### LS-03 — [row] (*: Any) <: (*: ...)

- Gate: C, dev check; block `LS03-01` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (*: Any)) -> (*: ...) { s } }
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
(empty)
````


### LS-03 — [row] (*: ...) <: (*: Any)

- Gate: C, dev check; block `LS03-02` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: (*: ...)) -> (*: Any) { s } }
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS03-02/main.telos:1:55]
 1 | class Probe { Self.check(_ s: (*: ...)) -> (*: Any) { s } }
   :                                                       -
   :                                                       `-- required `(*: Any)`
   :                                                       -
   :                                                       `-- assumed `(*:)`
   `----
  types:
    assumed    (*:)
    required   (*: Any)
  because:
    `(*:)` is not assignable to `(*: Any)`
````


### LS-03 — [row] { **: Any } <: { ... }

- Gate: C, dev check; block `LS03-03` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: { **: Any }) -> { ... } { s } }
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
- `telos run` exit 0 (3.2s).
- run stdout:

````text
(empty)
````


### LS-03 — [row] { ... } <: { **: Any }

- Gate: C, dev check; block `LS03-04` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: { ... }) -> { **: Any } { s } }
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS03-04/main.telos:1:57]
 1 | class Probe { Self.check(_ s: { ... }) -> { **: Any } { s } }
   :                                                         -
   :                                                         `-- required `{**[Int | Bool | String | Symbol]: Any}`
   :                                                         -
   :                                                         `-- assumed `{**[Int | Bool | String | Symbol]: ...}`
   `----
  types:
    assumed    {**[Int | Bool | String | Symbol]: ...}
    required   {**[Int | Bool | String | Symbol]: Any}
  because:
    `{**[Int | Bool | String | Symbol]: ...}` is not assignable to `{**[Int | Bool | String | Symbol]: Any}`
````


### LS-03 — [row] { ... } <: { x?: Any, ... }

- Gate: C, dev check; block `LS03-05` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: { ... }) -> { x?: Any, ... } { s } }
```

- `telos check` exit 3 (3.6s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS03-05/main.telos:1:62]
 1 | class Probe { Self.check(_ s: { ... }) -> { x?: Any, ... } { s } }
   :                                                              -
   :                                                              `-- required `{x?: Any, **[Int | Bool | String | Symbol]: ...}`
   :                                                              -
   :                                                              `-- assumed `{**[Int | Bool | String | Symbol]: ...}`
   `----
  types:
    assumed    {**[Int | Bool | String | Symbol]: ...}
    required   {x?: Any, **[Int | Bool | String | Symbol]: ...}
  because:
    `{**[Int | Bool | String | Symbol]: ...}` is not assignable to `{x?: Any, **[Int | Bool | String | Symbol]: ...}`
````


### LS-03 — [row] { **: Any } <: { x?: Any, ... }

- Gate: C, dev check; block `LS03-06` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: { **: Any }) -> { x?: Any, ... } { s } }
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
- `telos run` exit 0 (3.7s).
- run stdout:

````text
(empty)
````


<!-- spec section LS-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### LS-04. Record matrix and transitivity
>
> - **Gate:** C, `dev check`
> - **Tests:** each triple must satisfy: if the first two rows hold, the third must.
>
> | `A` | `B` | `C` | `A<:B` | `B<:C` | Then `A<:C` | Result |
> |---|---|---|---|---|---|---|
> | `{}` | `{x?: Int}` | `{x?: Int, ...}` | yes | yes | yes | not run |
> | `{x: Int}` | `{x?: Int}` | `{x?: Number}` | yes | yes | yes | not run |
> | `{x: Int, **: String}` | `{**: Int \| String}` | `{x?: Int \| String, ...}` | yes | yes | yes | not run |
> | `{x: Int, y: String}` | `{x: Int, ...}` | `{...}` | yes | yes | yes | not run |
> | `{x: Int}` | `{x: Int, ...}` | `{x: Int, y?: String, ...}` | yes | no | n/a | not run |
>
> Result: not run.
>
</blockquote>

### LS-04 — [row] {} <: {x?: Int}

- Gate: C, dev check; block `LS04-01a` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {}) -> {x?: Int} { s } }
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
- `telos run` exit 0 (3.2s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {x?: Int} <: {x?: Int, ...}

- Gate: C, dev check; block `LS04-01b` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x?: Int}) -> {x?: Int, ...} { s } }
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
- `telos run` exit 0 (3.4s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {} <: {x?: Int, ...}

- Gate: C, dev check; block `LS04-01c` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {}) -> {x?: Int, ...} { s } }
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
- `telos run` exit 0 (3.6s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {x: Int} <: {x?: Int}

- Gate: C, dev check; block `LS04-02a` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int}) -> {x?: Int} { s } }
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
- `telos run` exit 0 (3.5s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {x?: Int} <: {x?: Number}

- Gate: C, dev check; block `LS04-02b` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x?: Int}) -> {x?: Number} { s } }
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

- `telos compile` exit 0.
- `telos run` exit 0 (3.6s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {x: Int} <: {x?: Number}

- Gate: C, dev check; block `LS04-02c` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int}) -> {x?: Number} { s } }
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
- `telos run` exit 0 (3.4s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {x: Int, **: String} <: {**: Int | String}

- Gate: C, dev check; block `LS04-03a` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int, **: String}) -> {**: Int | String} { s } }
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
- `telos run` exit 0 (3.8s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {**: Int | String} <: {x?: Int | String, ...}

- Gate: C, dev check; block `LS04-03b` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {**: Int | String}) -> {x?: Int | String, ...} { s } }
```

- `telos check` exit 0 (4.6s).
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
(empty)
````


### LS-04 — [row] {x: Int, **: String} <: {x?: Int | String, ...}

- Gate: C, dev check; block `LS04-03c` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int, **: String}) -> {x?: Int | String, ...} { s } }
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
- `telos run` exit 0 (3.2s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {x: Int, y: String} <: {x: Int, ...}

- Gate: C, dev check; block `LS04-04a` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int, y: String}) -> {x: Int, ...} { s } }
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
(empty)
````


### LS-04 — [row] {x: Int, ...} <: {...}

- Gate: C, dev check; block `LS04-04b` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int, ...}) -> {...} { s } }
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
- `telos run` exit 0 (3.2s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {x: Int, y: String} <: {...}

- Gate: C, dev check; block `LS04-04c` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int, y: String}) -> {...} { s } }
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
(empty)
````


### LS-04 — [row] {x: Int} <: {x: Int, ...}

- Gate: C, dev check; block `LS04-05a` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int}) -> {x: Int, ...} { s } }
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
- `telos run` exit 0 (3.2s).
- run stdout:

````text
(empty)
````


### LS-04 — [row] {x: Int, ...} <: {x: Int, y?: String, ...}

- Gate: C, dev check; block `LS04-05b` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int, ...}) -> {x: Int, y?: String, ...} { s } }
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/LS04-05b/main.telos:1:77]
 1 | ...robe { Self.check(_ s: {x: Int, ...}) -> {x: Int, y?: String, ...} { s } }
   :                                                                          -
   :                                                                          `-- required `{x: Int, y?: String, **[Int | Bool | String | Symbol]: ...}`
   :                                                                          -
   :                                                                          `-- assumed `{x: Int, **[Int | Bool | String | Symbol]: ...}`
   `----
  types:
    assumed    {x: Int, **[Int | Bool | String | Symbol]: ...}
    required   {x: Int, y?: String, **[Int | Bool | String | Symbol]: ...}
  because:
    `{x: Int, **[Int | Bool | String | Symbol]: ...}` is not assignable to `{x: Int, y?: String, **[Int | Bool | String | Symbol]: ...}`
````


### LS-04 — [row] {x: Int} <: {x: Int, y?: String, ...}

- Gate: C, dev check; block `LS04-05c` (spec line 0).
- Source (`main.telos`):

```telos
class Probe { Self.check(_ s: {x: Int}) -> {x: Int, y?: String, ...} { s } }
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
(empty)
````


