---
id: LANG010.C1.PR2
kind: prerequisite-planning-brief
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
blocks: LANG010.C1.P1 G1
---

# LANG010.C1.PR2 — `Testable<B>` membership capability

## Objective

Complete the runtime `Testable<B>` capability needed by the strict P1 gate,
using the accepted type-test contract. Identify the owning implementation
layers and the native or compiler integration before writing a patch-grade
plan.

## Current checker gap

[`types.telos`](../../../../packages/universe/src/typing/types.telos) declares
`TypeTest<B>` with `admits` and `narrow` requirements and a bodyless
conformance for `Testable<B>`. The strict P1 gate reports that conformance as
incomplete. In
[`type_test.rs`](../../../../telos-semantic/src/checker/type_test.rs), the
checker resolves the right side of `is` as a type form; it has no path for a
runtime value target.

The normative contract is already set: a runtime right operand is accepted
when its static type is `Testable<B>`, and the source type-test operation,
`Testable.admits`, and `Testable.narrow` use one certified membership model.
The right operand is evaluated after the subject and exactly once. A successful
test refines a subject of type `A` to `A & B`. See
[Type Tests](../../../spec/lang/typing/type-tests.md) §§4.4 and 29,
[Type Values](../../../spec/lang/typing/type-values.md) §§6 and 10, and
[Traits](../../../spec/lang/objects/traits.md).

## Design work before implementation

Specify how the accepted contract maps to the live checker, compiler, runtime,
and canonical native surface. In particular, determine how `TypeTest<B>`
requirements for `Testable<B>` receive canonical implementations and how
`is`, `admits`, and `narrow` share membership authority. Do not select a
representation or lowering path in this brief. If implementation evidence
requires changing the normative source contract, obtain a specification
decision before coding.

## Boundaries and exit criteria

Do not add placeholder method bodies, bypass conformance checking, or introduce
a second membership relation. Keep collection selector resolution, relational
static execution, and artifact refresh outside PR2.

After the design decision, write a patch-grade implementation plan with focused
coverage for runtime `Testable<B>` targets, `admits`, `narrow`, evaluation
order, and flow refinement. PR2 is complete for P1 only when the exact strict
G1 gate reports no `TypeTest` error. P1's artifact-currentness gate still
waits for zero errors overall.
