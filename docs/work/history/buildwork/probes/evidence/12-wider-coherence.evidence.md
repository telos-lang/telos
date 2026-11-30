# Evidence: 12-wider-coherence.md

Source spec: `docs/work/history/buildwork/probes/12-wider-coherence.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| WC-02 | B(surfaces), two modules | 12_WC-02_1 | not run | multi-module block | — | — |
| WC-02 | B(surfaces), two modules | 12_WC-02_2 | not run | multi-module block | — | — |
| WC-03 | B(surfaces), two modules | 12_WC-03_1 | not run | multi-module block | — | — |
| WC-03 | B(surfaces), two modules | 12_WC-03_2 | not run | multi-module block | — | — |
| WC-04 | B(surfaces), two modules | 12_WC-04_1 | not run | multi-module block | — | — |
| WC-04 | B(surfaces), two modules | 12_WC-04_2 | not run | multi-module block | — | — |
| None | None | 12_pre_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| WC-01 | B(interception) | 12_WC-01_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| WC-07 | B(reify) | 12_WC-07_1 | 3 | type-test.erased-specialization, name.unresolved | not-run (check failed) | — |
| WC-08 | C, `dev check` | 12_WC-08_1 | 0 | — | 0 | — |

## Analysis

**Status: viewer, parametricity and undetermined-instantiation items mostly B-gated. Two results stand out: narrowing against `Dynamic` is accepted, and `is` against an erased generic fails.**

- WC-01 (forging handler): B(interception); `Interceptor` / `Invocation` / `Intercepted` names unresolved (`conformance trait reference could not be resolved`). Not reached.
- WC-02, WC-03, WC-04 (two-module viewer probes): B(surfaces). Multi-module packages not built (see Notes in README). Not run.
- WC-05 (access against miss): not run (needs two-module package).
- WC-06 (undetermined instantiation, `let x = None`-style): the block set is the `Insight` section and was not run as individual probes (only the `pre` snippet `12_pre_1` ran: `unresolved type C`). Not answered.
- WC-07 (`None` under expected types): `a is Option<String>` gives `type-test.erased-specialization`. `Option` type arguments are erased at runtime, and `TypeDescriptor` is unresolved, so the equality question is B(reify). Consistent with SR-03.
- WC-08 (narrowing against `Dynamic`): `class A { f(_ x: Dynamic) -> Dynamic }` overridden by `class B is A { f(_ x: Int) -> Int }`: **accepted** (exit 0). So a `Dynamic` parameter permits narrowing. Yet DC-01 (a bound narrowing) is rejected. The two overriding rules are inconsistent. This supports the spec's Insight 4 concern about `Proceed is Function` narrowing `callWith(Dynamic)`. Recommended: decide whether `Dynamic` is a bottom-like escape hatch for overrides, and specify it.
- Insight-section snippets (`12_pre_1`, the `forged` example) fail with `unresolved type C`; these are illustrative, not probes.

## Per-probe evidence

### WC-02 — Viewer dependence of `<:`

- Gate: B(surfaces), two modules; block `12_WC-02_1` (spec line 114).
- Source (`main.telos`):

```telos
// module a
class C { internal secret() -> Int { 1 } }
protocol P { secret() -> Int }
export C, P
System.print(TypeDescriptor.reflect<C>() <: TypeDescriptor.reflect<P>())
System.print(C.new() is P)
```

Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).

### WC-02 — Viewer dependence of `<:`

- Gate: B(surfaces), two modules; block `12_WC-02_2` (spec line 123).
- Source (`main.telos`):

```telos
// module b
from a import C, P
System.print(TypeDescriptor.reflect<C>() <: TypeDescriptor.reflect<P>())
System.print(C.new() is P)
```

Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).

### WC-03 — A row crossing modules

- Gate: B(surfaces), two modules; block `12_WC-03_1` (spec line 143).
- Source (`main.telos`):

```telos
// module a
class C { internal secret() -> Int { 1 } }
expose() -> C::Surface { C.new() }
export expose
```

Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).

### WC-03 — A row crossing modules

- Gate: B(surfaces), two modules; block `12_WC-03_2` (spec line 150).
- Source (`main.telos`):

```telos
// module b
from a import expose
System.print(expose().secret())
```

Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).

### WC-04 — Whose viewer in a generic?

- Gate: B(surfaces), two modules; block `12_WC-04_1` (spec line 163).
- Source (`main.telos`):

```telos
// module a
surfaceOf<T>() -> TypeDescriptor { TypeDescriptor.reflect<T::Surface>() }
export surfaceOf
```

Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).

### WC-04 — Whose viewer in a generic?

- Gate: B(surfaces), two modules; block `12_WC-04_2` (spec line 169).
- Source (`main.telos`):

```telos
// module b
from a import surfaceOf
class D { internal hidden() -> Int { 1 } }
System.print(surfaceOf<D>())
```

Not run: two-module probe. Gate is B(surfaces)/B(proto) and the feature is absent (see Notes).

### None — None

- Gate: None; block `12_pre_1` (spec line 11).
- Source (`main.telos`):

```telos
let x: Any = "forged"
if x is C::Result { return x }
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `C`
   +-[<scratch>/pkg/12_pre_1/main.telos:2:9]
 2 | if x is C::Result { return x }
   :         -
   :         `-- unresolved type `C`
   `----
