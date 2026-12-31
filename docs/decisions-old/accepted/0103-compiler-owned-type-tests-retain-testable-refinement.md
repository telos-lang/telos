# TDR-0103 — Type tests are compiler-owned; `Testable` remains the runtime refinement

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Related: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) (attached singleton classes remain ordinary `Testable` class-object cases)
- Supersedes: none
- Amends: [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md) type-test facade details; [TDR-0097](./0097-one-membership-kernel-and-runtime-type-values-in-is.md) runtime type-test ownership and surface details
- Depends on: [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md), [TDR-0097](./0097-one-membership-kernel-and-runtime-type-values-in-is.md), [TDR-0101](./0101-classifiers-are-proper-types.md)
- Related specifications: [Type Values](../../spec/lang/typing/type-values.md), [Type Tests](../../spec/lang/typing/type-tests.md), [`type.type-value`](../../spec/lang/typing/type/type.type-value.md), [Traits](../../spec/lang/objects/traits.md), [Generic Constraints](../../spec/lang/typing/generic-constraints.md)
- Implementation plans: [P4 — Runtime Type Values](../../implementation-spec/type-system-and-callables/plans/P4-type-values.md), [P5 — Membership Kernel](../../implementation-spec/type-system-and-callables/plans/P5-membership-kernel.md)

## Context

The language operator `is` already has a dedicated syntax and semantic membership
contract. Defining it through an overridable `Object.is(_)` method would make method
lookup, reflection, and user overrides a second authority for membership. A proposed
replacement treated `TypeTest<B>` as the sole capability and removed `Testable<B>` from
the proper-type model. That conflated a trait conformance with the existing runtime type
value refinement and would remove the bounded `.testable` conversion without providing
existential trait values.

## Decision

### 1. The `is` operator is compiler-owned

`value is T` and `value is not T` are dedicated language operations. The compiler
classifies and lowers them; runtime-dependent cases execute certified plans from the
single membership kernel. No selector send, reflective lookup, `Method`, or `Family`
defines the result.

The canonical Universe surface may declare a bodyless intrinsic `Object.is` facade to
identify the semantic operation. The facade has declaration identity but no executable
selector, runtime method, callable-reference target, reflection entry, or dynamic-call
behavior. Ordinary `value.is(target)` syntax is not an alternate spelling of the
operator. The legacy runtime `Object.is(_)` and `Object.is!(_)` methods are retired;
`is!` is not a type-test operator, and negated membership is written `is not`.

### 2. `Testable<B>` remains a proper refinement

`Testable<B>` remains a proper runtime refinement of `SubtypeOf<B>` carrying complete
membership evidence. `.testable -> Option<Testable<B>>` remains representable and
preserves the denoted type value's identity and bound. The runtime RHS of `is` must have
static type `Testable<B>` (or a subtype that entails it); a plain `Type` or
`SubtypeOf<B>` value is not implicitly accepted.

An attached singleton class remains an ordinary `Testable<C>` class-object
case. Singleton cardinality may strengthen downstream reasoning, but it does
not create a second test or refinement mechanism.

### 3. `TypeTest<B>` is an orthogonal trait capability

`TypeTest<B>` describes a concrete representation capability and is not a proper type,
type-lattice constructor, or existential value representation. The canonical conformance
is:

```text
Testable<B> |= TypeTest<B>
```

Generic APIs may quantify a concrete type `T` and constrain it with
`T |= TypeTest<B>`. Ordinary constraint entailment may use the `Testable<B>` conformance
for a value whose concrete type is the refinement or a subtype. Source operator runtime
RHS typing remains expressed with `Testable<B>` unless and until existential trait values
are specified.

Trait operations such as `admits` and `narrow`, the `is` operator, type patterns,
handlers, and reflection membership all use the same certified membership relation and
plan evaluator. Trait evidence does not create another membership authority.

## Consequences

P4 retains the proper-type ontology and `.testable` API while adding the trait declaration
and conformance metadata. P5 owns execution of the unified membership plans, selector
retirement across compiler/runtime/reflection, and handler migration. The implementation
ledger must distinguish these planned runtime changes from source-specification and
Universe-surface updates already applied.

