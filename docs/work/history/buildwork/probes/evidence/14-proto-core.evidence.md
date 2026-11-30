# Evidence: 14-proto-core.md

Source spec: `docs/work/history/buildwork/probes/14-proto-core.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| None | None | 14_pre_1 | 3 | type.call.argument_mismatch | not-run (check failed) | — |
| PC-01 | C, both modes | 14_PC-01_1 | 3 | type.annotation.unresolved, name.unresolved | not-run (check failed) | — |
| PC-02 | C, `dev run` | 14_PC-02_1 | 3 | type.annotation.unresolved, name.unresolved | not-run (check failed) | — |
| PC-02 | C, `dev run` | 14_PC-02_2 | 3 | type.annotation.unresolved, associated.generic.underconstrained, name.unresolved | not-run (check failed) | — |
| PC-03 | C, both modes | 14_PC-03_1 | 3 | type.annotation.unresolved, name.unresolved | not-run (check failed) | — |
| PC-04 | C, `dev check` | 14_PC-04_1 | 3 | type.annotation.unresolved, name.unresolved | not-run (check failed) | — |
| PC-05 | C, `dev check`, one file per row | 14_PC-05_1 | 0 | — | 0 | — |
| PC-05 | C, both modes | 14_PC-05_2 | 0 | — | 5 | — |
| PC-06 | C, `dev check`, one file each | 14_PC-06_1 | 0 | — | 0 | — |
| PC-06 | C, `dev check`, one file each | 14_PC-06_2 | 3 | type.return.mismatch | not-run (check failed) | — |
| PC-06 | C, `dev check`, one file each | 14_PC-06_3 | 3 | type.return.mismatch | not-run (check failed) | — |
| PC-06 | C, `dev check`, one file each | 14_PC-06_4 | 3 | type.return.mismatch | not-run (check failed) | — |
| PC-06 | C, `dev check`, one file each | 14_PC-06_5 | 0 | — | 0 | — |
| PC-07 | C, `dev check` | 14_PC-07_1 | 0 | — | 0 | — |
| PC-08 | C, `dev check` | 14_PC-08_1 | 3 | type.return.mismatch | not-run (check failed) | — |
| PC-10 | C, `dev check` | 14_PC-10_1 | 3 | type.record.row_inference_underconstrained, type.generic.inference_conflict | not-run (check failed) | — |
| PC-11 | C, `dev check` | 14_PC-11_1 | 3 | syntax.message | not-run (check failed) | — |
| PC-12 | C, both modes | 14_PC-12_1 | 0 | — | 5 | — |
| PC-13 | C, `dev check`, one file each | 14_PC-13_1 | 70 | compiler.program_compile.failed | not-run (check failed) | — |
| PC-13 | C, `dev check`, one file each | 14_PC-13_2 | 70 | compiler.program_compile.failed | not-run (check failed) | — |
| PC-14 | C, both modes | 14_PC-14_1 | 0 | — | 0 | hello, rex |
| PC-14 | C, both modes | 14_PC-14_2 | 0 | — | 0 | 42 |
| PC-15 | C, `dev check`, one file each | 14_PC-15_1 | 0 | — | 0 | — |
| PC-15 | C, `dev check`, one file each | 14_PC-15_2 | 3 | type.generic.underconstrained, type.generic.inference_conflict | not-run (check failed) | — |
| PC-16 | C, `dev check` | 14_PC-16_1 | 0 | — | build-failed:4 | — |
| PC-16 | C, `dev check` | 14_PC-16_2 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| PC-17 | C now, then B(reify) | 14_PC-17_1 | 3 | type-test.always-true, type-test.erased-specialization | not-run (check failed) | — |
| PC-18 | C, `dev check` | 14_PC-18_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| PC-19 | C, `dev check` | 14_PC-19_1 | 3 | type.record.row_inference_underconstrained, type.generic.inference_conflict | not-run (check failed) | — |

## Analysis

**Status: the `Proto` library these probes depend on is absent from this build. Several baseline and side results are still informative.**

- PC-01, PC-02, PC-03, PC-04: `Late`, `Proto`, `Protos` unresolved. These probes need the proto prelude (the file's own "Prelude" section), which is not in `packages/universe` at `575b7e6ad`. Not answered.
- PC-05 (`where` over owner parameters): `_1` accepted; `_2` accepted at check but **fails at runtime** with `expected String, found int` (exit 5). The spec's intended row is not reproduced.
- PC-06 (lifting a bound through a callable): `_1` and `_5` accepted; `_2`, `_3`, `_4` rejected with `type.return.mismatch`. Consistent with the spec's expectations for the rejected rows; not all rows were compared individually against the spec's table.
- PC-07 (layer asking for less): accepted.
- PC-08 (`Proto` invariant): rejected, `type.return.mismatch`. Matches the invariance claim, but depends on the unresolved name only indirectly.
- PC-10 (mixin collision), PC-19 (row inference through a generic argument), PC-15_2, PC-11 (`record row tail or remainder must be the last entry`): rejected. PC-11 is a parse-level rule that is stated in the diagnostic.
- PC-12 (width subtyping, then spread): check passes, **runtime error `DuplicateProductLabel { product: "Record field", label: "#y" }`**. So a spread collision is caught at runtime but not statically here, unlike RR-07 (static rejection). The two paths disagree.
- PC-13 (recursive structural types, two files): **internal error, exit 70** `semantic update blocked: SuppressedDependency`. Same as DC-05_1. Report.
- PC-14 (baselines): `hello, rex` and `42` as expected. Good control.
- PC-16_1 (generic arguments in expressions): check passes, **compile fails** with `canonical publication is incomplete: non-exportable internal form: TypeId(547)` (exit 4). An artifact-export bug.
- PC-16_2: `unresolved type P`.
- PC-17 (reification baseline): `List<Int>` self-test always true; `List<String>` erased-specialization error. Confirms SR-03 (no per-instance type arguments at runtime).
- PC-18 (intersection types): parse error at `&`. Intersections are not parseable in this spelling.

## Per-probe evidence

### None — None

- Gate: None; block `14_pre_1` (spec line 61).
- Source (`main.telos`):

```telos
type Late<T> = () -> T

class Knot<T> {
  mut _value: Option<T>
  init Self() { _value = Option::None }
  tie(_ value: T) -> Unit { _value = Option::Some(value) }
  get() -> T { _value.unwrap }
}

data Proto<Me, S>(build: (Late<Me>) -> S)

class Protos {
  // Class-side because of PC-05. This body is rejected until PC-06 is fixed.
  Self.make<Me, S>(_ p: Proto<Me, S>) -> S where S <: Me {
    let knot = Knot<S>()
    let object = p.build.call(|| { knot.get() })
    knot.tie(object)
    object
  }
}
```

- `telos check` exit 3 (3.5s).
- check stderr:

````text
error[type.call.argument_mismatch]: argument conflicts with parameter type
   +-[<scratch>/pkg/14_pre_1/main.telos:16:31]
16 |     let object = p.build.call(|| { knot.get() })
   :                               -----------------
   :                               `-- required `() -> Me`
   :                               -----------------
   :                               `-- proven `() -> S`
   `----
  types:
    proven     () -> S
    required   () -> Me
  because:
    `() -> S` is not assignable to `() -> Me`
    this context requires `() -> Me` (CallableSignature)
    argument 1 produces `() -> S`; parameter requires `() -> Me`
