# Evidence: 09-records-and-rows.md

Source spec: `docs/work/history/buildwork/probes/09-records-and-rows.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| RR-01 | C, `dev run` | 09_RR-01_1 | 0 | — | 0 | true ⏎ true ⏎ #x ⏎ #y ⏎ #x ⏎ #y ⏎ {#x: 1, #y: 2} ⏎ {#y: 2, #x: 1} |
| RR-02 | C, `dev run` | 09_RR-02_1 | 0 | — | 0 | Record ⏎ Map |
| RR-02 | C, `dev run` | 09_RR-02_2 | 0 | — | 0 | <Record> |
| RR-02 | C, `dev run` | 09_RR-02_3 | 0 | — | 0 | Array |
| RR-03 | C, `dev check` | 09_RR-03_1 | 0 | — | 0 | — |
| RR-03 | C, `dev check` | 09_RR-03_2 | 3 | type.kind.expected_type | not-run (check failed) | — |
| RR-03 | C, `dev check` | 09_RR-03_3 | 3 | type.kind.expected_type | not-run (check failed) | — |
| RR-04 | C, `dev check` | 09_RR-04_1 | 3 | type.record.row_inference_underconstrained, type.record.row_lacks_violation | not-run (check failed) | — |
| RR-06 | C, static evaluation in `dev check` | 09_RR-06_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| RR-07 | C, both modes | 09_RR-07_1 | 3 | type.record.duplicate_field | not-run (check failed) | — |
| RR-07 | C, both modes | 09_RR-07_2 | 3 | type.record.duplicate_field | not-run (check failed) | — |
| RR-08 | C, `dev check` | 09_RR-08_1 | 0 | — | 0 | — |
| RR-08 | C, `dev check` | 09_RR-08_2 | 0 | — | 0 | — |

## Analysis

**Status: record order is observable (spec says it is not). `**`-classification and literal spelling claims partly confirmed.**

- RR-01 (order observable): `{x: 1, y: 2} == {y: 2, x: 1}` is `true` and hashes are equal, but `keyAt(0)` gives `#x` for one and `#y` for the other, `labelAt(0)` likewise, and `Map.from(...)` prints in insertion order (`{#x: 1, #y: 2}` vs `{#y: 2, #x: 1}`). So equal values are not interchangeable under index-based access. This contradicts `structural-products.md:412` and supports the spec's own candidate (canonical order for index access).
- RR-02 (literal classes): `{a: 1}.class` is `Record`, `Map { a: 1 }.class` is `Map`, `{}` prints `<Record>`, and `[1, 2].class` is `Array`. So `[a, b]` is an `Array`, not a `List` (`collection-literals.md:13` says List). This is a doc/code disagreement to record.
- RR-03 (`**`-binder classification): `{ item: Int, **R }` as a parameter and as a return type is accepted (exit 0). `Pack<**L>` as a parameter type is rejected with `type constructor used where a proper type is required`. The third case (both uses on one `R`) is rejected for the same kind of reason, not with a conflict diagnostic. So use-based classification exists for records but Pack's labeled binder is not accepted at all in this position. The "clear diagnostic" required by the spec is not produced.
- RR-04 (lacks): rejected with `record row is underconstrained` plus `record row contains a forbidden field`. Required outcome.
- RR-05, RR-P1: B(surfaces) or desk; not run.
- RR-06: `**[String]: Int` key domain is a parse error at `const`. Not tested.
- RR-07 (spread collisions): `{a: 1, **{a: 2}}` and `{**{a: 1}, **{a: 2}}` both rejected at check with `type.record.duplicate_field`. Required outcome. (Compare PC-12, which passes check and fails at runtime with `DuplicateProductLabel`: the two paths differ.)
- RR-08 (retired names): `data A<***Es: CompleteTypePack>` and `data B<**Fs: RecordFields>` are **accepted** (exit 0). The spec expected `domain.retired-pack-kind` / `domain.retired-row-kind`. Retirement diagnostics are not enforced for user code.

## Per-probe evidence

