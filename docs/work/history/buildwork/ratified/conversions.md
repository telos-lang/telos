# Conversions

**Consolidation status (2026-11-30):** Retained as proposal-stage ratification,
not yet adopted by a current language owner. The stable explicit-conversion
core is a promotion candidate; the algebraic realization, numeric and target-hole
questions remain open. Current source uses `EmbedReal` / `RealizeBasis`; the
old `RealEmbeddable` name and line-number source map below are historical.
The ordinary expression parser has not been verified to implement general
`as`, and a canonical `From<S>` trait and its proof enforcement have not been
verified. Do not treat the examples as an implemented API.

Status: ratified within the future proposal on 2026-11-06. Builds on
[selectors.md](selectors.md), [core traits](../../../../spec/lang/traits/README.md) and
[final-members.md](../../../../spec/lang/objects/final-members.md). Proposes adding an `as` expression and a `From` trait
to `docs/specs`, and replacing the runtime Symbol handling in
`docs/specs/callables/reflection.md`, if adopted by those specifications' owners.

A user-defined conversion is always explicit: `e as T`, backed by `From<S>`. An annotation
never runs one. Compiler-owned adoption of literals, such as a selector literal at a
`Selector` site, stays implicit, because it builds the value directly instead of converting
an existing one.

```telos
trait From<S> {
  Self.from(_ value: S) -> Self
}

impl<T> From<T> for Plane<T> where T |= Zero {
  Self.from(_ value: T) -> Plane<T> { Plane(value, T.zero) }
}

let c = n as Plane<Int>      // From<Int>
let d: Plane<Int> = n        // error: suggests `as`
let e = dog as Animal        // upcast, same object
let f = animal as Dog        // error: use `is` or `match`
let g = [1, 2] as List<Int>  // compiler-owned literal adoption
```

## `as`

- **AS-CHECK.** `e as T` accepts everything `let tmp: T = e` accepts, with the same meaning,
  and additionally `From<S>`.
- **AS-ORDER.** The first match wins:
  1. subsumption, which keeps the same value;
  2. compiler-owned adoption of a literal;
  3. `From<S>` for `T`, where `S` is the exact static type of `e`.
- **AS-NO-DOWNCAST.** `as` never narrows. The diagnostic points to `is` or `match`.
- **AS-DYNAMIC.** `From` is never selected from a `Dynamic` source. `dyn as T` does what
  `let x: T = dyn` does. It can fail, but it can't silently produce a different value.
- **AS-ONE-STEP.** Conversions don't chain or lift through containers, so
  `List<Int> as List<Float>` is an error. They never convert a receiver, satisfy a bound or
  take part in inference.
- **AS-COMPLETE-TARGET.** `T` must be complete. `x as Plane<_>` is an error.
- **AS-PRECEDENCE.** `as` binds looser than `|` and tighter than relations. So
  `1 + 2i as Complex<Int>` covers the whole region, and `Shape >> #x as T` groups as
  `(Shape >> #x) as T`. `x as T < y` reads `T<y` as generic arguments and needs parentheses.

## `From`

```telos
impl From<Animal> for Description { Self.from(_ a: Animal) -> Self { … } }
impl From<Dog> for Description { Self.from(_ d: Dog) -> Self { … } }

let animal: Animal = Dog()
let a = animal as Description
let b = Description.from(animal)
// In the same dispatch world, both select the Dog arm.
```

An implementation that logs, mutates observable state, may raise, does not
terminate, or has unknown effect/termination evidence does not satisfy
`From`, even if its result type is correct. A native implementation must carry
the same evidence through canonical native metadata.

- **CONV-AS-STATIC-ADMISSION.** For static source type `S`, `T |= From<S>` proves
  that the target's conversion route set covers `S`.
- **CONV-AS-SEND.** After `as` selects user conversion under AS-ORDER, conversion
  uses ordinary route-set selection for `T.from(e)`.
- **CONV-AS-AGREE.** For the same value, target, and dispatch world, `e as T`
  and `T.from(e)` select the same arm. A runtime subtype may select a more
  specific arm when static `From<S>` evidence proves coverage for `S`
  (CONV-RUNTIME-SPECIALIZE).