````


<!-- spec section PC-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-01. Late self and resend
>
> - **Gate:** C, both modes
> - **Tests:** an earlier layer sees a later layer's entry through `me`. A resend reaches the
>   earlier body with `me` still the final object.
> - **Required output:** `hello, base`, then `hello, child, super=base`.
>
> ```telos
> // prelude
> type Greeter = { greet: () -> String, name: () -> String }
> type NameR = { name: () -> String, ... }
> class Demo {
>   Self.base(_ me: Late<NameR>) -> Greeter {
>     { greet: || { "hello, " + me().name.call() }, name: || { "base" } }
>   }
>   Self.child(_ me: Late<NameR>) -> Greeter {
>     let base = Demo.base(me)
>     { greet: base.greet, name: || { "child, super=" + base.name.call() } }
>   }
> }
> let plain: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { Demo.base(me) })
> let child: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { Demo.child(me) })
> System.print(Protos.make(plain).greet.call())
> System.print(Protos.make(child).greet.call())
> ```
>
> Result: an equivalent file without `Proto` was accepted by `dev check` (*observed*). Not run.
>
</blockquote>

### PC-01 — Late self and resend

- Gate: C, both modes; block `14_PC-01_1` (spec line 93).
- Source (`main.telos`):

```telos
// prelude
type Greeter = { greet: () -> String, name: () -> String }
type NameR = { name: () -> String, ... }
class Demo {
  Self.base(_ me: Late<NameR>) -> Greeter {
    { greet: || { "hello, " + me().name.call() }, name: || { "base" } }
  }
  Self.child(_ me: Late<NameR>) -> Greeter {
    let base = Demo.base(me)
    { greet: base.greet, name: || { "child, super=" + base.name.call() } }
  }
}
let plain: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { Demo.base(me) })
let child: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { Demo.child(me) })
System.print(Protos.make(plain).greet.call())
System.print(Protos.make(child).greet.call())
```

- `telos check` exit 3 (3.6s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `Late`
   +-[<scratch>/pkg/14_PC-01_1/main.telos:5:19]
 5 |   Self.base(_ me: Late<NameR>) -> Greeter {
   :                   ----
   :                   `-- unresolved type `Late`
   `----
error[type.annotation.unresolved]: unresolved type `Late`
   +-[<scratch>/pkg/14_PC-01_1/main.telos:8:20]
 8 |   Self.child(_ me: Late<NameR>) -> Greeter {
   :                    ----
   :                    `-- unresolved type `Late`
   `----
error[type.annotation.unresolved]: unresolved type `Proto`
   +-[<scratch>/pkg/14_PC-01_1/main.telos:13:12]
13 | let plain: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { De...
   :            -----
   :            `-- unresolved type `Proto`
   `----
error[type.annotation.unresolved]: unresolved type `Proto`
   +-[<scratch>/pkg/14_PC-01_1/main.telos:14:12]
14 | let child: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { De...
   :            -----
   :            `-- unresolved type `Proto`
   `----
error[name.unresolved]: unresolved name `Proto`
   +-[<scratch>/pkg/14_PC-01_1/main.telos:13:38]
13 | let plain: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { De...
   :                                      -----
   :                                      `-- unresolved name `Proto`
   `----
error[name.unresolved]: unresolved name `Proto`
   +-[<scratch>/pkg/14_PC-01_1/main.telos:14:38]
14 | let child: Proto<Greeter, Greeter> = Proto(build: |me: Late<Greeter>| { De...
   :                                      -----
   :                                      `-- unresolved name `Proto`
   `----
error[name.unresolved]: unresolved name `Protos`
   +-[<scratch>/pkg/14_PC-01_1/main.telos:15:14]
15 | System.print(Protos.make(plain).greet.call())
   :              ------
   :              `-- unresolved name `Protos`
   `----
error[name.unresolved]: unresolved name `Protos`
   +-[<scratch>/pkg/14_PC-01_1/main.telos:16:14]
16 | System.print(Protos.make(child).greet.call())
   :              ------
   :              `-- unresolved name `Protos`
   `----
````


<!-- spec section PC-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-02. Forcing self during `make`
>
> - **Gate:** C, `dev run`
> - **Tests:** the one runtime failure the design admits (`PROTO-TIE-EXTENT`). It must raise, and
>   must never produce a wrong value.
> - **Required:** the first file raises. In the second, the stashed `me` also raises afterwards.
>
> ```telos
> // prelude
> type G = { name: () -> String }
> let eager: Proto<G, G> = Proto(build: |me: Late<G>| {
>   let forced = me().name.call()
>   { name: || { forced } }
> })
> System.print(Protos.make(eager).name.call())
> ```
>
> ```telos
> // prelude
> type G = { name: () -> String }
> class Stash { Self.saved: Option<Late<G>> = Option::None }
> let leaky: Proto<G, G> = Proto(build: |me: Late<G>| {
>   Stash.saved = Option::Some(me)
>   panic("layer failed")
> })
> // Run make under a catch, then force Stash.saved.
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Raises | As designed. The window is checked, not unsound. |
> | Static rejection | Better than designed. Record which rule does it. |
> | Wrong value | Soundness bug. |
>
> Result: an equivalent of the first file was accepted by `dev check` (*observed*). That is
> expected, since no static rule exists. Not run.
>
</blockquote>

### PC-02 — Forcing self during `make`

- Gate: C, `dev run`; block `14_PC-02_1` (spec line 121).
- Source (`main.telos`):

```telos
// prelude
type G = { name: () -> String }
let eager: Proto<G, G> = Proto(build: |me: Late<G>| {
  let forced = me().name.call()
  { name: || { forced } }
})
System.print(Protos.make(eager).name.call())
```

- `telos check` exit 3 (4.0s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `Proto`
   +-[<scratch>/pkg/14_PC-02_1/main.telos:3:12]
 3 | let eager: Proto<G, G> = Proto(build: |me: Late<G>| {
   :            -----
   :            `-- unresolved type `Proto`
   `----
error[name.unresolved]: unresolved name `Proto`
   +-[<scratch>/pkg/14_PC-02_1/main.telos:3:26]
 3 | let eager: Proto<G, G> = Proto(build: |me: Late<G>| {
   :                          -----
   :                          `-- unresolved name `Proto`
   `----
error[name.unresolved]: unresolved name `Protos`
   +-[<scratch>/pkg/14_PC-02_1/main.telos:7:14]
 7 | System.print(Protos.make(eager).name.call())
   :              ------
   :              `-- unresolved name `Protos`
   `----
````


### PC-02 — Forcing self during `make`

- Gate: C, `dev run`; block `14_PC-02_2` (spec line 131).
- Source (`main.telos`):

```telos
// prelude
type G = { name: () -> String }
class Stash { Self.saved: Option<Late<G>> = Option::None }
let leaky: Proto<G, G> = Proto(build: |me: Late<G>| {
  Stash.saved = Option::Some(me)
  panic("layer failed")
})
// Run make under a catch, then force Stash.saved.
```

- `telos check` exit 3 (4.2s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `Late`
   +-[<scratch>/pkg/14_PC-02_2/main.telos:3:34]
 3 | class Stash { Self.saved: Option<Late<G>> = Option::None }
   :                                  ----
   :                                  `-- unresolved type `Late`
   `----
error[type.annotation.unresolved]: unresolved type `Late`
   +-[<scratch>/pkg/14_PC-02_2/main.telos:3:34]
 3 | class Stash { Self.saved: Option<Late<G>> = Option::None }
   :                                  ----
   :                                  `-- unresolved type `Late`
   `----
error[associated.generic.underconstrained]: associated generic value `ExactCase<Option::None, Option<T>>` is underconstrained; specify owner type arguments or provide contextual expected type
   +-[<scratch>/pkg/14_PC-02_2/main.telos:3:45]
 3 | class Stash { Self.saved: Option<Late<G>> = Option::None }
   :                                             ------------
   :                                             `-- associated generic value `ExactCase<Option::None, Option<T>>` is underconstrained; specify owner type arguments or provide contextual expected type
   `----
error[type.annotation.unresolved]: unresolved type `Proto`
   +-[<scratch>/pkg/14_PC-02_2/main.telos:4:12]
 4 | let leaky: Proto<G, G> = Proto(build: |me: Late<G>| {
   :            -----
   :            `-- unresolved type `Proto`
   `----
error[name.unresolved]: unresolved name `Proto`
   +-[<scratch>/pkg/14_PC-02_2/main.telos:4:26]
 4 | let leaky: Proto<G, G> = Proto(build: |me: Late<G>| {
   :                          -----
   :                          `-- unresolved name `Proto`
   `----
````


<!-- spec section PC-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-03. Requirement met, with a row-variable mixin
>
> - **Gate:** C, both modes
> - **Tests:** the full positive path: root recipe, known-key mixin over `**S`, then `make`.
> - **Required output:** `hello, rex`.
>
> ```telos
> // prelude
> type Needs = { name: () -> String, ... }
> type NameP = { name: () -> String }
> class Mix {
>   Self.withGreet<Me, **S>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> () -> String)
>     -> Proto<Me, { greet: () -> String, **S }>
>   {
>     let built = |me: Late<Me>| { { **p.build.call(me), greet: layer.call(me) } }
>     Proto(build: built)
>   }
> }
> class Demo {
>   Self.root() -> Proto<Needs, NameP> {
>     let built = |me: Late<Needs>| { { name: || { "rex" } } }
>     Proto(build: built)
>   }
>   Self.run() -> String {
>     let full = Mix.withGreet(Demo.root(), |me: Late<Needs>| { || { "hello, " + me().name.call() } })
>     Protos.make(full).greet.call()
>   }
> }
> System.print(Demo.run())
> ```
>
> Result (*observed*): rejected at the `withGreet` call with
> `type.record.row_inference_underconstrained` and `type.generic.inference_conflict`. The definition
> of `withGreet` raised no diagnostic. The cause is isolated in PC-19. The prelude's `make` is also
> rejected, by PC-06. Not run.
>
</blockquote>

### PC-03 — Requirement met, with a row-variable mixin

- Gate: C, both modes; block `14_PC-03_1` (spec line 157).
- Source (`main.telos`):

```telos
// prelude
type Needs = { name: () -> String, ... }
type NameP = { name: () -> String }
class Mix {
  Self.withGreet<Me, **S>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> () -> String)
    -> Proto<Me, { greet: () -> String, **S }>
  {
    let built = |me: Late<Me>| { { **p.build.call(me), greet: layer.call(me) } }
    Proto(build: built)
  }
}
class Demo {
  Self.root() -> Proto<Needs, NameP> {
    let built = |me: Late<Needs>| { { name: || { "rex" } } }
    Proto(build: built)
  }
  Self.run() -> String {
    let full = Mix.withGreet(Demo.root(), |me: Late<Needs>| { || { "hello, " + me().name.call() } })
    Protos.make(full).greet.call()
  }
}
System.print(Demo.run())
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `Proto`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:5:32]
 5 |   Self.withGreet<Me, **S>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> ...
   :                                -----
   :                                `-- unresolved type `Proto`
   `----
error[type.annotation.unresolved]: unresolved type `Late`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:5:62]
 5 | ...eet<Me, **S>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> () -> String)
   :                                                     ----
   :                                                     `-- unresolved type `Late`
   `----
error[type.annotation.unresolved]: unresolved type `Proto`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:6:8]
 6 |     -> Proto<Me, { greet: () -> String, **S }>
   :        -----
   :        `-- unresolved type `Proto`
   `----
error[type.annotation.unresolved]: unresolved type `Proto`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:13:18]
13 |   Self.root() -> Proto<Needs, NameP> {
   :                  -----
   :                  `-- unresolved type `Proto`
   `----
error[type.annotation.unresolved]: unresolved type `Late`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:14:22]
14 |     let built = |me: Late<Needs>| { { name: || { "rex" } } }
   :                      ----
   :                      `-- unresolved type `Late`
   `----
error[name.unresolved]: unresolved name `Proto`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:15:5]
15 |     Proto(build: built)
   :     -----
   :     `-- unresolved name `Proto`
   `----
