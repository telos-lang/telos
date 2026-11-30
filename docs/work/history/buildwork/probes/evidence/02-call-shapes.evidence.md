# Evidence: 02-call-shapes.md

Source spec: `docs/work/history/buildwork/probes/02-call-shapes.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| CS-01 | C, `dev check` | 02_CS-01_1 | 0 | — | 0 | — |
| CS-01 | C, `dev check` | 02_CS-01_2 | 3 | type.call.argument_mismatch | not-run (check failed) | — |
| CS-02 | C, both `dev check` and `dev run` | 02_CS-02_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| CS-03 | C, `dev check` | 02_CS-03_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| CS-04 | C, `dev check` | 02_CS-04_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| CS-04 | C, `dev check` | 02_CS-04_2 | 0 | — | 0 | — |
| CS-05 | C, `dev check` | 02_CS-05_1 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| CS-05 | C, `dev check` | 02_CS-05_2 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| CS-06 | C, `dev check` | 02_CS-06_1 | 3 | type.annotation.unsupported | not-run (check failed) | — |
| CS-06 | C, `dev check` | 02_CS-06_2 | 3 | syntax.message | not-run (check failed) | — |
| CS-06 | C, `dev check` | 02_CS-06_3 | 0 | — | 0 | — |
| CS-07 | C, `dev run` | 02_CS-07_1 | 0 | — | 5 | — |
| CS-07 | C, `dev run` | 02_CS-07_1_nw | 0 | — | 0 | #name=(_) ⏎ (1) ⏎ #[_]=(_) ⏎ (2, 3) ⏎ #[_,debug]=(_) ⏎ (2, true, 3) |

## Analysis

**Status: element reading of `*xs: T` confirmed. Other forms blocked or unexpected.**

- CS-01 confirmed: `*xs: Int` is per-entry. `C.a(1, 2)` checks (exit 0); `C.a(1, "bad")` fails with `type.call.argument_mismatch` ("argument conflicts with parameter type"). This matches the spec's element-reading prediction.
- CS-02 (`*xs: PositionalPack<Int>`) fails with `unresolved type PositionalPack` (name not visible to user packages, see 01). The whole-pack-annotation question is therefore not answered. The corpus fixtures that use this spelling (`rest/rest_lanes.telos`, `rest/rest_coexistence.telos`) are consequently not valid under current names. II-05 shows the same.
- CS-03 (the same annotation, used with `Pack(1), Pack(2)`) fails for the same unresolved name.
- CS-04_1 (`***xs: ***Pack<Int, debug: Bool>`) is a parse error at `<`/`:` (labeled type args). CS-04_2 (`***xs: ***(Int, debug: Bool)`) checks and runs (exit 0), so the Tuple-operand lane form is accepted, as the spec expected. The Pack-operand form is not reachable because of the parse error.
- CS-05_1 (`***xs: ***A` with `A <: Pack<***: ...>`) and CS-05_2 (`***xs: ***S::Arguments`) both fail: `cannot project complete lane from TypeId(...)`. This is a checker error, not a symbolic outcome. It is the table's "failed to project" row, so `project_complete` does not stay symbolic for abstract operands. This is a real blocker for L1 as spelled.
- CS-06_1 (`(*Int) -> Int`): `invalid callable type-pack expansion: cannot project positional lane`. CS-06_2 (`(*: Int) -> Int`): parse error because a "structural remainder is not permitted in callable parameter list". CS-06_3 (`<*Ts>(_ f: (*Ts) -> Int)`) accepted. So the callable remainder spelling `(*: Int)` is rejected in parameter lists and `(*Int)` is rejected as a type, while the generic form is accepted. Neither reading of `(*: T) -> R` is usable.
- CS-07_1 (setter transport, `dev run`): the dNU handler receives `#name=` with args `(1)`, `#[_]=` with `(2, 3)`, and `#[_,debug]=` with `(2, true, 3)`. The assigned value is the last positional argument. This is the BW-062 behaviour and the runtime already matches it. Note: the probe's `Spy.new()` failed, so these numbers come from the `Spy()` variant (`_nw`).
- CS-P1 is desk only (no run).

## Per-probe evidence

