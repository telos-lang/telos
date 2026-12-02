# Capability Composition

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Combine evidence and explicitly relate associated members.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Conjunctive evidence](diagrams/capabilities-capability-composition-overview.diagram.svg)

Independent conformance facts do not identify associated types without a further constraint.

## Representative design

A source and destination must agree on key and item types before data can be copied.

Introduce Reader and Writer capabilities with owned associated types. Constrain both providers and state qualified equalities for their keys and values at the generic boundary. The pipeline's Output/Input equality is an existing analogue, not a store implementation.

## Guarantees and trade-offs

Compatible associated types do not prove transactional semantics, uniqueness or overwrite policy. Use a conversion stage when domains intentionally differ; do not suppress an equality constraint with a cast.

## Representative walkthrough

Read [Associated-Type Join](associated-type-join.md) for the source-oriented design and expected demonstration. A reader of Int keys and String values can feed a matching writer; an Int-valued writer is rejected at formation. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../examples/ecom/src/capability_workflow.telos) and [package manifest](../../../../../../../examples/ecom/Archon.toml) for the dependency context. Selected test case:

```telos
@test
fn associatedTypesComposeAValidatedPricingPipeline() -> Unit {
  let validate = ValidateAmount()
  let discount = DiscountStep(DiscountPolicy(1000, Money(0)))
  let pipeline = Pipeline<ValidateAmount, DiscountStep>(validate, discount)
  match pipeline.run(Money(2000)) {
    Some(value) => expectEqual(value.minorUnits, 1800)
    None => expect(false)
  }
  match pipeline.run(Money(-1)) {
    Some(_) => expect(false)
    None => expect(true)
  }
  let first: Option<ValidatedAmount> = runStep(validate, input: Money(2000))
  let second: Option<Money> = runStep(discount, input: first)
  match second {
    Some(value) => expectEqual(value.minorUnits, 1800)
    None => expect(false)
  }
}
```

Expected assertions (not observed): Pipeline requires A.Output == B.Input; Money(2000) becomes Some(1800); negative input None; runStep agrees.

See [Associated-Type Join](associated-type-join.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Conjunctive Capabilities | Read and write evidence on same type | [conjunctive-capabilities.md](conjunctive-capabilities.md) |
| Associated-Type Join | Copy between stores with equal key and value domains | [associated-type-join.md](associated-type-join.md) |
| Capability Refinement | Refine a base capability through supertrait evidence | [capability-refinement.md](capability-refinement.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/capability_workflow.telos](../../../../../../../examples/ecom/src/capability_workflow.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/typing/associated-types.md](../../../../../../../docs/spec/lang/typing/associated-types.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [capabilities/foundations.md](../foundations.md) — retained draft; extract relevant content without deleting unrelated discussion.
- [capabilities/typed-pipelines.md](../typed-pipelines.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: CAP02.