error[type.annotation.unresolved]: unresolved type `Late`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:18:48]
18 | ...ll = Mix.withGreet(Demo.root(), |me: Late<Needs>| { || { "hello, " + me()....
   :                                          ----
   :                                          `-- unresolved type `Late`
   `----
error[name.unresolved]: unresolved name `Protos`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:19:5]
19 |     Protos.make(full).greet.call()
   :     ------
   :     `-- unresolved name `Protos`
   `----
error[type.annotation.unresolved]: unresolved type `Late`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:8:22]
 8 |     let built = |me: Late<Me>| { { **p.build.call(me), greet: layer.call(me) } }
   :                      ----
   :                      `-- unresolved type `Late`
   `----
error[name.unresolved]: unresolved name `Proto`
   +-[<scratch>/pkg/14_PC-03_1/main.telos:9:5]
 9 |     Proto(build: built)
   :     -----
   :     `-- unresolved name `Proto`
   `----
````


<!-- spec section PC-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-04. Requirement unmet
>
> - **Gate:** C, `dev check`
> - **Tests:** premise 2. `make` is the single check that discharges every layer's requirement.
> - **Required:** rejected at the `make` call, with a diagnostic naming the missing field.
>
> ```telos
> // prelude
> type Needs = { name: () -> String, ... }
> type GreetP = { greet: () -> String }
> class Demo {
>   Self.bad(_ p: Proto<Needs, GreetP>) -> GreetP { Protos.make(p) }
> }
> ```
>
> Result (*observed*): rejected at the `make` call with `type.generic.inference_conflict`, "generic
> argument constraints conflict". The requirement on the diagnostic isn't met, because it doesn't
> name `name`. The same file also shows the prelude's PC-06 error.
>
</blockquote>

### PC-04 — Requirement unmet

- Gate: C, `dev check`; block `14_PC-04_1` (spec line 193).
- Source (`main.telos`):

```telos
// prelude
type Needs = { name: () -> String, ... }
type GreetP = { greet: () -> String }
class Demo {
  Self.bad(_ p: Proto<Needs, GreetP>) -> GreetP { Protos.make(p) }
}
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `Proto`
   +-[<scratch>/pkg/14_PC-04_1/main.telos:5:17]
 5 |   Self.bad(_ p: Proto<Needs, GreetP>) -> GreetP { Protos.make(p) }
   :                 -----
   :                 `-- unresolved type `Proto`
   `----
error[name.unresolved]: unresolved name `Protos`
   +-[<scratch>/pkg/14_PC-04_1/main.telos:5:51]
 5 |   Self.bad(_ p: Proto<Needs, GreetP>) -> GreetP { Protos.make(p) }
   :                                                   ------
   :                                                   `-- unresolved name `Protos`
   `----
````


<!-- spec section PC-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-05. `where` over owner parameters
>
> - **Gate:** C, `dev check`, one file per row
> - **Tests:** `SURF-CONDITIONAL`, which says a conditional member exists only when its `where`
>   holds. The candidate's `make` is written as a conditional member, so this decides whether it
>   can be.
> - **Required:** every row rejected.
>
> ```telos
> data B<T>(v: T)
> impl<T> B<T> {
>   need() -> Int where T <: Int { 1 }
> }
> class P { Self.bad(_ b: B<String>) -> Int { b.need() } }
> ```
>
> | Row | Bound | Call | Result |
> |---|---|---|---|
> | a | `T <: Int` | `B<String>.need()` | **accepted**, no diagnostic (*observed*) |
> | b | `T == Int` | `B<String>.need()` | rejected, `type.generic.constraint_unsatisfied` (*observed*) |
> | c | `T \|= Tag` | `B<String>.need()` | rejected, `type.generic.constraint_unsatisfied` (*observed*) |
> | d | `S <: R` on `B<R, S>` | `B<Int, String>.need()` | **accepted**, no diagnostic (*observed*) |
> | e | `S <: R` on a class-side generic | `Ops.need(b)` with `B<Int, String>` | rejected, `type.generic.inference_conflict` (*observed*) |
> | f | `S <: R` with structural `R`, `S` | `Box<{x: Int}, {y: Int}>.open()` through aliases | **accepted**, no diagnostic (*observed*) |
>
> So only the `<:` form is unenforced, and only for a member's `where` over owner parameters. The
> same gap affects `build()` and `object()` in [proto.md](../proto/proto.md), whose
> `where P <: Q` has this form.
>
> Then measure the damage. This variant relies on the bound in its body.
>
> - **Gate:** C, both modes
> - **Required:** rejected at check.
>
> ```telos
> data B<T>(v: T)
> impl<T> B<T> {
>   inc() -> Int where T <: Int { v + 1 }
> }
> System.print(B<String>(v: "s").inc())
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Rejected | Row a's gap is only in the unused case. Find out why. |
> | Accepted, then a runtime miss | A proven send reached the wrong receiver. A checker soundness bug. |
>
> Result: not run.
>
</blockquote>

### PC-05 — `where` over owner parameters

- Gate: C, `dev check`, one file per row; block `14_PC-05_1` (spec line 214).
- Source (`main.telos`):

```telos
data B<T>(v: T)
impl<T> B<T> {
  need() -> Int where T <: Int { 1 }
}
class P { Self.bad(_ b: B<String>) -> Int { b.need() } }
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


### PC-05 — `where` over owner parameters

- Gate: C, both modes; block `14_PC-05_2` (spec line 240).
- Source (`main.telos`):

```telos
data B<T>(v: T)
impl<T> B<T> {
  inc() -> Int where T <: Int { v + 1 }
}
System.print(B<String>(v: "s").inc())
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
- `telos run` exit 5 (3.2s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Type { expected: "String", found: "int" }), class: Symbol(544), selector: Symbol(682) }
  note: exit class: Runtime