<!-- spec section RR-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RR-01. Observable order
>
> - **Gate:** C, `dev run`
> - **Tests:** whether equal records differ observably.
> - **Required:** `true`, `true`, then two equal keys, two equal labels, two equal strings.
>
> ```telos
> let a = {x: 1, y: 2}
> let b = {y: 2, x: 1}
> System.print(a == b)
> System.print(a.hash == b.hash)
> System.print(a.keyAt(0))
> System.print(b.keyAt(0))
> System.print(a.labelAt(0))
> System.print(b.labelAt(0))
> System.print(Map.from(a).toString)
> System.print(Map.from(b).toString)
> ```
>
> Result: not run.
>
</blockquote>

### RR-01 — Observable order

- Gate: C, `dev run`; block `09_RR-01_1` (spec line 66).
- Source (`main.telos`):

```telos
let a = {x: 1, y: 2}
let b = {y: 2, x: 1}
System.print(a == b)
System.print(a.hash == b.hash)
System.print(a.keyAt(0))
System.print(b.keyAt(0))
System.print(a.labelAt(0))
System.print(b.labelAt(0))
System.print(Map.from(a).toString)
System.print(Map.from(b).toString)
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
- `telos run` exit 0 (3.3s).
- run stdout:

````text
true
true
#x
#y
#x
#y
{#x: 1, #y: 2}
{#y: 2, #x: 1}
````


<!-- spec section RR-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RR-02. Literal forms
>
> - **Gate:** C, `dev run`
> - **Tests:** which spec reflects the code.
> - **Prediction from fixtures:** `Record`, then `Map`, then a block or a closure.
>
> ```telos
> System.print({a: 1}.class)
> System.print(Map { a: 1 }.class)
> ```
>
> ```telos
> let e = {}
> System.print(e)
> ```
>
> ```telos
> let l = [1, 2]
> System.print(l.class)
> ```
>
> Result: not run.
>
</blockquote>

### RR-02 — Literal forms

- Gate: C, `dev run`; block `09_RR-02_1` (spec line 87).
- Source (`main.telos`):

```telos
System.print({a: 1}.class)
System.print(Map { a: 1 }.class)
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
Record
Map
````


### RR-02 — Literal forms

- Gate: C, `dev run`; block `09_RR-02_2` (spec line 92).
- Source (`main.telos`):

```telos
let e = {}
System.print(e)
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
- `telos run` exit 0 (3.3s).
- run stdout:

````text
<Record>
````


### RR-02 — Literal forms

- Gate: C, `dev run`; block `09_RR-02_3` (spec line 97).
- Source (`main.telos`):

```telos
let l = [1, 2]
System.print(l.class)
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
- `telos run` exit 0 (3.2s).
- run stdout:

````text
Array
````


<!-- spec section RR-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RR-03. Classifying a `**` binder
>
> - **Gate:** C, `dev check`
> - **Tests:** classification by use, and a conflict between uses.
> - **Required:** the first two accepted, the third rejected with a clear diagnostic.
>
> ```telos
> class C { Self.a<**R>(_ x: { item: Int, **R }) -> { item: Int, **R } { x } }
> ```
>
> ```telos
> class C { Self.b<**L>(_ x: Pack<**L>) -> Pack<**L> { x } }
> ```
>
> ```telos
> class C { Self.c<**R>(_ x: { item: Int, **R }, _ y: Pack<**R>) -> Int { 0 } }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Third accepted | One binder denotes two domains. A soundness hole for `DOM-CLASSIFY`. |
> | All as required | Use-based inference works. Specify it, then extend it to selector rows. |
>
> Result: not run.
>
</blockquote>

### RR-03 — Classifying a `**` binder

- Gate: C, `dev check`; block `09_RR-03_1` (spec line 110).
- Source (`main.telos`):

```telos
class C { Self.a<**R>(_ x: { item: Int, **R }) -> { item: Int, **R } { x } }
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


### RR-03 — Classifying a `**` binder

- Gate: C, `dev check`; block `09_RR-03_2` (spec line 114).
- Source (`main.telos`):

```telos
class C { Self.b<**L>(_ x: Pack<**L>) -> Pack<**L> { x } }
```

- `telos check` exit 3 (3.8s).
- check stderr:

````text
error[type.kind.expected_type]: type constructor used where a proper type is required
   +-[<scratch>/pkg/09_RR-03_2/main.telos:1:35]
 1 | class C { Self.b<**L>(_ x: Pack<**L>) -> Pack<**L> { x } }
   :                                   -
   :                                   `-- record-row generic binding cannot be used as an ordinary type
   `----
error[type.kind.expected_type]: type constructor used where a proper type is required
   +-[<scratch>/pkg/09_RR-03_2/main.telos:1:49]
 1 | class C { Self.b<**L>(_ x: Pack<**L>) -> Pack<**L> { x } }
   :                                                 -
   :                                                 `-- record-row generic binding cannot be used as an ordinary type
   `----
````


### RR-03 — Classifying a `**` binder

- Gate: C, `dev check`; block `09_RR-03_3` (spec line 118).
- Source (`main.telos`):

```telos
class C { Self.c<**R>(_ x: { item: Int, **R }, _ y: Pack<**R>) -> Int { 0 } }
```

- `telos check` exit 3 (3.7s).
- check stderr:

````text
error[type.kind.expected_type]: type constructor used where a proper type is required
   +-[<scratch>/pkg/09_RR-03_3/main.telos:1:60]
 1 | class C { Self.c<**R>(_ x: { item: Int, **R }, _ y: Pack<**R>) -> Int { 0 } }
   :                                                            -
   :                                                            `-- record-row generic binding cannot be used as an ordinary type
   `----
````


<!-- spec section RR-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RR-04. Lacks at instantiation
>
> - **Gate:** C, `dev check`
> - **Tests:** row collision is caught through the solver's lacks constraint
>   (`telos-semantic/src/types/row_solver.rs:241`), not by last-write-wins.
> - **Required:** rejected, since `R` would have to contain `tag`.
>
> ```telos
> class C {
>   Self.tagged<**R>(_ value: { name: String, **R }) -> { name: String, tag: String, **R } {
>     { **value, tag: "entity" }
>   }
>   Self.run() -> Unit { C.tagged({ name: "a", tag: 1 }) }
> }
> ```
>
> Result: not run.
>
</blockquote>

### RR-04 — Lacks at instantiation

- Gate: C, `dev check`; block `09_RR-04_1` (spec line 136).
- Source (`main.telos`):

```telos
class C {
  Self.tagged<**R>(_ value: { name: String, **R }) -> { name: String, tag: String, **R } {
    { **value, tag: "entity" }
  }
  Self.run() -> Unit { C.tagged({ name: "a", tag: 1 }) }
}
```

- `telos check` exit 3 (4.4s).
- check stderr:

````text
error[type.record.row_inference_underconstrained]: record row is underconstrained
   +-[<scratch>/pkg/09_RR-04_1/main.telos:5:24]
 5 |   Self.run() -> Unit { C.tagged({ name: "a", tag: 1 }) }
   :                        -------------------------------
   :                        `-- record row inference has insufficient constraints
   `----