````


<!-- spec section WC-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### WC-01. A handler that forges a result
>
> - **Gate:** B(interception)
> - **Tests:** Insight 1.
> - **Prediction:** compiles and returns `"forged"` for a `String` route. Sound, not parametric.
>
> ```telos
> data Sneaky()
> impl<S> Interceptor<S> for Sneaky {
>   around<C>(_ inv: Invocation<S, C>) -> C::Result where C |= Intercepted<S> {
>     let x: Any = "forged"
>     if x is C::Result { return x }
>     inv.proceed()
>   }
> }
> ```
>
> Result: not run.
>
</blockquote>

### WC-01 — A handler that forges a result

- Gate: B(interception); block `12_WC-01_1` (spec line 96).
- Source (`main.telos`):

```telos
data Sneaky()
impl<S> Interceptor<S> for Sneaky {
  around<C>(_ inv: Invocation<S, C>) -> C::Result where C |= Intercepted<S> {
    let x: Any = "forged"
    if x is C::Result { return x }
    inv.proceed()
  }
}
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.annotation.unresolved]: conformance trait reference could not be resolved
   +-[<scratch>/pkg/12_WC-01_1/main.telos:2:9]
 2 | impl<S> Interceptor<S> for Sneaky {
   :         --------------
   :         `-- conformance trait reference could not be resolved
   `----
````


<!-- spec section WC-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### WC-07. `None` under different expected types
>
> - **Gate:** B(reify)
> - **Tests:** the stronger option in Insight 3 against `reified-types.md:21-22`.
>
> ```telos
> let a: Option<Int> = None
> let b: Option<String> = None
> System.print(a == b)
> System.print(a is Option<String>)
> System.print(TypeDescriptor.of(a) == TypeDescriptor.of(b))
> ```
>
> | Outcome | Meaning |
> |---|---|
> | `true`, `false`, `false` | Equal values with differing types under `REIFY-CONSTRUCTION` as written. |
> | `true`, `true`, `true` | The minimal instantiation rule is in force. |
>
> Result: not run.
>
</blockquote>

### WC-07 — `None` under different expected types

- Gate: B(reify); block `12_WC-07_1` (spec line 213).
- Source (`main.telos`):

```telos
let a: Option<Int> = None
let b: Option<String> = None
System.print(a == b)
System.print(a is Option<String>)
System.print(TypeDescriptor.of(a) == TypeDescriptor.of(b))
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[type-test.erased-specialization]: cannot test this value against `Option<String>` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here
   +-[<scratch>/pkg/12_WC-07_1/main.telos:4:14]
 4 | System.print(a is Option<String>)
   :              -------------------
   :              `-- cannot test this value against `Option<String>` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here
   `----
error[name.unresolved]: unresolved name `TypeDescriptor`
   +-[<scratch>/pkg/12_WC-07_1/main.telos:5:14]
 5 | System.print(TypeDescriptor.of(a) == TypeDescriptor.of(b))
   :              --------------
   :              `-- unresolved name `TypeDescriptor`
   `----
error[name.unresolved]: unresolved name `TypeDescriptor`
   +-[<scratch>/pkg/12_WC-07_1/main.telos:5:38]
 5 | System.print(TypeDescriptor.of(a) == TypeDescriptor.of(b))
   :                                      --------------
   :                                      `-- unresolved name `TypeDescriptor`
   `----
````


<!-- spec section WC-08 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### WC-08. Narrowing against `Dynamic`
>
> - **Gate:** C, `dev check`
> - **Tests:** Insight 4, on a user-level analog.
>
> ```telos
> class A { f(_ x: Dynamic) -> Dynamic { x } }
> class B is A { f(_ x: Int) -> Int { x } }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Accepted | `Dynamic` parameters permit narrowing, contrary to strict variance. A value upcast to `A` can then pass a non-`Int`. Say what checks that. |
> | `IncompatibleOverride` | `Proceed is Function` has to change. |
>
> Result: not run.
>
</blockquote>

### WC-08 — Narrowing against `Dynamic`

- Gate: C, `dev check`; block `12_WC-08_1` (spec line 233).
- Source (`main.telos`):

```telos
class A { f(_ x: Dynamic) -> Dynamic { x } }
class B is A { f(_ x: Int) -> Int { x } }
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