````


<!-- spec section PC-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-06. Lifting a bound through a callable
>
> - **Gate:** C, `dev check`, one file each
> - **Tests:** whether `where S <: R` reaches nested positions. The candidate's `make` needs
>   `() -> S` to fit `() -> R`.
> - **Required:** all accepted.
>
> ```telos
> class P { Self.up<R, S>(_ x: S) -> R where S <: R { x } }
> ```
>
> ```telos
> class P { Self.thunk<R, S>(_ x: () -> S) -> () -> R where S <: R { x } }
> ```
>
> ```telos
> class P { Self.param<R, S>(_ x: (R) -> Int) -> (S) -> Int where S <: R { x } }
> ```
>
> ```telos
> class Box<+T> { }
> class P { Self.box<R, S>(_ x: Box<S>) -> Box<R> where S <: R { x } }
> ```
>
> Baseline, with the same shape and no type parameters:
>
> ```telos
> type XY = { x: Int, y: Int }
> type XO = { x: Int, ... }
> class P { Self.thunk(_ f: () -> XY) -> () -> XO { f } }
> ```
>
> Result (*observed*): `up` and the baseline accepted. `thunk` rejected with
> `type.return.mismatch`, `required () -> R`, `assumed () -> S`. `param` and `box` not run. The
> assumption is used at the top level but not below it, so the relation seems to lose its
> environment in nested positions.
>
> Three workarounds for `make`'s thunk also failed (*observed*):
>
> | Thunk body | Diagnostic |
> |---|---|
> | `let upcast: Me = knot.get(); upcast` | `type.call.argument_mismatch`: still `() -> S` against `() -> Me` |
> | `Protos.up(knot.get())` | `type.generic.inference_conflict`: the assumed `S <: Me` doesn't discharge `up`'s own bound |
> | `Protos.up<Me, S>(knot.get())` | `type.annotation.unresolved`, "unresolved type `Protos`" (see PC-16) |
>
> So **`make` with `Me` distinct from `S` can't be typed on today's checker.** Probes using the prelude
> need this fixed first. A `make` over `Proto<S, S>` needs no bound, and may serve meanwhile (not checked).
>
</blockquote>

### PC-06 — Lifting a bound through a callable

- Gate: C, `dev check`, one file each; block `14_PC-06_1` (spec line 262).
- Source (`main.telos`):

