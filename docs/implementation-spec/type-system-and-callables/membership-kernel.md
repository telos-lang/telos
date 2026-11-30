# Membership kernel: implementation draft

The `is` operator is compiler-owned from its dedicated type-test syntax through semantic
classification and lowering. It never sends `Object.is(_)` or `Object.is!(_)`. The canonical
`Object.is<B>(_ target: Testable<B>) -> Bool` declaration is a non-executable semantic
facade with no runtime Method or reflective callable. `Testable<B>` remains a proper type;
`TypeTest<B>` is an orthogonal trait capability with canonical conformance
`Testable<B> |= TypeTest<B>`. Generic APIs may quantify a concrete `T` with
`T |= TypeTest<B>`, but the trait application is not an existential value type. Both
capability surfaces use the same certified plan compiler and evaluator below.

**Status:** Draft  

**Implements:** [TDR-0097](../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md), as amended by [TDR-0103](../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md)

**Normative owners:** [Type Tests](../../spec/lang/typing/type-tests.md) (§4.4, §28.1, §28.2, §31.3, TT-I21, TT-I22), [`type.type-value`](../../spec/lang/typing/type/type.type-value.md) (T1089–T1091)

## 1. Current state

| Concern | Today | Location |
|---|---|---|
| Kernel | `value_in_class_ancestry(vm, value, class)` only | [`telos-core/src/typing/membership.rs:18`](../../../telos-core/src/typing/membership.rs) |
| Compiled `is` | `Bytecode::TypeTestClasses { count, negated }`, a union of class-ancestry checks | [`telos-core/src/bytecode.rs:537`](../../../telos-core/src/bytecode.rs), executed at [`vm/dispatch.rs:4194`](../../../telos-core/src/vm/dispatch.rs) |
| Deferred plans | applied generics, symbolic parameters, structural targets, and exact cases each fail with a dedicated diagnostic | [Type Tests, implementation status](../../spec/lang/typing/type-tests.md) |
| Compiled `is` cost | `TypeTestClasses` pops its class operands into a fresh `Vec` on every execution | [`telos-core/src/vm/dispatch.rs:4194`](../../../telos-core/src/vm/dispatch.rs) |
| Handler matching | `Closure#on(_,_)` requires a class operand and pushes `ControlPhase::OnBody`; on a raise, the control reducer moves to `OnMatch` and sends `error.is(class)` by selector, re-entering the VM | [`telos-core/src/primitive/block.rs:340`](../../../telos-core/src/primitive/block.rs), [`telos-core/src/vm/control.rs:334`](../../../telos-core/src/vm/control.rs) (send at `:416`) |
| Lowering contract | `TypeTestLoweringOperation { Constant(bool), NominalAncestry { classes } }`, keyed by source range | [`telos-core/src/modules/semantic_lowering.rs:693`](../../../telos-core/src/modules/semantic_lowering.rs) |

## 2. Plans

```rust
/// A certified, closed runtime membership plan.
pub enum TypeTestPlan {
    Top,
    Bottom,
    ClassAncestry(ClassId),
    ExactCase { data: ClassId, variant: VariantId },
    TypeFormOfKind(KindRef),                 // v is Type / v is TypeForm<k> / v is AnyForm
    Union(Box<[PlanId]>),
    Intersection(Box<[PlanId]>),
    Product(ShapePlanId),                    // tuple/record arity, labels, element plans
    ExactValue(StaticValueRef),              // compiler-owned identity, never user ==
    Applied { origin: ClassId, arguments: Box<[ArgPlan]> },  // only with retained evidence
}
```

- Plans are built by the checker as part of certification and serialized in the semantic artifact, as type-test results already are.
- At runtime, each interned type value (`TypeInternEntry`, [Type values at runtime](type-values-runtime.md)) lazily attaches its plan. `SubtypeOf<B>.testable` returns `Some` (evidence of `Testable<B>`) exactly when a complete plan exists; evidence does not create a second wrapper type identity or grant private reflection authority.
- `TypeFormOfKind` is evaluated by tag and class: `ValueTag::TypeForm` or an overlay descriptor whose kind matches, or a class object for `Kind::Type`. `v is Type` therefore costs one tag check plus one kind comparison.

Kernel entry point:

```rust
pub(crate) fn value_in_plan(vm: &VM, value: Value, plan: &TypeTestPlan) -> bool;
```

`value_in_class_ancestry` becomes the `ClassAncestry` arm.

## 3. Lowering

