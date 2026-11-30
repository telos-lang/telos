# Evidence: 11-decidability.md

Source spec: `docs/work/history/buildwork/probes/11-decidability.md` (probes run at commit `575b7e6ad`, worktree clean except the new `evidence/` directory).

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
| DC-01 | C, `dev check` | 11_DC-01_1 | 3 | type.override.incompatible | not-run (check failed) | — |
| DC-02 | C, `dev check`, depending on rank-2 callable syntax | 11_DC-02_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| DC-03 | C, `dev check` | 11_DC-03_1 | 0 | — | 0 | — |
| DC-04 | C, `dev check` | 11_DC-04_1 | 0 | — | 0 | — |
| DC-05 | C, `dev check`, one file each | 11_DC-05_1 | 70 | compiler.program_compile.failed | not-run (check failed) | — |
| DC-05 | C, `dev check`, one file each | 11_DC-05_2 | 3 | type.alias.cycle | not-run (check failed) | — |
| DC-06 | B(surfaces) | 11_DC-06_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| DC-06 | B(surfaces) | 11_DC-06_2 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| DC-07 | B(reify) | 11_DC-07_1 | 3 | type.annotation.unresolved | not-run (check failed) | — |
| DC-08 | B(surfaces, reify) | 11_DC-08_1 | 3 | syntax.unrecognized_token | not-run (check failed) | — |
| DC-08 | B(surfaces, reify) | 11_DC-08_2 | 3 | syntax.unrecognized_token | not-run (check failed) | — |

## Analysis

**Status: the most important result here is DC-03 (expansive inheritance accepted). Override-bound and declaration cycle results are mixed.**

- DC-01 (contravariant override bound): the implementation rejects `where T <: Number` overriding `where T <: Int` with `type.override.incompatible`. The ratified rule says accepted. This matches the code's kernel-style "same bounds" rule (the spec text overclaims, as the spec says).
- DC-02 (rank-2 callable type): parse error at `T`. No rank-2 callable types exist today, so Threat 1 does not open through callable types yet.
- DC-03 (expansive inheritance: `class N<-Z> {}`, `class C<X> is N<N<C<C<X>>>> {}`, query `a(_ x: C<Int>) -> N<C<Int>> { x }`): **accepted** (`dev check` / artifact check exit 0), with no budget error and no rejection at declaration. The spec requires rejection or a clean diagnostic, and says "accepted: check the derivation, this would be a soundness bug". The derivation was **not** examined here. Recommended next step: trace the `<:` derivation for `C<Int> <: N<C<Int>>` in `telos-semantic/src/types/relation.rs` to see whether it is justified or whether the cycle is cut unsoundly. Treat as an open soundness question, not a confirmed bug.
- DC-04 (multiple instantiation `impl Tr<Int>` and `impl Tr<String>` for one class): accepted. So the third Kennedy–Pierce ingredient is present. Together with DC-03 this is the risk combination the spec describes.
- DC-05_1 (`type L = { next?: L }` / `type M = { next?: M }` and `a(_ x: L) -> M { x }`): **internal error**, exit 70, `compiler.program_compile.failed: semantic update blocked: SuppressedDependency`. A recursive structural alias crashes the checker path with an internal diagnostic. The same internal error appears in PC-13 (recursive structural types). Report as a bug.
- DC-05_2 (`type T = (Int, T)`): rejected, `type.alias.cycle`. Good.
- DC-06 (recursive protocols): parse error at `Tree` (protocol-with-`->` syntax). B(surfaces), not reached.
- DC-07 (polymorphic recursion): `class G` and `G.f<Int>` gives `unresolved type G` (probe spelling conflict with a type-parameter convention), not tested. B(reify) anyway.
- DC-08 (partial operators in a frame): parse errors. Not tested.
- DC-09 (order independence): Rust test, not written.

## Per-probe evidence

<!-- spec section DC-01 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### DC-01. Override bounds
>
> - **Gate:** C, `dev check`
> - **Tests:** implemented rule against the ratified one.
> - **Ratified:** accepted (contravariant). **Code prediction:** `IncompatibleOverride`.
>
> ```telos
> class A { f<T>(_ x: T) -> Int where T <: Int { 0 } }
> class B is A { f<T>(_ x: T) -> Int where T <: Number { 0 } }
> ```
>
> Result: not run.
>
</blockquote>

### DC-01 — Override bounds

- Gate: C, `dev check`; block `11_DC-01_1` (spec line 96).
- Source (`main.telos`):

```telos
class A { f<T>(_ x: T) -> Int where T <: Int { 0 } }
class B is A { f<T>(_ x: T) -> Int where T <: Number { 0 } }
```

- `telos check` exit 3 (3.4s).
- check stderr:

````text
error[type.override.incompatible]: override `f(_)` is incompatible with the inherited contract from `A`
   +-[<scratch>/pkg/11_DC-01_1/main.telos:2:16]
 2 | class B is A { f<T>(_ x: T) -> Int where T <: Number { 0 } }
   :                -------------------------------------------
   :                `-- override `f(_)` is incompatible with the inherited contract from `A`
   `----