```telos
class P { Self.up<R, S>(_ x: S) -> R where S <: R { x } }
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


### PC-06 — Lifting a bound through a callable

- Gate: C, `dev check`, one file each; block `14_PC-06_2` (spec line 266).
- Source (`main.telos`):

```telos
class P { Self.thunk<R, S>(_ x: () -> S) -> () -> R where S <: R { x } }
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/14_PC-06_2/main.telos:1:68]
 1 | class P { Self.thunk<R, S>(_ x: () -> S) -> () -> R where S <: R { x } }
   :                                                                    -
   :                                                                    `-- required `() -> R`
   :                                                                    -
   :                                                                    `-- assumed `() -> S`
   `----
  types:
    assumed    () -> S
    required   () -> R
  because:
    `() -> S` is not assignable to `() -> R`
````


### PC-06 — Lifting a bound through a callable

- Gate: C, `dev check`, one file each; block `14_PC-06_3` (spec line 270).
- Source (`main.telos`):

```telos
class P { Self.param<R, S>(_ x: (R) -> Int) -> (S) -> Int where S <: R { x } }
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/14_PC-06_3/main.telos:1:74]
 1 | class P { Self.param<R, S>(_ x: (R) -> Int) -> (S) -> Int where S <: R { x } }
   :                                                                          -
   :                                                                          `-- required `(S) -> Int`
   :                                                                          -
   :                                                                          `-- assumed `(R) -> Int`
   `----
  types:
    assumed    (R) -> Int
    required   (S) -> Int
  because:
    `(R) -> Int` is not assignable to `(S) -> Int`
````


### PC-06 — Lifting a bound through a callable

- Gate: C, `dev check`, one file each; block `14_PC-06_4` (spec line 274).
- Source (`main.telos`):

```telos
class Box<+T> { }
class P { Self.box<R, S>(_ x: Box<S>) -> Box<R> where S <: R { x } }
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/14_PC-06_4/main.telos:2:64]
 2 | class P { Self.box<R, S>(_ x: Box<S>) -> Box<R> where S <: R { x } }
   :                                                                -
   :                                                                `-- required `Box<R>`
   :                                                                -
   :                                                                `-- assumed `Box<S>`
   `----
  types:
    assumed    Box<S>
    required   Box<R>
  because:
    `Box<S>` is not assignable to `Box<R>`
````


### PC-06 — Lifting a bound through a callable

- Gate: C, `dev check`, one file each; block `14_PC-06_5` (spec line 281).
- Source (`main.telos`):

```telos
type XY = { x: Int, y: Int }
type XO = { x: Int, ... }
class P { Self.thunk(_ f: () -> XY) -> () -> XO { f } }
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


<!-- spec section PC-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-07. A layer asking for less
>
> - **Gate:** C, `dev check`
> - **Tests:** premise 1, the rule that lets `Me` be one declared type.
> - **Required:** accepted.
>
> ```telos
> type Late<T> = () -> T
> type Wide = { a: Int, b: Int, ... }
> type Narrow = { a: Int, ... }
> class P {
>   Self.fit(_ layer: (Late<Narrow>) -> Int) -> (Late<Wide>) -> Int { layer }
> }
> ```
>
> Result (*observed*): accepted.
>
</blockquote>

### PC-07 — A layer asking for less

- Gate: C, `dev check`; block `14_PC-07_1` (spec line 309).
- Source (`main.telos`):

```telos
type Late<T> = () -> T
type Wide = { a: Int, b: Int, ... }
type Narrow = { a: Int, ... }
class P {
  Self.fit(_ layer: (Late<Narrow>) -> Int) -> (Late<Wide>) -> Int { layer }
}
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


<!-- spec section PC-08 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-08. `Proto` is invariant
>
> - **Gate:** C, `dev check`
> - **Tests:** an undeclared parameter of `data` defaults to invariant.
> - **Required:** rejected.
>
> ```telos
> type Late<T> = () -> T
> data Proto<Me, S>(build: (Late<Me>) -> S)
> class P {
>   Self.widen(_ p: Proto<{ ... }, { x: Int, y: Int }>) -> Proto<{ ... }, { x: Int, ... }> { p }
> }
> ```
>
> Result (*observed*): rejected with `type.return.mismatch`.
>
</blockquote>

### PC-08 — `Proto` is invariant

- Gate: C, `dev check`; block `14_PC-08_1` (spec line 326).
- Source (`main.telos`):

```telos
type Late<T> = () -> T
data Proto<Me, S>(build: (Late<Me>) -> S)
class P {
  Self.widen(_ p: Proto<{ ... }, { x: Int, y: Int }>) -> Proto<{ ... }, { x: Int, ... }> { p }
}
```

- `telos check` exit 3 (3.5s).
- check stderr:

````text
error[type.return.mismatch]: return value conflicts with declared return type
   +-[<scratch>/pkg/14_PC-08_1/main.telos:4:92]
 4 | ...oto<{ ... }, { x: Int, y: Int }>) -> Proto<{ ... }, { x: Int, ... }> { p }
   :                                                                            -
   :                                                                            `-- required `Proto<{**[Int | Bool | String | Symbol]: ...}, {x: Int, **[Int | Bool | String | Symbol]: ...}>`
   :                                                                            -
   :                                                                            `-- assumed `Proto<{**[Int | Bool | String | Symbol]: ...}, {x: Int, y: Int}>`
   `----
  types:
    assumed    Proto<{**[Int | Bool | String | Symbol]: ...}, {x: Int, y: Int}>
    required   Proto<{**[Int | Bool | String | Symbol]: ...}, {x: Int, **[Int | Bool | String | Symbol]: ...}>
  because:
    `Proto<{**[Int | Bool | String | Symbol]: ...}, {x: Int, y: Int}>` is not assignable to `Proto<{**[Int | Bool | String | Symbol]: ...}, {x: Int, **[Int | Bool | String | Symbol]: ...}>`
````


<!-- spec section PC-10 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-10. Mixin collision
>
> - **Gate:** C, `dev check`
> - **Tests:** the row solver's lacks constraint guards a mixin whose base already has the key.
> - **Required:** rejected, naming `greet`.
>
> ```telos
> type Late<T> = () -> T
> data Proto<Me, S>(build: (Late<Me>) -> S)
> class Mix {
>   Self.withGreet<Me, **S>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> () -> String)
>     -> Proto<Me, { greet: () -> String, **S }>
>   {
>     let built = |me: Late<Me>| { { **p.build.call(me), greet: layer.call(me) } }
>     Proto(build: built)
>   }
> }
> type Base = { greet: () -> Int }
> class Demo {
>   Self.bad(_ p: Proto<{ ... }, Base>, _ l: (Late<{ ... }>) -> () -> String) -> Unit {
>     Mix.withGreet(p, l)
>   }
> }
> ```
>
> Result (*observed*): rejected, but for the wrong reason. It gives the same row-inference errors as
> PC-03 and doesn't name `greet`. Re-run after PC-19 is fixed.
>
> A plain record of the same shape, `C.add({ x: 1, y: 2 })` against `{ x: Int, y: String, **R }`,
> was rejected with `type.record.row_lacks_violation` (*observed*, and the shape of RR-04). It also
> reported a spurious `type.record.row_inference_underconstrained` at the same span.
>
</blockquote>

### PC-10 — Mixin collision

- Gate: C, `dev check`; block `14_PC-10_1` (spec line 364).
- Source (`main.telos`):

```telos
type Late<T> = () -> T
data Proto<Me, S>(build: (Late<Me>) -> S)
class Mix {
  Self.withGreet<Me, **S>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> () -> String)
    -> Proto<Me, { greet: () -> String, **S }>
  {
    let built = |me: Late<Me>| { { **p.build.call(me), greet: layer.call(me) } }
    Proto(build: built)
  }
}
type Base = { greet: () -> Int }
class Demo {
  Self.bad(_ p: Proto<{ ... }, Base>, _ l: (Late<{ ... }>) -> () -> String) -> Unit {
    Mix.withGreet(p, l)
  }
}
```

- `telos check` exit 3 (3.5s).
- check stderr:

````text
error[type.record.row_inference_underconstrained]: record row is underconstrained
   +-[<scratch>/pkg/14_PC-10_1/main.telos:14:5]
14 |     Mix.withGreet(p, l)
   :     -------------------
   :     `-- record row inference has insufficient constraints
   `----
error[type.generic.inference_conflict]: generic constraints conflict
   +-[<scratch>/pkg/14_PC-10_1/main.telos:14:5]
