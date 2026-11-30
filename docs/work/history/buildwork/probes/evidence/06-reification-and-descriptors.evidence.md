# Evidence: 06-reification-and-descriptors.md

Source spec: `docs/work/history/buildwork/probes/06-reification-and-descriptors.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| SR-01 | C, `dev run` | 06_SR-01_1 | 0 | — | 0 | true ⏎ true |
| SR-02 | C, both modes | 06_SR-02_1 | 3 | type-test.always-true, type-test.structural-test-unavailable | not-run (check failed) | — |
| SR-03 | C, both modes | 06_SR-03_1 | 3 | type-test.always-true, type-test.erased-specialization | not-run (check failed) | — |
| SR-04 | C for `==`, B(reify) for `of` | 06_SR-04_1 | 0 | — | 0 | true ⏎ true |
| SR-04 | C for `==`, B(reify) for `of` | 06_SR-04_2 | 3 | name.unresolved | not-run (check failed) | — |
| SR-07 | B(dispatch) | 06_SR-07_1 | 3 | type.annotation.unresolved, type.override.incompatible | not-run (check failed) | — |
| SR-07 | B(dispatch) | 06_SR-07_1_nw | 3 | type.annotation.unresolved, type.override.incompatible | not-run (check failed) | — |

## Analysis

_Analysis pending._

## Per-probe evidence

<!-- spec section SR-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### SR-01. Widened tuple against `is`
>
> - **Gate:** C, `dev run`
> - **Tests:** which row of the first table is real today.
> - **Prediction:** `true`, `true` by `type-tests.md`; `false`, `true` by `REIFY-CONSTRUCTION`.
>
> ```telos
> let t: (Number, Any) = (1, "a")
> System.print(t is (Int, String))
> System.print(t is (Number, Any))
> ```
>
> Result: not run.
>
</blockquote>

### SR-01 — Widened tuple against `is`

- Gate: C, `dev run`; block `06_SR-01_1` (spec line 87).
- Source (`main.telos`):

```telos
let t: (Number, Any) = (1, "a")
System.print(t is (Int, String))
System.print(t is (Number, Any))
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
true
true
````


<!-- spec section SR-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### SR-02. Structural forms at runtime
>
> - **Gate:** C, both modes
> - **Tests:** open targets are decided or diagnosed
>   (`type-test.structural-test-unavailable`, `type-tests.md:28`). `REFL-TOTAL` forbids
>   the second.
> - **Spec prediction:** `true`, `true`, `true`, `false`, `true`.
>
> ```telos
> let t = (1, "a")
> System.print(t is (Int, *: ...))
> System.print(t is (*: Any))
> System.print(t is (...))
> System.print((1, x: 2) is (*: ...))
> System.print((1, x: 2) is (...))
> ```
>
> Result: not run.
>
</blockquote>

### SR-02 — Structural forms at runtime

- Gate: C, both modes; block `06_SR-02_1` (spec line 103).
- Source (`main.telos`):

```telos
let t = (1, "a")
System.print(t is (Int, *: ...))
System.print(t is (*: Any))
System.print(t is (...))
System.print((1, x: 2) is (*: ...))
System.print((1, x: 2) is (...))
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
warning[type-test.always-true]: type test is always true: `(Int, String)` is a subtype of `(Int, *:)`
   +-[<scratch>/pkg/06_SR-02_1/main.telos:2:14]
 2 | System.print(t is (Int, *: ...))
   :              ------------------
   :              `-- type test is always true: `(Int, String)` is a subtype of `(Int, *:)`
   `----
warning[type-test.always-true]: type test is always true: `(Int, String)` is a subtype of `(*: Any)`
   +-[<scratch>/pkg/06_SR-02_1/main.telos:3:14]
 3 | System.print(t is (*: Any))
   :              -------------
   :              `-- type test is always true: `(Int, String)` is a subtype of `(*: Any)`
   `----
warning[type-test.always-true]: type test is always true: `(Int, String)` is a subtype of `(*:, **:)`
   +-[<scratch>/pkg/06_SR-02_1/main.telos:4:14]
 4 | System.print(t is (...))
   :              ----------
   :              `-- type test is always true: `(Int, String)` is a subtype of `(*:, **:)`
   `----
error[type-test.structural-test-unavailable]: structural membership against `(*:)` cannot be validated from authoritative runtime evidence
   +-[<scratch>/pkg/06_SR-02_1/main.telos:5:14]
 5 | System.print((1, x: 2) is (*: ...))
   :              ---------------------
   :              `-- structural membership against `(*:)` cannot be validated from authoritative runtime evidence
   `----
warning[type-test.always-true]: type test is always true: `(Int, x: Int)` is a subtype of `(*:, **:)`
   +-[<scratch>/pkg/06_SR-02_1/main.telos:6:14]
 6 | System.print((1, x: 2) is (...))
   :              ------------------
   :              `-- type test is always true: `(Int, x: Int)` is a subtype of `(*:, **:)`
   `----
````


<!-- spec section SR-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### SR-03. Is `List<Int>` reified?
>
> - **Gate:** C, both modes
> - **Tests:** the handoff's unverified belief.
> - **Prediction:** a diagnostic or a wrong answer on the second line.
>
> ```telos
> let a = List<Int>()
> System.print(a is List<Int>)
> System.print(a is List<String>)
> System.print(a.class)
> ```
>
> | Outcome | Meaning |
> |---|---|
> | `true`, `false` | Reified. Find where it is stored, then revise the cost section. |
> | `type-test.erased-specialization` | Not reified. Implementation order step 3 (reified types) is larger than it looks. |
> | `true`, `true` | Unsound today. Report at once. |
>
> Result: not run.
>
</blockquote>

### SR-03 — Is `List<Int>` reified?

- Gate: C, both modes; block `06_SR-03_1` (spec line 120).
- Source (`main.telos`):

```telos
let a = List<Int>()
System.print(a is List<Int>)
System.print(a is List<String>)
System.print(a.class)
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
warning[type-test.always-true]: type test is always true: `List<Int>` is a subtype of `List<Int>`
   +-[<scratch>/pkg/06_SR-03_1/main.telos:2:14]
 2 | System.print(a is List<Int>)
   :              --------------
   :              `-- type test is always true: `List<Int>` is a subtype of `List<Int>`
   `----