````


<!-- spec section DC-02 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### DC-02. Generic callable bounds
>
> - **Gate:** C, `dev check`, depending on rank-2 callable syntax
> - **Tests:** the same rule on route subtyping rather than overrides.
>
> ```telos
> class P {
>   Self.a(_ f: <T>(T) -> Int where T <: Number) -> (<T>(T) -> Int where T <: Int) { f }
> }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Parse error | No rank-2 callable types today. Threat 1 only opens with `Family` and generic routes. |
> | Rejected | Equal-bound in practice. |
> | Accepted | Full F<: rule is live. Prioritize the restriction. |
>
> Result: not run.
>
</blockquote>

### DC-02 — Generic callable bounds

- Gate: C, `dev check`, depending on rank-2 callable syntax; block `11_DC-02_1` (spec line 108).
- Source (`main.telos`):

```telos
class P {
  Self.a(_ f: <T>(T) -> Int where T <: Number) -> (<T>(T) -> Int where T <: Int) { f }
}
```

- `telos check` exit 3 (3.3s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ")" before the unexpected token
  context:
    found: `T`
    expected: ")"
  context: source: <scratch>/pkg/11_DC-02_1/main.telos
````


<!-- spec section DC-03 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### DC-03. Expansive inheritance
>
> - **Gate:** C, `dev check`
> - **Tests:** the Kennedy and Pierce example. Each step grows:
>   `C<Int> <: N<C<Int>>`, then `C<Int> <: N<C<C<Int>>>`, then `C<C<Int>> <: N<C<C<Int>>>`,
>   and so on.
> - **Required:** rejected at declaration, or a clean diagnostic at the query.
>
> ```telos
> class N<-Z> {}
> class C<X> is N<N<C<C<X>>>> {}
> class P { Self.a(_ x: C<Int>) -> N<C<Int>> { x } }
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Rejected at `C` | The restriction exists. |
> | `BudgetExceeded` at the query | Static side is safe, but runtime `<:` can't use this path. |
> | Hang or crash | Report at once. |
> | Accepted | Check the derivation. This would be a soundness bug. |
>
> Result: not run.
>
</blockquote>

### DC-03 — Expansive inheritance

- Gate: C, `dev check`; block `11_DC-03_1` (spec line 130).
- Source (`main.telos`):

```telos
class N<-Z> {}
class C<X> is N<N<C<C<X>>>> {}
class P { Self.a(_ x: C<Int>) -> N<C<Int>> { x } }
```

- `telos check` exit 0 (4.7s).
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


<!-- spec section DC-04 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### DC-04. Multiple instantiation
>
> - **Gate:** C, `dev check`
> - **Tests:** the third Kennedy and Pierce ingredient.
>
> ```telos
> trait Tr<T> {}
> class C {}
> impl Tr<Int> for C {}
> impl Tr<String> for C {}
> ```
>
> Result: not run.
>
</blockquote>

### DC-04 — Multiple instantiation

- Gate: C, `dev check`; block `11_DC-04_1` (spec line 150).
- Source (`main.telos`):

```telos
trait Tr<T> {}
class C {}
impl Tr<Int> for C {}
impl Tr<String> for C {}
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


<!-- spec section DC-05 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### DC-05. Recursive structural aliases
>
> - **Gate:** C, `dev check`, one file each
> - **Tests:** whether recursive aliases exist, and what the relation does.
> - **Coinductive answer:** accepted. **Prediction from `relation.rs`:** refused or rejected.
>
> ```telos
> type L = { next?: L }
> type M = { next?: M }
> class P { Self.a(_ x: L) -> M { x } }
> ```
>
> ```telos
> type T = (Int, T)
> ```
>
> Result: not run.
>
</blockquote>

### DC-05 — Recursive structural aliases

- Gate: C, `dev check`, one file each; block `11_DC-05_1` (spec line 165).
- Source (`main.telos`):

```telos
type L = { next?: L }
type M = { next?: M }
class P { Self.a(_ x: L) -> M { x } }
```

- `telos check` exit 70 (3.1s).
- check stderr:

````text
error[compiler.program_compile.failed]: semantic update blocked: SuppressedDependency
````


### DC-05 — Recursive structural aliases

- Gate: C, `dev check`, one file each; block `11_DC-05_2` (spec line 171).
- Source (`main.telos`):

```telos
type T = (Int, T)
```

- `telos check` exit 3 (3.6s).
- check stderr:

````text
error[type.alias.cycle]: type alias `T` participates in a cycle
   +-[<scratch>/pkg/11_DC-05_2/main.telos:1:1]
 1 | type T = (Int, T)
   : -----------------
   : `-- type alias `T` participates in a cycle
   `----
````


<!-- spec section DC-06 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### DC-06. Recursive protocols
>
> - **Gate:** B(surfaces)
> - **Tests:** `PROT-STRUCTURAL-EQ` across recursion, and a non-regular case.
> - **Required:** the first `true`. The second rejected at declaration.
>
> ```telos
> protocol Tree { children -> List<Tree> }
> protocol Tree2 { children -> List<Tree2> }
> System.print(TypeDescriptor.reflect<Tree>() == TypeDescriptor.reflect<Tree2>())
> ```
>
> ```telos
> protocol P<T> { wrap -> P<List<T>> }
> class X { Self.a(_ x: P<Int>) -> P<Number> { x } }
> ```
>
> Result: not run.
>
</blockquote>

### DC-06 — Recursive protocols

- Gate: B(surfaces); block `11_DC-06_1` (spec line 183).
- Source (`main.telos`):

```telos
protocol Tree { children -> List<Tree> }
protocol Tree2 { children -> List<Tree2> }
System.print(TypeDescriptor.reflect<Tree>() == TypeDescriptor.reflect<Tree2>())
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `Tree`
    expected: ";", newline
  context: source: <scratch>/pkg/11_DC-06_1/main.telos