- **FROM-TERMINATES.** Every `From<S>` implementation has proven termination
  under the language's termination model.
- **FROM-NO-RAISE.** Every `From<S>` implementation has no ordinary raised-error
  exit.
- **FROM-PURE.** The implementation's effect summary is within the
  conversion-pure effect set. Allocation required to produce the result may be
  allowed; observable mutation, I/O, scheduling, nondeterminism, environmental
  reads, and unknown opaque effects are excluded unless the effect model
  explicitly classifies an operation as observationally pure.
- **FROM-UNKNOWN-REJECTED.** Unknown effect, raise, or termination evidence does
  not satisfy the `From` contract.
- **FROM-NATIVE-EVIDENCE.** Native implementations provide effect, raise, and
  termination facts through the canonical native metadata pipeline. There is
  no separate hand-maintained `From` allowlist.
- **FROM-RESOURCE-ORTHOGONAL.** A conversion has no domain-level conversion
  failure. For every admitted source under ordinary runtime resource
  availability, it produces a target value. Ambient resource exhaustion and
  fatal VM failure are outside this conversion-domain guarantee.
- The `From<S>` trait carries these intrinsic semantic implementation
  requirements. An implementation need not repeat effect attributes when it
  satisfies the requirements.
- Compiler-enforced requirements are termination, no ordinary raises, and the
  permitted effect set. Meaning preservation, and losslessness or fidelity
  where promised by a specific API, remain library/semantic laws rather than
  compiler theorems.
- Partial conversions remain `parse`-style methods returning `Result`. Lossy
  conversions remain named, so `3.7 as Int` and non-literal `Int as Float`
  are errors.
- **FROM-ROUTE-SET.** Each application is one arm of `Self.from(_)`; a direct
  `X.from(a)` is an ordinary multi-arm send, and `as` uses the same selection
  (CONV-SEND, CONV-AS-SEND). `impl From<S>` ownership is ROUTE-ORPHAN
  ([route-sets.md](route-sets.md)).
- **FROM-NO-BLANKET.** There is no reflexive `From<T> for T`. Subsumption already covers it
  (AS-ORDER), and a blanket impl would overlap with user impls.
- **FROM-NO-INTO.** There is no `Into<T>`. A `.into` send names no target, so it can't work
  on a `Dynamic` or late-bound receiver, and `let y = x.into()` has nothing to infer from.
  Named conversions such as `toFloat` and `toList` stay.
