# Membership kernel: implementation draft

**Status:** Draft  
**Implements:** [TDR-0097](../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md)  
**Normative owners:** [Type Tests](../../specs/typing/type-tests.md) (§4.4, §28.1, §28.2, §31.3, TT-I21, TT-I22), [`type.type-value`](../../specs/typing/type/type.type-value.md) (T1089–T1091)

## 1. Current state

| Concern | Today | Location |
|---|---|---|
| Kernel | `value_in_class_ancestry(vm, value, class)` only | [`telos-core/src/typing/membership.rs:18`](../../../telos-core/src/typing/membership.rs) |
| Compiled `is` | `Bytecode::TypeTestClasses { count, negated }`, a union of class-ancestry checks | [`telos-core/src/bytecode.rs:537`](../../../telos-core/src/bytecode.rs), executed at [`vm/dispatch.rs:4194`](../../../telos-core/src/vm/dispatch.rs) |
| Deferred plans | applied generics, symbolic parameters, structural targets, and exact cases each fail with a dedicated diagnostic | [Type Tests, implementation status](../../specs/typing/type-tests.md) |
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
- At runtime, each interned type value (`TypeInternEntry`, [Type values at runtime](type-values-runtime.md)) lazily attaches its plan. `SubtypeOf<B>.testable` returns `Some` (a `Testable<B>`) exactly when a plan exists.
- `TypeFormOfKind` is evaluated by tag and class: `ValueTag::TypeForm` or an overlay descriptor whose kind matches, or a class object for `Kind::Type`. `v is Type` therefore costs one tag check plus one kind comparison.

Kernel entry point:

```rust
pub(crate) fn value_in_plan(vm: &VM, value: Value, plan: &TypeTestPlan) -> bool;
```

`value_in_class_ancestry` becomes the `ClassAncestry` arm.

## 3. Lowering

| Source | Bytecode |
|---|---|
| `x is T`, static plan reducible to class ancestry | `TypeTestClasses` (unchanged fast path) |
| `x is T`, other static plan | new `TypeTestPlan { plan: PlanConst, negated }` |
| `x is t`, runtime `t : Testable<B>` | new `TypeTestValue { negated }`: pops `t` and the subject, interns `t` if needed, runs its plan |
| `match` type pattern `n is T` | the same instructions inside the pattern decision tree |
| `catch e is E` / `.on(E)` | handler matching calls `value_in_plan` with the handler type's plan |

`TypeTestValue` evaluation order: the left operand first, then the right operand, each exactly once ([Type Tests §4.4](../../specs/typing/type-tests.md)). For `t` of static type `Meta<C>`, lowering can use `ClassAncestry` on the runtime class object directly, with no intern lookup.

## 4. Checker

- Right-side resolution ([Type Tests §4.4](../../specs/typing/type-tests.md)): static-evaluable gives a static plan; a runtime binding whose type is a subtype of `Testable<B>` gives a runtime plan with refinement `B`; anything else is `type-test.invalid-target`.
- Refinement: the positive branch refines a subject of type `A` to `A & B`, with `B` extracted from the right side's static type by projecting the `Testable` argument (through `Meta<C>` and `exact(T)` via the lattice in [Type Values §2](../../specs/typing/type-values.md)). A class object `k` tests `instances(k)`, so a generic origin's class object tests every application by class ancestry.
- Type patterns: extend the pattern resolver with a `TypeTest(plan, refinement)` pattern node. Exhaustiveness reuses the pattern-space algebra; a type pattern covers the pattern space of its target type.
- Static `is`: the static evaluator calls the prover's membership on static values. For a type-value subject, `t is SubtypeOf<B>` maps to the existing `Subtype<t, B>` predicate with the same proof-state mapping.

## 5. `catch` migration

1. Compute each handler's type plan at compile time; the handler table stores the plan constant.
2. The control reducer (`control.rs:334`) evaluates `value_in_plan` synchronously instead of sending `is(_)`, so the `OnMatch` phase and its re-entry disappear. `Closure#on(_,_)` (`block.rs:340`) accepts any `Testable<Error>` value, not only a class.
3. Audit Universe and the corpus for overrides of `is(_)`. Each one either becomes a real subclass relationship or is documented as a behavior change.

## 6. Reflection

`TypingContext.matches(v, d)` checks the capability, then calls `value_in_plan` with the plan of `d`. `Testable.admits` calls it without a capability check, since holding a `Testable` value is the authority.

## 7. Tests

- Conformance matrix rows in [Type Tests §38](../../specs/typing/type-tests.md), plus new rows for §4.4 (runtime right side), §28.1 (type patterns), and §28.2 (handlers).
- Agreement: for a generated set of value/type pairs, `is`, `admits`, `matches`, the match type pattern, and handler selection return identical answers (TT-I21).
- Override immunity: a class overriding `is(_)` does not change `is`, type-pattern, or handler results.