14 |     Mix.withGreet(p, l)
   :     -------------------
   :     `-- generic argument constraints conflict
   `----
  types:
    proven     class Mix
    inferred   Proto<Me, {greet: () -> String, **S}>
    assumed    Proto<{**[Int | Bool | String | Symbol]: ...}, {greet: () -> Int}>
    declared   Proto<{**[Int | Bool | String | Symbol]: ...}, {greet: () -> Int}>
    assumed    (() -> {**[Int | Bool | String | Symbol]: ...}) -> () -> String
    declared   (() -> {**[Int | Bool | String | Symbol]: ...}) -> () -> String
    required   (() -> {**[Int | Bool | String | Symbol]: ...}) -> () -> String
  inference:
    inference for T546:
      Argument { parameter_index: 0 }: is a supertype of Proto<{**[Int | Bool | String | Symbol]: ...}, {greet: () -> Int}>
      Argument { parameter_index: 1 }: is a supertype of (() -> {**[Int | Bool | String | Symbol]: ...}) -> () -> String
    inference for generic parameters:
      conflicting constraints (5)
  because:
    selected callable `withGreet(_,_)`
    the selected callable is an ordinary method
    its declared result is `Proto<Me, {greet: () -> String, **S}>`
    binding requires `Proto<{**[Int | Bool | String | Symbol]: ...}, {greet: () -> Int}>` and the value produces `Proto<{**[Int | Bool | String | Symbol]: ...}, {greet: () -> Int}>`
    binding read produces `Proto<{**[Int | Bool | String | Symbol]: ...}, {greet: () -> Int}>`
    generic parameter `T546` receives SupertypeOf(TypeId(4697)) evidence from Argument { parameter_index: 0 }
    binding requires `(() -> {**[Int | Bool | String | Symbol]: ...}) -> () -> String` and the value produces `(() -> {**[Int | Bool | String | Symbol]: ...}) -> () -> String`
    this context requires `(() -> {**[Int | Bool | String | Symbol]: ...}) -> () -> String` (GenericArgument)
    binding read produces `(() -> {**[Int | Bool | String | Symbol]: ...}) -> () -> String`
    generic parameter `T546` receives SupertypeOf(TypeId(4700)) evidence from Argument { parameter_index: 1 }
    generic constraints have no common solution
````


<!-- spec section PC-11 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-11. Concatenating two row variables
>
> - **Gate:** C, `dev check`
> - **Tests:** whether a generic `extend` over two abstract rows can be written with row variables.
>
> ```telos
> type Late<T> = () -> T
> data Proto<Me, S>(build: (Late<Me>) -> S)
> class Protos {
>   Self.extend<Me, **S, **P>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> { **P })
>     -> Proto<Me, { **S, **P }> { ??? }
> }
> ```
>
> Result (*observed*): `syntax.message`, "record row tail or remainder must be the last entry in
> record type". So generic `extend` needs a type operator, not row syntax. On protocols that means
> `Merge` and `Without` ([15-proto-surfaces.md](15-proto-surfaces.md)). On records it is the gap
> RR-P1 already names.
>
</blockquote>

### PC-11 — Concatenating two row variables

- Gate: C, `dev check`; block `14_PC-11_1` (spec line 395).
- Source (`main.telos`):

```telos
type Late<T> = () -> T
data Proto<Me, S>(build: (Late<Me>) -> S)
class Protos {
  Self.extend<Me, **S, **P>(_ p: Proto<Me, { **S }>, _ layer: (Late<Me>) -> { **P })
    -> Proto<Me, { **S, **P }> { ??? }
}
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.message]: record row tail or remainder must be the last entry in record type
  context: source: <scratch>/pkg/14_PC-11_1/main.telos
````


<!-- spec section PC-12 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-12. Width subtyping, then spread
>
> - **Gate:** C, both modes
> - **Tests:** the classic hole, on records, today. Widening hides `y`, and the spread then adds a
>   `y` at another type.
>
> ```telos
> class C {
>   Self.widen(_ r: { x: Int, y: Int }) -> { x: Int, ... } { r }
>   Self.add(_ r: { x: Int, ... }) -> { x: Int, y: String, ... } { { **r, y: "s" } }
> }
> System.print(C.add(C.widen({ x: 1, y: 2 })))
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Rejected at `add` | The rule exists, and the *observed* acceptance below is a bug. |
> | Raises at runtime | A proven expression fails. Spreading an open row should be a static error. |
> | Prints `y: "s"` | Overwrite, against `docs/spec/lang/product/recognized-products.md:477-478` ("never overwrite/last-write-wins"). |
>
> Result (*observed*): `dev check` accepts it. Not run. **Independent of `proto`, this looks like a
> live hole in the record rules.**
>
</blockquote>

### PC-12 — Width subtyping, then spread

- Gate: C, both modes; block `14_PC-12_1` (spec line 415).
- Source (`main.telos`):

```telos
class C {
  Self.widen(_ r: { x: Int, y: Int }) -> { x: Int, ... } { r }
  Self.add(_ r: { x: Int, ... }) -> { x: Int, y: String, ... } { { **r, y: "s" } }
}
System.print(C.add(C.widen({ x: 1, y: 2 })))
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
- `telos run` exit 5 (3.4s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: Runtime(DuplicateProductLabel { product: "Record field", label: "#y" })
  note: exit class: Runtime
````


<!-- spec section PC-13 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-13. Recursive structural types
>
> - **Gate:** C, `dev check`, one file each
> - **Tests:** the shape of `bumped() -> Counter`, which the candidate uses in place of a `Self`
>   type. See DC-05.
>
> ```telos
> type L = { next: Option<L> }
> type M = { next: Option<M> }
> class P { Self.a(_ x: L) -> M { x } }
> ```
>
> ```telos
> type Counter = { count: Int, bumped: () -> Counter }
> class P {
>   Self.make(_ n: Int) -> Counter { { count: n, bumped: || { P.make(n + 1) } } }
> }
> System.print(P.make(1).bumped.call().count)
> ```
>
> Required: the first accepted, or a located diagnostic. The second prints `2`.
>
> Result (*observed*): the first stops with `Check error: semantic update blocked:
> SuppressedDependency`, with no source location. That is not a usable answer. The second stops with the same error. So recursive structural aliases
> can't currently be checked at all.
>
</blockquote>

### PC-13 — Recursive structural types

- Gate: C, `dev check`, one file each; block `14_PC-13_1` (spec line 438).
- Source (`main.telos`):

```telos
type L = { next: Option<L> }
type M = { next: Option<M> }
class P { Self.a(_ x: L) -> M { x } }
```

- `telos check` exit 70 (3.2s).
- check stderr:

````text
error[compiler.program_compile.failed]: semantic update blocked: SuppressedDependency
````


### PC-13 — Recursive structural types

- Gate: C, `dev check`, one file each; block `14_PC-13_2` (spec line 444).
- Source (`main.telos`):

```telos
type Counter = { count: Int, bumped: () -> Counter }
class P {
  Self.make(_ n: Int) -> Counter { { count: n, bumped: || { P.make(n + 1) } } }
}
System.print(P.make(1).bumped.call().count)
```

- `telos check` exit 70 (3.5s).
- check stderr:

````text
error[compiler.program_compile.failed]: semantic update blocked: SuppressedDependency
````


<!-- spec section PC-14 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-14. Baselines
>
> - **Gate:** C, both modes
> - **Tests:** two facts the candidate leans on. A trait default reaches a witness through abstract
>   `Self`, and a local thunk can be called directly as `me()`.
> - **Required output:** `hello, rex`, then `42`.
>
> ```telos
> trait Greeter {
>   name -> String
>   greet() -> String { "hello, " + self.name }
> }
> class Dog {
>   _name: String
>   init Self(name: String) { _name = name }
>   name -> String = _name
> }
> impl Greeter for Dog {}
> System.print(Dog(name: "rex").greet())
> ```
>
> ```telos
> class P { Self.run(_ me: () -> Int) -> Int { me() + 1 } }
> System.print(P.run(|| { 41 }))
> ```
>
> Result (*observed*): both accepted by `dev check`. Not run.
>
</blockquote>

### PC-14 — Baselines

- Gate: C, both modes; block `14_PC-14_1` (spec line 465).
- Source (`main.telos`):

```telos
trait Greeter {
  name -> String
  greet() -> String { "hello, " + self.name }
}
class Dog {
  _name: String
  init Self(name: String) { _name = name }
  name -> String = _name
}
impl Greeter for Dog {}
System.print(Dog(name: "rex").greet())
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
- `telos run` exit 0 (3.4s).
- run stdout:

````text
hello, rex
````


### PC-14 — Baselines

- Gate: C, both modes; block `14_PC-14_2` (spec line 479).
- Source (`main.telos`):

```telos
class P { Self.run(_ me: () -> Int) -> Int { me() + 1 } }
System.print(P.run(|| { 41 }))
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
42
````


<!-- spec section PC-15 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-15. Inference into layers
>
> - **Gate:** C, `dev check`, one file each
> - **Tests:** `extend(|me| ...)` should need no annotation, since `Me` is known and `P` comes from
>   the body.
> - **Required:** all accepted.
>
> ```telos
> type Late<T> = () -> T
> class C<Me> {
>   ext<P>(_ layer: (Late<Me>) -> P) -> Int { 0 }
> }
> class D { Self.run(_ c: C<Int>) -> Int { c.ext(|me| { me() + 1 }) } }
> ```
>
> ```telos
> type Late<T> = () -> T
> data Proto<Me, S>(build: (Late<Me>) -> S)
> type Needs = { name: () -> String, ... }
> type GreetP = { greet: () -> String }
> class D {
>   Self.run() -> Proto<Needs, GreetP> {
>     Proto(build: |me: Late<Needs>| { { greet: || { me().name.call() } } })
>   }
> }
> ```
>
> Result (*observed*): the second form, with a `let` annotation in place of a return type, gave
> `type.generic.underconstrained` and `type.generic.inference_conflict`. Binding the closure to a
> `let` first is accepted, per PC-03's shape. The first file: not run.
>
</blockquote>

### PC-15 — Inference into layers

- Gate: C, `dev check`, one file each; block `14_PC-15_1` (spec line 493).
- Source (`main.telos`):

```telos
type Late<T> = () -> T
class C<Me> {
  ext<P>(_ layer: (Late<Me>) -> P) -> Int { 0 }
}
class D { Self.run(_ c: C<Int>) -> Int { c.ext(|me| { me() + 1 }) } }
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
- `telos run` exit 0 (3.3s).
- run stdout:

````text
(empty)
````


### PC-15 — Inference into layers

- Gate: C, `dev check`, one file each; block `14_PC-15_2` (spec line 501).
- Source (`main.telos`):

```telos
type Late<T> = () -> T
data Proto<Me, S>(build: (Late<Me>) -> S)
type Needs = { name: () -> String, ... }
type GreetP = { greet: () -> String }
class D {
  Self.run() -> Proto<Needs, GreetP> {
    Proto(build: |me: Late<Needs>| { { greet: || { me().name.call() } } })
  }
}
```

- `telos check` exit 3 (3.5s).
- check stderr:

````text
error[type.generic.underconstrained]: generic parameter is underconstrained
   +-[<scratch>/pkg/14_PC-15_2/main.telos:7:5]
 7 |     Proto(build: |me: Late<Needs>| { { greet: || { me().name.call() } } })
   :     ----------------------------------------------------------------------
   :     `-- generic inference has insufficient value-producing evidence
   `----
  because:
    formal type evidence becomes unavailable here (UncheckedExpression)
    formal type evidence becomes unavailable here (UnderconstrainedTypeVariable)
  guidance:
    provide value or contextual evidence for generic parameter `T544`
  context:
    analysis status: unknown (UncheckedExpression)
    analysis status: unknown (UnderconstrainedTypeVariable)
error[type.generic.inference_conflict]: generic constraints conflict
   +-[<scratch>/pkg/14_PC-15_2/main.telos:7:18]
 7 |     Proto(build: |me: Late<Needs>| { { greet: || { me().name.call() } } })
   :                  --------------------------------------------------------
   :                  `-- generic argument constraints conflict
   `----
  types:
    assumed    () -> {name: () -> String, **[Int | Bool | String | Symbol]: ...}
    declared   () -> {name: () -> String, **[Int | Bool | String | Symbol]: ...}
    assumed    {name: () -> String, **[Int | Bool | String | Symbol]: ...}
  inference:
    inference for T543:
      ExpectedResult: is a supertype of Proto<{name: () -> String, **[Int | Bool | String | Symbol]: ...}, {greet: () -> String}>
    inference for T544:
      ExpectedResult: is a supertype of Proto<{name: () -> String, **[Int | Bool | String | Symbol]: ...}, {greet: () -> String}>
    inference for generic parameters:
      conflicting constraints (9)
  because:
    binding requires `() -> {name: () -> String, **[Int | Bool | String | Symbol]: ...}` and the value produces `() -> {name: () -> String, **[Int | Bool | String | Symbol]: ...}`
    binding read produces `() -> {name: () -> String, **[Int | Bool | String | Symbol]: ...}`
    formal type evidence becomes unavailable here (DynamicMessageSend)
    formal type evidence becomes unavailable here (UncheckedExpression)
    generic parameter `T543` receives SupertypeOf(TypeId(4687)) evidence from ExpectedResult
    generic parameter `T544` receives SupertypeOf(TypeId(4687)) evidence from ExpectedResult
    generic constraints have no common solution
  context:
    analysis status: unknown (DynamicMessageSend)
    analysis status: unknown (UncheckedExpression)
````


<!-- spec section PC-16 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-16. Generic arguments in expressions
>
> - **Gate:** C, `dev check`
> - **Tests:** two side findings on explicit generic arguments. Record types fail to parse in an
>   expression, though they work through an alias. A class-side call with explicit arguments, made
>   from inside its own class, fails to resolve the class.
> - **Required:** both accepted.
>
> ```telos
> data Box<R, S>(value: S)
> System.print(Box<{ x: Int }, { x: Int }>(value: { x: 1 }))
> ```
>
> ```telos
> class P {
>   Self.up<R, S>(_ x: S) -> R where S <: R { x }
>   Self.a<R, S>(_ x: S) -> R where S <: R { P.up<R, S>(x) }
> }
> ```
>
> Result (*observed*): the first gives `syntax.unrecognized_token`, `expected ";" or newline`, found `,`.
> An equivalent of the second, inside a closure, gives `type.annotation.unresolved`, "unresolved type".
>
</blockquote>