error[type-test.erased-specialization]: cannot test this value against `List<String>` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here
   +-[<scratch>/pkg/06_SR-03_1/main.telos:3:14]
 3 | System.print(a is List<String>)
   :              -----------------
   :              `-- cannot test this value against `List<String>` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here
   `----
````


<!-- spec section SR-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### SR-04. Equal values, exact types
>
> - **Gate:** C for `==`, B(reify) for `of`
> - **Tests:** the substitutivity claim behind STRUCT-OF, and its limit.
>
> ```telos
> System.print((1,) == (1.0,))
> System.print({x: 1} == {x: 1.0})
> ```
>
> ```telos
> data Box<+T>(_ value: T)
> System.print(Box<Number>(1) == Box<Int>(1))
> System.print(TypeDescriptor.of(Box<Number>(1)) == TypeDescriptor.of(Box<Int>(1)))
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Numeric `==` crosses types | Equal does not imply same type, even under STRUCT-OF. State the law up to element `==`. |
> | `Box` equal with differing types | The nominal case has the same tension. Decide if `==` compares reified arguments. |
>
> Result: not run.
>
</blockquote>

### SR-04 — Equal values, exact types

- Gate: C for `==`, B(reify) for `of`; block `06_SR-04_1` (spec line 140).
- Source (`main.telos`):

```telos
System.print((1,) == (1.0,))
System.print({x: 1} == {x: 1.0})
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
- `telos run` exit 0 (4.6s).
- run stdout:

````text
true
true
````


### SR-04 — Equal values, exact types

- Gate: C for `==`, B(reify) for `of`; block `06_SR-04_2` (spec line 145).
- Source (`main.telos`):

```telos
data Box<+T>(_ value: T)
System.print(Box<Number>(1) == Box<Int>(1))
System.print(TypeDescriptor.of(Box<Number>(1)) == TypeDescriptor.of(Box<Int>(1)))
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[name.unresolved]: unresolved name `TypeDescriptor`
   +-[<scratch>/pkg/06_SR-04_2/main.telos:3:14]
 3 | System.print(TypeDescriptor.of(Box<Number>(1)) == TypeDescriptor.of(Box<In...
   :              --------------
   :              `-- unresolved name `TypeDescriptor`
   `----
error[name.unresolved]: unresolved name `TypeDescriptor`
   +-[<scratch>/pkg/06_SR-04_2/main.telos:3:51]
 3 | ...print(TypeDescriptor.of(Box<Number>(1)) == TypeDescriptor.of(Box<Int>(1)))
   :                                                --------------
   :                                                `-- unresolved name `TypeDescriptor`
   `----
````


<!-- spec section SR-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### SR-07. Message reflection keeps labels
>
> - **Gate:** B(dispatch)
> - **Tests:** a caller's labels survive into reflection on a miss.
> - **Spec prediction today:** fails, by `typed-dispatch.md:76`.
>
> ```telos
> class Spy {
>   doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<***: ...> {
>     System.print(message.argumentTypes)
>     super.doesNotUnderstand(message)
>   }
> }
> let d: Dynamic = Spy.new()
> d.render(1, debug: true)
> ```
>
> Result: not run.
>
</blockquote>

### SR-07 — Message reflection keeps labels

- Gate: B(dispatch); block `06_SR-07_1` (spec line 195).
- Source (`main.telos`):

```telos
class Spy {
  doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<***: ...> {
    System.print(message.argumentTypes)
    super.doesNotUnderstand(message)
  }
}
let d: Dynamic = Spy.new()
d.render(1, debug: true)
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `Message`
   +-[<scratch>/pkg/06_SR-07_1/main.telos:2:38]
 2 |   doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<*...
   :                                      -------
   :                                      `-- unresolved type `Message`
   `----
error[type.override.incompatible]: override `doesNotUnderstand(_)` is incompatible with the inherited contract from `Object`
   +-[<scratch>/pkg/06_SR-07_1/main.telos:2:3]
 2 |   doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<*...
   :   ---------------------------------------------------------------------------
   :   `-- override `doesNotUnderstand(_)` is incompatible with the inherited contract from `Object` (spans 4 lines)
   `----
````


### SR-07 — Message reflection keeps labels [variant: .new() replaced by ()]

- Gate: B(dispatch); block `06_SR-07_1_nw` (spec line 195).
- Source (`main.telos`):

```telos
class Spy {
  doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<***: ...> {
    System.print(message.argumentTypes)
    super.doesNotUnderstand(message)
  }
}
let d: Dynamic = Spy()
d.render(1, debug: true)
```

- `telos check` exit 3 (4.8s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `Message`
   +-[<scratch>/pkg/06_SR-07_1_nw/main.telos:2:38]
 2 |   doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<*...
   :                                      -------
   :                                      `-- unresolved type `Message`
   `----
error[type.override.incompatible]: override `doesNotUnderstand(_)` is incompatible with the inherited contract from `Object`
   +-[<scratch>/pkg/06_SR-07_1_nw/main.telos:2:3]
 2 |   doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<*...
   :   ---------------------------------------------------------------------------
   :   `-- override `doesNotUnderstand(_)` is incompatible with the inherited contract from `Object` (spans 4 lines)
   `----
````