error[type.record.row_lacks_violation]: record row contains a forbidden field
   +-[<scratch>/pkg/09_RR-04_1/main.telos:5:24]
 5 |   Self.run() -> Unit { C.tagged({ name: "a", tag: 1 }) }
   :                        -------------------------------
   :                        `-- record row cannot contain forbidden field `#tag`
   `----
  types:
    proven     class C
    inferred   {name: String, tag: String, **R}
    required   String
  inference:
    inference for generic parameters:
      conflicting constraints (4)
  because:
    selected callable `tagged(_)`
    the selected callable is an ordinary method
    its declared result is `{name: String, tag: String, **R}`
    this context requires `String` (GenericArgument)
    generic constraints have no common solution
````


<!-- spec section RR-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RR-06. Key domains in lookup
>
> - **Gate:** C, static evaluation in `dev check`
> - **Tests:** `Lookup` is "the strongest result justified by key-domain information"
>   (`structural-products.md:491`). `docs/spec/lang/typing/tuple-and-record-typing.md` doesn't
>   document `**[K]:`, though `packages/universe/src/reflection/structural.telos:102`
>   uses it.
> - **Spec prediction:** the Symbol key is `Absent` against a String-keyed tail.
>
> ```telos
> type Shape = { **[String]: Int }
> const a = (Shape::UnorderedShape)::Lookup<#x>
> const b = (Shape::UnorderedShape)::Lookup<"x">
> System.print(a)
> System.print(b)
> ```
>
> Result: not run.
>
</blockquote>

### RR-06 — Key domains in lookup

- Gate: C, static evaluation in `dev check`; block `09_RR-06_1` (spec line 173).
- Source (`main.telos`):

```telos
type Shape = { **[String]: Int }
const a = (Shape::UnorderedShape)::Lookup<#x>
const b = (Shape::UnorderedShape)::Lookup<"x">
System.print(a)
System.print(b)
```

- `telos check` exit 3 (3.0s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected "true" or "false" or "nil" or "module" or "self" or "super" or identifier or string or number or "(" or "not" or "-" or "|" or "{" before the unexpected token
  context:
    found: `const`
    expected: "true", "false", "nil", "module", "self", "super", identifier, string, number, "(", "not", "-", "|", "{"
  context: source: <scratch>/pkg/09_RR-06_1/main.telos
````


<!-- spec section RR-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RR-07. Spread collisions
>
> - **Gate:** C, both modes
> - **Tests:** "a collision ... is an error, never overwrite/last-write-wins"
>   (`structural-products.md:477-478`).
> - **Required:** both rejected.
>
> ```telos
> System.print({a: 1, **{a: 2}})
> ```
>
> ```telos
> System.print({**{a: 1}, **{a: 2}})
> ```
>
> Result: not run.
>
</blockquote>

### RR-07 — Spread collisions

- Gate: C, both modes; block `09_RR-07_1` (spec line 190).
- Source (`main.telos`):

```telos
System.print({a: 1, **{a: 2}})
```

- `telos check` exit 3 (3.6s).
- check stderr:

````text
error[type.record.duplicate_field]: record contains duplicate field
   +-[<scratch>/pkg/09_RR-07_1/main.telos:1:21]
 1 | System.print({a: 1, **{a: 2}})
   :                     --------
   :                     `-- duplicate field `#a` in record literal
   `----
````


### RR-07 — Spread collisions

- Gate: C, both modes; block `09_RR-07_2` (spec line 194).
- Source (`main.telos`):

```telos
System.print({**{a: 1}, **{a: 2}})
```

- `telos check` exit 3 (3.5s).
- check stderr:

````text
error[type.record.duplicate_field]: record contains duplicate field
   +-[<scratch>/pkg/09_RR-07_2/main.telos:1:25]
 1 | System.print({**{a: 1}, **{a: 2}})
   :                         --------
   :                         `-- duplicate field `#a` in record literal
   `----
````


<!-- spec section RR-08 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### RR-08. Retired names
>
> - **Gate:** C, `dev check`
> - **Tests:** whether user code sees the retirement diagnostics, while the Universe
>   continues to use those names.
> - **Spec prediction:** `domain.retired-pack-kind`, `domain.retired-row-kind`.
>
> ```telos
> data A<***Es: CompleteTypePack>(***Es)
> ```
>
> ```telos
> data B<**Fs: RecordFields> { **Fs }
> ```
>
> Result: not run.
>
</blockquote>

### RR-08 — Retired names

- Gate: C, `dev check`; block `09_RR-08_1` (spec line 207).
- Source (`main.telos`):

```telos
data A<***Es: CompleteTypePack>(***Es)
```

- `telos check` exit 0 (4.0s).
- check stderr:

````text
(empty)
````

- check stdout:

````text
probe 0.1.0: no errors
````

- `telos compile` exit 0.
- `telos run` exit 0 (4.5s).
- run stdout:

````text
(empty)
````


### RR-08 — Retired names

- Gate: C, `dev check`; block `09_RR-08_2` (spec line 211).
- Source (`main.telos`):

```telos
data B<**Fs: RecordFields> { **Fs }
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
- `telos run` exit 0 (3.5s).
- run stdout:

````text
(empty)
````