- **CONV-NO-USER-IMPLICIT.** A user impl never runs without `as`, and there is no user trait
  for literal adoption. `let x: T = e` accepts only subsumption and compiler-owned adoption.
  Open-world algebraic realization is the one remaining exception (see [Open](#open)).

## Compiler-owned adoption

These forms are checked against their expected type. None of them converts an existing value.

| Form | Rule |
|---|---|
| `[...]` | `docs/specs/sequence-literals.md` selects the family directly. |
| `Some(42)` at `Option<Int>` | `docs/spec/next/typing/inference-and-annotations.md:242` finds the owner. |
| `2i`, `1 + 2i` | Algebraic realization, unchanged except as listed under [Open](#open). |
| `#…` at `Selector` or `SelectorPattern` | The Symbol rules below. |

## Symbol to `Selector` and `SelectorPattern`

The compiler converts Symbols it can validate at compile time. A runtime `Symbol` can hold any
text, and `Selector.parse` returns a `Result`, so a runtime conversion stays explicit.

| Source | At `Selector` | At `SelectorPattern` | At `Symbol`, `Any` or no expectation |
|---|---|---|---|
| `#move` | getter | `exactly(getter)` | Symbol |
| `#move(_)`, `#move=(_)`, `#[_]`, `#[_]=(_)` | exact | `exactly(sel)` | Symbol |
| `#move(...)`, `#move...`, `#move=`, `#[...]`, `#[...]=` | error | pattern | Symbol |
| `#+`, `#-` | error | error | Symbol |
| `#+(_)`, `#-()` | exact | `exactly(sel)` | Symbol |
| `#+...` | error | pattern | Symbol |
| `#"quoted"` | error | error | Symbol |
| `const s = #move` | `as` only | `as` only | Symbol |
| `s: Symbol` at runtime | error | error | Symbol |

- **SYM-LITERAL-ADOPT.** An unquoted `#…` literal adopts a concrete expected `Selector` or
  `SelectorPattern` at any expected site, following the table. The result is a static value
  (SEL-STATIC). `#move` at `SelectorPattern` is `exactly(getter move)`, so reaching a pattern
  directly and through `Selector` agree with SEL-LITERAL-LIFT.
- **SYM-LITERAL-INFER.** When the expected type is an unsolved static inference
  variable bounded by `Selector` or `SelectorPattern`, the literal first
  forms its unique static selector/pattern value and its singleton solves that
  variable. This is what permits `Circle.method(#area)` and typed
  `perform(#area, ...)` to infer selector/call-key parameters. It does not
  coerce a literal to an already-bound abstract parameter whose value is
  unknown.
- **SYM-PATTERN-NOT-SELECTOR.** A pattern-shaped literal at `Selector` is a compile error.
- **SYM-OPERATOR-SLOTS.** A bare operator literal has no selector meaning. It must spell its
  slots, as in `#+(_)` or `#-()`, because operators have no getter and `#-` would be ambiguous.
- **SYM-QUOTED-TEXT.** `#"quoted"` is text, so it never adopts. Use `parse`.
- **SYM-CONST-AS.** A `const` Symbol value converts through `as`, validated at compile time.
  It doesn't adopt implicitly.
- **SYM-RUNTIME-EXPLICIT.** A runtime `Symbol` uses `Selector.parse(s.toString)` or
  `SelectorPattern.parse(s.toString)`. `as` is a compile error because parsing an arbitrary runtime Symbol is fallible; no such conversion can satisfy FROM-NO-RAISE / FROM-TERMINATES.
- **SYM-EQ-LITERAL.** In `==` and `!=`, an unquoted `#…` literal adopts the other operand's
  static `Selector` or `SelectorPattern` type, in either operand order. Without this,
  `sel == #move` compares a `Selector` to a `Symbol` and is silently false (SEL-DERIVED-EQ).
- **SYM-UNION-UNIQUE.** At `Selector | SelectorPattern`, `#move` has two viable targets, which
  is a compile error requiring `as`. At `Selector | Symbol`, it stays `Symbol` by subsumption.

## Proposed amendments if adopted

| Target | Change |
|---|---|
| `docs/spec/next/typing/inference-and-annotations.md:232` | No change to annotations. `as` is specified next to it, as a new form. |
| `docs/specs/callables/reflection.md:135`, `:155` | Symbols are no longer decoded at runtime by `>>` ([families.md](families.md)). |
| `docs/spec/lang/numeric/numeric-types.md:34`, `docs/specs/complex-numbers.md:14`, `docs/specs/quaternions.md:9` | "No implicit conversion" stays true of user conversions. The Complex text is already stale about imaginary literals. |
| [core traits](../../../../spec/lang/traits/README.md) | `From<S>` is adopted here. `Into<T>` stays not adopted. |

## Implementation

`as` and `From` have no dependency on the class tower and can land with step 7. The Symbol
rules need `Selector` as data, so they land after step 4.

| Location | Work |
|---|---|
| `telos-ast/src/parser.rs:8545` | `as` as an infix form at AS-PRECEDENCE. The keyword is already reserved, and is used only by imports and qualified projections. |
| `telos-semantic/src/checker/expression.rs:3011` | `synthesize_symbol_expr` applies the table for concrete expectations and SYM-LITERAL-INFER for unsolved bounded static parameters. |
| `telos-semantic/src/checker/expression.rs:5518` | SYM-EQ-LITERAL. |
| `telos-common/src/selector.rs:184` | Conversion uses `try_decode_exact`. `Selector::decode` falls back to a getter over any text. |
| `packages/universe/src/reflection/selector.telos:19`, `:60` | `Selector.from(_ value: Dynamic)` and `SelectorPattern.from(_ value: Dynamic)` leave with [selectors.md](selectors.md). |

## To confirm

These come from static reading, and nothing has been run.

| Finding | Source |
|---|---|
| Precedence fits `parse_binary` and `parse_range`, and generic-argument speculation falls back on `x < y as T > (z)`. | `telos-ast/src/parser.rs:8545`, `:780` |
| Three `along` witnesses on `Quaternion` coexist at runtime, which `From<A>` and `From<B>` rely on. | `packages/universe/src/numbers/quaternion.telos:42-58` |
| `contains`-style methods taking `Any` keep a `#…` argument as `Symbol`, which has the same trap as SYM-EQ-LITERAL. | `packages/universe/src/collections/` |

## Open

- **Open-world algebraic realization.** `let p: Plane<Int> = 5` works today through
  `RealEmbeddable` and is the only user-defined implicit left, and it also accepts locals
  through `algebraic_realization.rs:299`. Limiting `fromReal` and basis realization to `Complex`
  and `Quaternion` would make CONV-NO-USER-IMPLICIT unconditional. User algebras would then write
  `5 as Plane<Int>` and lose `2i`, unless `RealizeBasis` stays open as a literal-syntax exception.
- **`let f: Float = 1`.** Not adopted, per `docs/spec/lang/numeric/numeric-types.md:34`.
- **Partial targets.** `x as Plane<_>` could solve holes through `From` impls later.

## Invariants

| ID | Statement |
|---|---|
| AS-CHECK | `as` accepts everything an annotation accepts, with the same meaning, plus `From` |
| AS-ORDER | subsumption, then literal adoption, then `From` |
| AS-NO-DOWNCAST | `as` never narrows |
| AS-DYNAMIC | `From` is never selected from a `Dynamic` source |
| AS-ONE-STEP | no chaining, container lifting, receiver conversion, bound satisfaction or inference |
| AS-COMPLETE-TARGET | the target of `as` has no holes |
| AS-PRECEDENCE | `as` sits between `\|` and relations |
| CONV-AS-STATIC-ADMISSION | `From<S>` statically proves conversion route coverage for `S` |
| CONV-AS-SEND | `as` uses ordinary `Self.from(_)` route selection |
| CONV-AS-AGREE | `as` and direct `T.from(e)` select the same arm in one dispatch world |
| CONV-RUNTIME-SPECIALIZE | a runtime subtype may select a more-specific covered arm |
| FROM-TERMINATES | every `From` implementation has proven termination |
| FROM-NO-RAISE | every `From` implementation has no ordinary raised-error exit |
| FROM-PURE | every `From` implementation satisfies the conversion-pure effect set |
| FROM-UNKNOWN-REJECTED | unknown semantic evidence does not satisfy the contract |
| FROM-NATIVE-EVIDENCE | native evidence uses the canonical metadata pipeline |
| FROM-RESOURCE-ORTHOGONAL | resource exhaustion is outside domain-level conversion failure |
| FROM-ROUTE-SET | `From` applications are arms of `Self.from(_)` |
| FROM-NO-BLANKET | no reflexive `From` impl |
| FROM-NO-INTO | there is no `Into` |
| CONV-NO-USER-IMPLICIT | user impls run only through `as` |
| SYM-LITERAL-INFER | selector/pattern literals may solve an unsolved static parameter bounded by the corresponding static-data type |
| SYM-LITERAL-ADOPT | unquoted `#…` literals adopt `Selector` or `SelectorPattern` statically |
| SYM-PATTERN-NOT-SELECTOR | a pattern-shaped literal is never a `Selector` |
| SYM-OPERATOR-SLOTS | operator literals spell their slots to adopt |
| SYM-QUOTED-TEXT | quoted symbols never adopt |
| SYM-CONST-AS | `const` Symbols convert through `as` |
| SYM-RUNTIME-EXPLICIT | runtime Symbols go through `parse` |
| SYM-EQ-LITERAL | `==` and `!=` adopt the other operand's selector type |
| SYM-UNION-UNIQUE | adoption at a union needs one viable target |

Future implementation tests should accept a pure terminating conversion and
reject ordinary raises, observable mutation, I/O, unknown effects, and unknown
termination. They should also compare `as` and `T.from` arm selection for a
runtime subtype and verify that native conversions are admitted only through
canonical metadata.