````


### DC-06 — Recursive protocols

- Gate: B(surfaces); block `11_DC-06_2` (spec line 189).
- Source (`main.telos`):

```telos
protocol P<T> { wrap -> P<List<T>> }
class X { Self.a(_ x: P<Int>) -> P<Number> { x } }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `P`
    expected: ";", newline
  context: source: <scratch>/pkg/11_DC-06_2/main.telos
````


<!-- spec section DC-07 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### DC-07. Polymorphic recursion at runtime
>
> - **Gate:** B(reify)
> - **Tests:** runtime interning, against "hash-consed" and the cost section.
> - **Measure:** elapsed time, interned type count and memory at `n` of 10, 100, 1000 and 10000.
>
> ```telos
> class G {
>   Self.f<T>(_ n: Int) -> Int {
>     if n == 0 { 0 } else { G.f<List<T>>(n - 1) }
>   }
> }
> System.print(G.f<Int>(1000))
> ```
>
> | Outcome | Meaning |
> |---|---|
> | Linear, retained forever | Interned types leak by program input. Decide on weak interning or a limit. |
> | Limit reached | Name the error. `ResourceExhausted` exists (BW-051), but `REFL-TOTAL` must allow it. |
>
> Result: not run.
>
</blockquote>

### DC-07 — Polymorphic recursion at runtime

- Gate: B(reify); block `11_DC-07_1` (spec line 202).
- Source (`main.telos`):

```telos
class G {
  Self.f<T>(_ n: Int) -> Int {
    if n == 0 { 0 } else { G.f<List<T>>(n - 1) }
  }
}
System.print(G.f<Int>(1000))
```

- `telos check` exit 3 (3.2s).
- check stderr:

````text
error[type.annotation.unresolved]: unresolved type `G`
   +-[<scratch>/pkg/11_DC-07_1/main.telos:3:28]
 3 |     if n == 0 { 0 } else { G.f<List<T>>(n - 1) }
   :                            ---
   :                            `-- unresolved type `G`
   `----
error[type.annotation.unresolved]: unresolved type `G`
   +-[<scratch>/pkg/11_DC-07_1/main.telos:6:14]
 6 | System.print(G.f<Int>(1000))
   :              ---
   :              `-- unresolved type `G`
   `----
````


<!-- spec section DC-08 -->

Spec text, verbatim from the probe file (predictions are the spec author's, not results):

<blockquote>

> ### DC-08. Partial operators in a frame
>
> - **Gate:** B(surfaces, reify)
> - **Tests:** Threat 5.
> - **Required:** both rejected at definition, under the candidate rule.
>
> ```telos
> conflict<A, B>() -> TypeDescriptor { TypeDescriptor.reflect<Merge<A, B>>() }
> ```
>
> ```telos
> pick<T, I: Int>() -> TypeDescriptor where T <: (...) { TypeDescriptor.reflect<T::At<I>>() }
> ```
>
> Then, if accepted, call `conflict` with conflicting routes and `pick<(Int,), 5>`, and record
> what happens.
>
> Result: not run.
>
</blockquote>

### DC-08 — Partial operators in a frame

- Gate: B(surfaces, reify); block `11_DC-08_1` (spec line 224).
- Source (`main.telos`):

```telos
conflict<A, B>() -> TypeDescriptor { TypeDescriptor.reflect<Merge<A, B>>() }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ";" or newline before the unexpected token
  context:
    found: `->`
    expected: ";", newline
  context: source: <scratch>/pkg/11_DC-08_1/main.telos
````


### DC-08 — Partial operators in a frame

- Gate: B(surfaces, reify); block `11_DC-08_2` (spec line 228).
- Source (`main.telos`):

```telos
pick<T, I: Int>() -> TypeDescriptor where T <: (...) { TypeDescriptor.reflect<T::At<I>>() }
```

- `telos check` exit 3 (2.8s).
- check stderr:

````text
error[syntax.unrecognized_token]: expected ">" before the unexpected token
  context:
    found: `:`
    expected: ">"
  context: source: <scratch>/pkg/11_DC-08_2/main.telos
````