<!-- spec section CS-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### CS-01. Element reading baseline
>
> - **Gate:** C, `dev check`
> - **Tests:** `*xs: T` is per entry. Re-establishes `rest_plain_annotation_remains_element_contract`.
> - **Spec prediction:** the first accepted, the second an argument mismatch.
>
> ```telos
> class C {
>   Self.a(*xs: Int) -> Int { xs.size }
>   Self.run() -> Int { C.a(1, 2) }
> }
> ```
>
> ```telos
> class C {
>   Self.a(*xs: Int) -> Int { xs.size }
>   Self.run() -> Int { C.a(1, "bad") }
> }
> ```
>
> Result: not run.
>
</blockquote>

### CS-01 — Element reading baseline

- Gate: C, `dev check`; block `02_CS-01_1` (spec line 74).
- Source (`main.telos`):

```telos
class C {
  Self.a(*xs: Int) -> Int { xs.size }
  Self.run() -> Int { C.a(1, 2) }
}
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


### CS-01 — Element reading baseline

- Gate: C, `dev check`; block `02_CS-01_2` (spec line 81).
- Source (`main.telos`):

```telos
class C {
  Self.a(*xs: Int) -> Int { xs.size }
  Self.run() -> Int { C.a(1, "bad") }
}
```

- `telos check` exit 3 (3.8s).
- check stderr:

````text
error[type.call.argument_mismatch]: argument conflicts with parameter type
   +-[<scratch>/pkg/02_CS-01_2/main.telos:3:30]
 3 |   Self.run() -> Int { C.a(1, "bad") }
   :                              -----
   :                              `-- required `Int`
   :                              -----
   :                              `-- proven `String`
   `----
  types:
    proven     String
    required   Int
  because:
    `String` is not assignable to `Int`
    this context requires `Int` (CallableSignature)
    argument 1 produces `String`; parameter requires `Int`
````


<!-- spec section CS-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### CS-02. Whole-pack annotation as the corpus writes it
>
> - **Gate:** C, both `dev check` and `dev run`
> - **Tests:** which reading is real, and whether `dev run` enforces it.
> - **Spec prediction:** `dev check` rejects under the element reading. The fixture
>   suggests `dev run` passes.
>
> ```telos
> class C {
>   Self.b(*xs: PositionalPack<Int>) -> Int { xs.size }
> }
> System.print(C.b(1, 2))
> ```
>
> | `dev check` | `dev run` | Meaning |
> |---|---|---|
> | rejects | prints 2 | Fixtures are wrong under the checker, or `dev run` skips the contract. Decide which. |
> | accepts | prints 2 | A whole-pack special case exists that `declaration_signature.rs` doesn't show. Find it. |
> | rejects | fails | Fixtures are stale. |
>
> Result: not run.
>
</blockquote>

### CS-02 — Whole-pack annotation as the corpus writes it

- Gate: C, both `dev check` and `dev run`; block `02_CS-02_1` (spec line 97).
- Source (`main.telos`):

```telos
class C {
  Self.b(*xs: PositionalPack<Int>) -> Int { xs.size }
}
System.print(C.b(1, 2))
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `PositionalPack`
   +-[<scratch>/pkg/02_CS-02_1/main.telos:2:15]
 2 |   Self.b(*xs: PositionalPack<Int>) -> Int { xs.size }
   :               --------------
   :               `-- unresolved type `PositionalPack`
   `----
````


<!-- spec section CS-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### CS-03. Element reading taken literally
>
> - **Gate:** C, `dev check`
> - **Tests:** the other side of CS-02.
> - **Spec prediction:** accepted under the element reading.
>
> ```telos
> class C {
>   Self.b(*xs: PositionalPack<Int>) -> Int { xs.size }
>   Self.run() -> Int { C.b(Pack(1), Pack(2)) }
> }
> ```
>
> Result: not run.
>
</blockquote>

### CS-03 — Element reading taken literally

- Gate: C, `dev check`; block `02_CS-03_1` (spec line 118).
- Source (`main.telos`):

```telos
class C {
  Self.b(*xs: PositionalPack<Int>) -> Int { xs.size }
  Self.run() -> Int { C.b(Pack(1), Pack(2)) }
}
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `PositionalPack`
   +-[<scratch>/pkg/02_CS-03_1/main.telos:2:15]
 2 |   Self.b(*xs: PositionalPack<Int>) -> Int { xs.size }
   :               --------------
   :               `-- unresolved type `PositionalPack`
   `----
````