| Source | Bytecode |
|---|---|
| `x is T`, static plan reducible to class ancestry | compact ancestry specialization of the certified membership plan family; `TypeTestClasses` may remain as its optimized opcode |
| `x is T`, other static plan | new `TypeTestPlan { plan: PlanConst, negated }` |
| `x is t`, runtime `t : Testable<B>` | new `TypeTestValue { negated }`: pops `t` and the subject, interns `t` if needed, runs its plan |
| `match` type pattern `n is T` | the same instructions inside the pattern decision tree |
| `catch e is E` / `.on(E)` | handler matching calls `value_in_plan` with the handler type's plan |

`TypeTestValue` evaluation order: the left operand first, then the right operand, each exactly once ([Type Tests §4.4](../../spec/lang/typing/type-tests.md)). A runtime RHS is accepted only when its static type is `Testable<B>` or a semantic subtype such as `Meta<C>` that refines to `Testable<B>`; `Type`, `SubtypeOf<B>`, and `AnyForm` are not implicitly testable. A `Meta<C>` fast arm may avoid interning the runtime class object, but it implements the same certified membership relation.

## 4. Checker

- Right-side resolution ([Type Tests §4.4](../../spec/lang/typing/type-tests.md)): a statically known proper type gives a static plan; a runtime binding whose type is `Testable<B>` or a subtype gives a runtime plan with refinement `B`; anything else is `type-test.invalid-target`. `Dynamic` is not a type or testable target.
- Refinement: a successful runtime-target branch refines a subject of type `A` to `A & B`, with `B` projected from the `Testable` bound. The failed branch receives no general complement refinement because the runtime value may denote a strict subtype of `B`. Static targets may use all facts justified by the static type algebra and pattern-space/disjointness machinery. A class object `k` tests `instances(k)` through the same membership relation; origin-class membership alone does not certify an applied generic specialization.
- Type patterns: extend the pattern resolver with a `TypeTest(plan, refinement)` pattern node. Exhaustiveness reuses the pattern-space algebra; a type pattern covers the pattern space of its target type.
- Static `is`: the static evaluator discharges membership through the prover/type algebra on static values. It need not execute a VM plan interpreter, but its semantic answer must agree with runtime plan execution. For a type-value subject, `t is SubtypeOf<B>` maps to the existing `Subtype<t, B>` predicate with the same proof-state mapping.

## 5. `catch` migration

1. Compute each handler's type plan at compile time; the handler table stores the plan constant.
2. The control reducer (`control.rs:334`) evaluates `value_in_plan` synchronously instead of sending `is(_)` or `is!(_)`, so the `OnMatch` phase and its re-entry disappear. `Closure#on(_,_)` (`block.rs:340`) accepts any `Testable<Error>` value, not only a class. Handler selection never consults an ordinary `is(_)` override.
3. Audit Universe and the corpus for overrides of `is(_)`. Each one either becomes a real subclass relationship or is documented as a behavior change.

## 6. Reflection

`TypingContext.matches(v, d)` checks the capability, then calls `value_in_plan` with the plan of `d`. `Testable.admits` calls it without a reflection capability because the value carries certified membership evidence; that evidence is not authority to inspect private structure through `shape`.

## 7. Tests

- Conformance matrix rows in [Type Tests §38](../../spec/lang/typing/type-tests.md), including runtime right sides, §28.1 type patterns, and §28.2 handlers.
- Agreement: for a generated set of value/type pairs, `is`, `is not`, `admits`, `narrow`, `matches`, the match type pattern, static evaluation where applicable, and handler selection return identical answers under **TT-ONE-MEMBERSHIP-KERNEL**.
- Override immunity: a class overriding `is(_)` or `is!(_)` does not change `is`, type-pattern, or handler results.
- Applied generic without authoritative specialization evidence is unsupported (or reflection reports unavailable); it never falls back to origin-only success or false.
- Exact value/case membership uses compiler/runtime semantic identity, never user-overridable `==`.
- Run both cache-population orders for the same canonical type value under privileged and RuntimePublic contexts; weaker observations remain redacted, while identity, hash, and membership stay authority-independent.

P5 has hard completion gates: G1 static-target `is` uses certified semantics; G2 runtime
`Testable<B>` RHS; G3 type patterns use the same plan family; G4 handlers no longer send
`is(_)`; G5 `Testable.admits`/`narrow` share the evaluator; G6 reflection delegates after
capability checking; G7 applied generic evidence fails closed; G8 exact membership never
calls user `==`; G9 overrides cannot affect semantic membership; G10 cross-surface
agreement tests pass.