### PC-16 — Generic arguments in expressions

- Gate: C, `dev check`; block `14_PC-16_1` (spec line 525).
- Source (`main.telos`):

```telos
data Box<R, S>(value: S)
System.print(Box<{ x: Int }, { x: Int }>(value: { x: 1 }))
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

- `telos compile` exit 4.

### PC-16 — Generic arguments in expressions

- Gate: C, `dev check`; block `14_PC-16_2` (spec line 530).
- Source (`main.telos`):

```telos
class P {
  Self.up<R, S>(_ x: S) -> R where S <: R { x }
  Self.a<R, S>(_ x: S) -> R where S <: R { P.up<R, S>(x) }
}
```

- `telos check` exit 3 (3.7s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `P`
   +-[<scratch>/pkg/14_PC-16_2/main.telos:3:44]
 3 |   Self.a<R, S>(_ x: S) -> R where S <: R { P.up<R, S>(x) }
   :                                            ----
   :                                            `-- unresolved type `P`
   `----
````


<!-- spec section PC-17 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-17. Reification baseline
>
> - **Gate:** C now, then B(reify)
> - **Tests:** the handoff's unverified belief that `List<Int>` reification is already in the code.
>
> ```telos
> let a = List<Int>()
> System.print(a is List<Int>)
> System.print(a is List<String>)
> let d: Dynamic = a
> System.print(d is List<String>)
> ```
>
> Result (*observed*): **reification isn't in the code.** Both tests against `List<String>` give
> `type-test.erased-specialization`, "the runtime value identifies its class, but its type-argument
> specialization is erased here". At B(reify) the required output is `true`, `false`, `false`.
>
</blockquote>

### PC-17 — Reification baseline

- Gate: C now, then B(reify); block `14_PC-17_1` (spec line 545).
- Source (`main.telos`):

```telos
let a = List<Int>()
System.print(a is List<Int>)
System.print(a is List<String>)
let d: Dynamic = a
System.print(d is List<String>)
```

- `telos check` exit 3 (4.8s).
- check stderr:

````text
warning[type-test.always-true]: type test is always true: `List<Int>` is a subtype of `List<Int>`
   +-[<scratch>/pkg/14_PC-17_1/main.telos:2:14]
 2 | System.print(a is List<Int>)
   :              --------------
   :              `-- type test is always true: `List<Int>` is a subtype of `List<Int>`
   `----
error[type-test.erased-specialization]: cannot test this value against `List<String>` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here
   +-[<scratch>/pkg/14_PC-17_1/main.telos:3:14]
 3 | System.print(a is List<String>)
   :              -----------------
   :              `-- cannot test this value against `List<String>` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here
   `----
error[type-test.erased-specialization]: cannot test this value against `List<String>` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here
   +-[<scratch>/pkg/14_PC-17_1/main.telos:5:14]
 5 | System.print(d is List<String>)
   :              -----------------
   :              `-- cannot test this value against `List<String>` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here
   `----
````


<!-- spec section PC-18 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-18. Intersection types
>
> - **Gate:** C, `dev check`
> - **Tests:** whether `Proto<R & R2, S>` could accumulate requirements, the rejected alternative to
>   a declared `Me`.
>
> ```telos
> class P { Self.f<A, B>(_ x: A) -> A & B { ??? } }
> ```
>
> Result (*observed*): `syntax.unrecognized_token`, `expected ">"`, found `&`, on the equivalent in
> type-argument position. No `Intersection` exists in `telos-ast`, `telos-semantic` or `telos-core`.
> Yet `docs/spec/lang/typing/type/type.intersection.md` is normative, while
> `docs/spec/lang/typing/generic-constraints.md:866` lists intersection types as excluded, and `TypeDescriptor`
> has no variant. **The specs disagree.** The candidate avoids `&`, but this needs a decision either
> way.
>
</blockquote>

### PC-18 — Intersection types

- Gate: C, `dev check`; block `14_PC-18_1` (spec line 563).
- Source (`main.telos`):

```telos
class P { Self.f<A, B>(_ x: A) -> A & B { ??? } }
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected "{" or newline or member terminator before the unexpected token
  context:
    found: `&`
    expected: "{", newline or member terminator
  context: source: <scratch>/pkg/14_PC-18_1/main.telos
````


<!-- spec section PC-19 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### PC-19. Row inference through a generic argument
>
> - **Gate:** C, `dev check`
> - **Tests:** whether a row variable is solved when it sits inside a type argument. Every row-polymorphic
>   signature over `Proto<_, { **S }>` needs this.
> - **Required:** accepted.
>
> ```telos
> data Box<T>(value: T)
> type XR = { x: Int }
> class C {
>   Self.direct<**S>(_ r: { **S }) -> { **S } { r }
>   Self.nested<**S>(_ b: Box<{ **S }>) -> Box<{ **S }> { b }
>   Self.a(_ r: XR) -> XR { C.direct(r) }
>   Self.b(_ b: Box<XR>) -> Box<XR> { C.nested(b) }
> }
> ```
>
> Result (*observed*): `a` accepted. `b` rejected with `type.record.row_inference_underconstrained` and
> `type.generic.inference_conflict`. The definitions raised no diagnostic.
>
</blockquote>

### PC-19 — Row inference through a generic argument

- Gate: C, `dev check`; block `14_PC-19_1` (spec line 581).
- Source (`main.telos`):

```telos
data Box<T>(value: T)
type XR = { x: Int }
class C {
  Self.direct<**S>(_ r: { **S }) -> { **S } { r }
  Self.nested<**S>(_ b: Box<{ **S }>) -> Box<{ **S }> { b }
  Self.a(_ r: XR) -> XR { C.direct(r) }
  Self.b(_ b: Box<XR>) -> Box<XR> { C.nested(b) }
}
```

- `telos check` exit 3 (4.0s).
- check stderr:

````text
error[type.record.row_inference_underconstrained]: record row is underconstrained
   +-[<scratch>/pkg/14_PC-19_1/main.telos:7:37]
 7 |   Self.b(_ b: Box<XR>) -> Box<XR> { C.nested(b) }
   :                                     -----------
   :                                     `-- record row inference has insufficient constraints
   `----
error[type.generic.inference_conflict]: generic constraints conflict
   +-[<scratch>/pkg/14_PC-19_1/main.telos:7:37]
 7 |   Self.b(_ b: Box<XR>) -> Box<XR> { C.nested(b) }
   :                                     -----------
   :                                     `-- generic argument constraints conflict
   `----
  types:
    proven     class C
    inferred   Box<{**S}>
    assumed    Box<{x: Int}>
    declared   Box<{x: Int}>
  inference:
    inference for generic parameters:
      conflicting constraints (2)
  because:
    selected callable `nested(_)`
    the selected callable is an ordinary method
    its declared result is `Box<{**S}>`
    binding requires `Box<{x: Int}>` and the value produces `Box<{x: Int}>`
    binding read produces `Box<{x: Int}>`
    generic constraints have no common solution
````