<!-- spec section CS-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### CS-04. Lane annotation with a proper product operand
>
> - **Gate:** C, `dev check`
> - **Tests:** whether `***X` accepts a proper Pack type. L1 needs this. A Tuple
>   operand has precedent in `*args: *(Animal, String)` (`rest_contracts.rs:54`).
> - **Spec prediction:** unknown for Pack, accepted for Tuple.
>
> ```telos
> class C {
>   Self.a(***xs: ***Pack<Int, debug: Bool>) -> Int { xs.size }
>   Self.run() -> Int { C.a(1, debug: true) }
> }
> ```
>
> ```telos
> class C {
>   Self.a(***xs: ***(Int, debug: Bool)) -> Int { xs.size }
>   Self.run() -> Int { C.a(1, debug: true) }
> }
> ```
>
> Result: not run.
>
</blockquote>

### CS-04 — Lane annotation with a proper product operand

- Gate: C, `dev check`; block `02_CS-04_1` (spec line 134).
- Source (`main.telos`):

```telos
class C {
  Self.a(***xs: ***Pack<Int, debug: Bool>) -> Int { xs.size }
  Self.run() -> Int { C.a(1, debug: true) }
}
```

- `telos check` exit 3 (2.7s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `:`
    expected: ">"
  context: source: <scratch>/pkg/02_CS-04_1/main.telos
````


### CS-04 — Lane annotation with a proper product operand

- Gate: C, `dev check`; block `02_CS-04_2` (spec line 141).
- Source (`main.telos`):

```telos
class C {
  Self.a(***xs: ***(Int, debug: Bool)) -> Int { xs.size }
  Self.run() -> Int { C.a(1, debug: true) }
}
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
(empty)
````


<!-- spec section CS-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### CS-05. Lane annotation with an abstract operand
>
> - **Gate:** C, `dev check`
> - **Tests:** the form `perform` needs, where the operand is a parameter or a
>   projection. `project_complete` must stay symbolic rather than fail.
> - **Spec prediction:** unknown. This is the key feasibility check for L1.
>
> ```telos
> class C {
>   Self.a<A>(***xs: ***A) -> Int where A <: Pack<***: ...> { xs.size }
> }
> ```
>
> ```telos
> trait Shape { type Arguments }
> class C {
>   Self.b<S>(_ s: S, ***xs: ***S::Arguments) -> Int where S |= Shape { xs.size }
> }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Both accepted | The `perform` spelling works with L1. |
> | Failed to project | `project_complete` needs symbolic support, or `Arguments` must stay a static pack (L2). |
>
> Result: not run.
>
</blockquote>

### CS-05 — Lane annotation with an abstract operand

- Gate: C, `dev check`; block `02_CS-05_1` (spec line 157).
- Source (`main.telos`):

```telos
class C {
  Self.a<A>(***xs: ***A) -> Int where A <: Pack<***: ...> { xs.size }
}
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[type.annotation.unsupported]: failed to project Complete: cannot project complete lane from TypeId(4677) with kind KindId(0)
   +-[<scratch>/pkg/02_CS-05_1/main.telos:2:20]
 2 |   Self.a<A>(***xs: ***A) -> Int where A <: Pack<***: ...> { xs.size }
   :                    ----
   :                    `-- failed to project Complete: cannot project complete lane from TypeId(4677) with kind KindId(0)
   `----
````


### CS-05 — Lane annotation with an abstract operand

- Gate: C, `dev check`; block `02_CS-05_2` (spec line 163).
- Source (`main.telos`):

```telos
trait Shape { type Arguments }
class C {
  Self.b<S>(_ s: S, ***xs: ***S::Arguments) -> Int where S |= Shape { xs.size }
}
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[type.annotation.unsupported]: failed to project Complete: cannot project complete lane from TypeId(4678) with kind KindId(0)
   +-[<scratch>/pkg/02_CS-05_2/main.telos:3:28]
 3 |   Self.b<S>(_ s: S, ***xs: ***S::Arguments) -> Int where S |= Shape { xs.size }
   :                            ---------------
   :                            `-- failed to project Complete: cannot project complete lane from TypeId(4678) with kind KindId(0)
   `----
````


<!-- spec section CS-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### CS-06. Callable type spellings
>
> - **Gate:** C, `dev check`
> - **Tests:** which spelling exists and what it means. A search found no callable
>   rest type in `packages/` or `telos-semantic/tests`, only the classifier form
>   `(*Type) -> Type` (`docs/spec/lang/typing/type-level-domains.md:266`).
> - **Spec prediction:** unknown.
>
> ```telos
> let f: (*Int) -> Int = |*xs| { xs.size }
> System.print(f.call(1, 2))
> ```
>
> ```telos
> let f: (*: Int) -> Int = |*xs| { xs.size }
> System.print(f.call(1, 2))
> ```
>
> ```telos
> class C {
>   Self.a<*Ts>(_ f: (*Ts) -> Int) -> Int { 0 }
> }
> ```
>
> Result: not run.
>
</blockquote>

### CS-06 — Callable type spellings

- Gate: C, `dev check`; block `02_CS-06_1` (spec line 185).
- Source (`main.telos`):

```telos
let f: (*Int) -> Int = |*xs| { xs.size }
System.print(f.call(1, 2))
```

- `telos check` exit 3 (3.1s).
- check stderr:

````text
error[type.annotation.unsupported]: invalid callable type-pack expansion: cannot project positional lane from TypeId(179) with kind KindId(0)
   +-[<scratch>/pkg/02_CS-06_1/main.telos:1:9]
 1 | let f: (*Int) -> Int = |*xs| { xs.size }
   :         ----
   :         `-- invalid callable type-pack expansion: cannot project positional lane from TypeId(179) with kind KindId(0)
   `----
````


### CS-06 — Callable type spellings

- Gate: C, `dev check`; block `02_CS-06_2` (spec line 190).
- Source (`main.telos`):

```telos
let f: (*: Int) -> Int = |*xs| { xs.size }
System.print(f.call(1, 2))
```

- `telos check` exit 3 (2.9s).
- check stderr:

````text
error[syntax.message]: structural remainder is not permitted in callable parameter list
  context: source: <scratch>/pkg/02_CS-06_2/main.telos
````


### CS-06 — Callable type spellings

- Gate: C, `dev check`; block `02_CS-06_3` (spec line 195).
- Source (`main.telos`):

```telos
class C {
  Self.a<*Ts>(_ f: (*Ts) -> Int) -> Int { 0 }
}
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


<!-- spec section CS-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### CS-07. Setter and subscript transport today
>
> - **Gate:** C, `dev run`
> - **Tests:** what `Message` carries today for assigned values, against
>   `arguments.md:774-825` and BW-062.
> - **Spec prediction:** a separate assigned value per `arguments.md`. Unknown in code.
>
> ```telos
> class Spy {
>   doesNotUnderstand(_ message: Dynamic) -> Dynamic {
>     System.print(message.selector)
>     System.print(message.args)
>     return ()
>   }
> }
> let s = Spy.new()
> s.name = 1
> s[2] = 3
> s[2, debug: true] = 3
> ```
>
> | Outcome | Meaning |
> |---|---|
> | `args` includes the value | The runtime already matches BW-062. |
> | `args` excludes it | BW-062 needs a runtime change as well as a fold. Size it. |
>
> Result: not run.
>
</blockquote>

### CS-07 — Setter and subscript transport today

- Gate: C, `dev run`; block `02_CS-07_1` (spec line 210).
- Source (`main.telos`):

```telos
class Spy {
  doesNotUnderstand(_ message: Dynamic) -> Dynamic {
    System.print(message.selector)
    System.print(message.args)
    return ()
  }
}
let s = Spy.new()
s.name = 1
s[2] = 3
s[2, debug: true] = 3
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
- `telos run` exit 5 (3.0s).
- run stdout:

````text
(empty)
````

- run stderr:

````text
error[toolchain.error]: NativeOrigin { source: Runtime(Raise { error: <obj ObjRef(7585v1)>, rendered: "<class Spy> does not understand 'new()'", traceback: None, help: None }), class: Symbol(429), selector: Symbol(664) }
  note: exit class: Runtime
````


### CS-07 — Setter and subscript transport today [variant: .new() replaced by ()]

- Gate: C, `dev run`; block `02_CS-07_1_nw` (spec line 210).
- Source (`main.telos`):

```telos
class Spy {
  doesNotUnderstand(_ message: Dynamic) -> Dynamic {
    System.print(message.selector)
    System.print(message.args)
    return ()
  }
}
let s = Spy()
s.name = 1
s[2] = 3
s[2, debug: true] = 3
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
#name=(_)
(1)
#[_]=(_)
(2, 3)
#[_,debug]=(_)
(2, true, 3)
````


