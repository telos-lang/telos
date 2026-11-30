# 11. Decidability of `<:`

`reified-types.md:59` claims `<:` is "total and decidable". Is it? (Seed 10)

## Insight

**The claim is unproven, and one ratified rule has the shape known to be undecidable.**

### Threat 1: contravariant bounds

`SURF-ROUTE-VARIANCE` (`surfaces.md:176-178`) and `DSP-OVERRIDE-VARIANCE`
(`typed-dispatch.md:27-28`) compare generic routes with "bounds contravariant". That is
the *full* F<: rule for bounded quantifiers:

```text
T1 <: S1     X <: T1 ⊢ S2 <: T2
--------------------------------
∀X<:S1.S2  <:  ∀X<:T1.T2
```

Pierce showed subtyping with this rule is undecidable ("Bounded Quantification is
Undecidable", 1992/1994). *Kernel* F<: requires equal bounds and is decidable. Telos has
first-class generic routes (`REIFY-CALLABLE`), so the shape matches. Whether the encoding
goes through with Telos's restrictions is unproven.

The implementation already takes the kernel rule, and its comment explains why: "Requiring
the same normalized constraints is conservative"
(`telos-semantic/src/checker/declaration.rs:234-237`, `:273-277`). **Buildwork strengthened
the rule past what the code does, into the risky form.**

**Candidate (undecided):** generic routes require equivalent bounds.

### Threat 2: recursive structural types

`PROT-STRUCTURAL-EQ` makes a protocol a transparent alias of a row, and
`protocol Tree { children -> List<Tree> }` is then equi-recursive.

- Subtyping needs a coinductive algorithm (Amadio and Cardelli, 1993). The code does the
  opposite: a revisited pair is *refuted* (`telos-semantic/src/types/relation.rs:563-565`),
  and `docs/spec/lang/typing/generic-constraints.md:736` says a cycle "is not proof". Two structurally
  identical recursive protocols would compare as unrelated.
- "Equal rows are the same type", with hash-consing, needs a canonical form for cyclic
  rows. No binder exists in `TypeData`.
- `protocol P<T> { wrap -> P<List<T>> }` is non-regular. Its expansion is an infinite set
  of distinct types, so even coinduction doesn't terminate.
- Memoizing a refutation made under an in-progress assumption (`reified-types.md:75`) makes
  answers order-dependent.

**Candidate (undecided):** recursive protocols must be regular, checked at declaration.
Choose iso-recursive (nominal by declaration) or a coinductive relation with canonical cyclic
forms. The nominal option is simplest but weakens `PROT-STRUCTURAL-EQ`.

### Threat 3: variance with expansive inheritance

Kennedy and Pierce ("On Decidability of Nominal Subtyping with Variance", 2007) show
undecidability from contravariance, expansive class tables and multiple instantiation
together. Telos has declared variance markers, `is`, and possibly several `impl Tr<X>` per
class. Any one restriction restores decidability. **Candidate:** reject expansive
inheritance at declaration.

### Threat 4: type-level computation

`Type : Type` and `match` types permit divergence, and TDR-0095 §2 handles that with a
budget. `RelationOutcome` includes `BudgetExceeded` and symbolic outcomes
(`relation.rs:525-537`). That's acceptable for static checking. But `REFL-TOTAL` promises
plain answers at runtime, and `REIFY-FRAME` requires ground descriptors in frames. So:

- Normalization has to run at runtime for types that depend on frame arguments, for example
  `reflect<Tuple::Map<F>>`.
- Polymorphic recursion (`f<T>() { f<List<T>>() }`) interns unbounded types at runtime.
- What does a runtime budget failure return, when "unknown" is forbidden?

### Threat 5: partial type operators in generic code

`Merge` is "a static error" on a conflict (`surfaces.md:110`), and `At<I>` is ill-formed out
of range (T0663). With abstract arguments, neither can fire at definition. With reified
frames, a failure would first appear at runtime, in a query declared total.

**Candidate:** a partial operator over abstract arguments must be discharged by a `where`
clause, or the definition is rejected. No type-level partiality reaches a frame.

## Proposed restatement of the claim

> On ground, normalized, regular descriptors, under equal-bound route comparison and
> non-expansive inheritance, `<:` is total and decidable. Over symbolic types, the static
> relation is three-valued: proven, refuted or stuck.

## Probes

### DC-01. Override bounds

- **Gate:** C, `dev check`
- **Tests:** implemented rule against the ratified one.
- **Ratified:** accepted (contravariant). **Code prediction:** `IncompatibleOverride`.

```telos
class A { f<T>(_ x: T) -> Int where T <: Int { 0 } }
class B is A { f<T>(_ x: T) -> Int where T <: Number { 0 } }
```

Result: not run.

### DC-02. Generic callable bounds

- **Gate:** C, `dev check`, depending on rank-2 callable syntax
- **Tests:** the same rule on route subtyping rather than overrides.

```telos
class P {
  Self.a(_ f: <T>(T) -> Int where T <: Number) -> (<T>(T) -> Int where T <: Int) { f }
}
```

| Outcome | Meaning |
|---|---|
| Parse error | No rank-2 callable types today. Threat 1 only opens with `Family` and generic routes. |
| Rejected | Equal-bound in practice. |
| Accepted | Full F<: rule is live. Prioritize the restriction. |

Result: not run.

### DC-03. Expansive inheritance

- **Gate:** C, `dev check`
- **Tests:** the Kennedy and Pierce example. Each step grows:
  `C<Int> <: N<C<Int>>`, then `C<Int> <: N<C<C<Int>>>`, then `C<C<Int>> <: N<C<C<Int>>>`,
  and so on.
- **Required:** rejected at declaration, or a clean diagnostic at the query.

```telos
class N<-Z> {}
class C<X> is N<N<C<C<X>>>> {}
class P { Self.a(_ x: C<Int>) -> N<C<Int>> { x } }
```

| Outcome | Meaning |
|---|---|
| Rejected at `C` | The restriction exists. |
| `BudgetExceeded` at the query | Static side is safe, but runtime `<:` can't use this path. |
| Hang or crash | Report at once. |
| Accepted | Check the derivation. This would be a soundness bug. |

Result: not run.

### DC-04. Multiple instantiation

- **Gate:** C, `dev check`
- **Tests:** the third Kennedy and Pierce ingredient.

```telos
trait Tr<T> {}
class C {}
impl Tr<Int> for C {}
impl Tr<String> for C {}
```

Result: not run.

### DC-05. Recursive structural aliases

- **Gate:** C, `dev check`, one file each
- **Tests:** whether recursive aliases exist, and what the relation does.
- **Coinductive answer:** accepted. **Prediction from `relation.rs`:** refused or rejected.

```telos
type L = { next?: L }
type M = { next?: M }
class P { Self.a(_ x: L) -> M { x } }
```

```telos
type T = (Int, T)
```

Result: not run.

### DC-06. Recursive protocols

- **Gate:** B(surfaces)
- **Tests:** `PROT-STRUCTURAL-EQ` across recursion, and a non-regular case.
- **Required:** the first `true`. The second rejected at declaration.

```telos
protocol Tree { children -> List<Tree> }
protocol Tree2 { children -> List<Tree2> }
System.print(TypeDescriptor.reflect<Tree>() == TypeDescriptor.reflect<Tree2>())
```

```telos
protocol P<T> { wrap -> P<List<T>> }
class X { Self.a(_ x: P<Int>) -> P<Number> { x } }
```

Result: not run.

### DC-07. Polymorphic recursion at runtime

- **Gate:** B(reify)
- **Tests:** runtime interning, against "hash-consed" and the cost section.
- **Measure:** elapsed time, interned type count and memory at `n` of 10, 100, 1000 and 10000.

```telos
class G {
  Self.f<T>(_ n: Int) -> Int {
    if n == 0 { 0 } else { G.f<List<T>>(n - 1) }
  }
}
System.print(G.f<Int>(1000))
```

| Outcome | Meaning |
|---|---|
| Linear, retained forever | Interned types leak by program input. Decide on weak interning or a limit. |
| Limit reached | Name the error. `ResourceExhausted` exists (BW-051), but `REFL-TOTAL` must allow it. |

Result: not run.

### DC-08. Partial operators in a frame

- **Gate:** B(surfaces, reify)
- **Tests:** Threat 5.
- **Required:** both rejected at definition, under the candidate rule.

```telos
conflict<A, B>() -> TypeDescriptor { TypeDescriptor.reflect<Merge<A, B>>() }
```

```telos
pick<T, I: Int>() -> TypeDescriptor where T <: (...) { TypeDescriptor.reflect<T::At<I>>() }
```

Then, if accepted, call `conflict` with conflicting routes and `pick<(Int,), 5>`, and record
what happens.

Result: not run.

### DC-09. Order independence

- **Gate:** C, Rust test in `telos-semantic`, `RUST_TEST_THREADS=2`
- **Tests:** a cycle's refutation doesn't change later answers. Ask the same set of
  queries in every order within a fresh store, and require identical answers.
- **Why:** `visited` is per query today. The runtime memo in `reified-types.md:75` would make
  any assumption-dependent answer permanent.

Result: not run.

### DC-P1. F<: encoding

- **Gate:** P
- **Tests:** whether Pierce's reduction can be written using Telos generic routes and
  `where` bounds. A positive encoding means the rule must change. A failed one means naming
  the restriction that blocks it, which then becomes a language guarantee to preserve.
- **Desk result:** not attempted. Restricting to equal bounds makes this unnecessary.

Result: not done.
