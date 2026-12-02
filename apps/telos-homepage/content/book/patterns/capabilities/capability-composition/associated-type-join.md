# Associated-Type Join

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

A source and destination must agree on key and item types before data can be copied.

## Design

Introduce Reader and Writer capabilities with owned associated types. Constrain both providers and state qualified equalities for their keys and values at the generic boundary. The pipeline's Output/Input equality is an existing analogue, not a store implementation.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../examples/ecom/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../examples/ecom/src/capability_workflow.telos)
- [Package implementation modules](../../../../../../../examples/ecom/src)
- [testkit dependency](../../../../../../../packages/testkit)
- [measure dependency](../../../../../../../packages/measure)
- [hypothesis dependency](../../../../../../../packages/hypothesis)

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

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): Pipeline requires A.Output == B.Input; Money(2000) becomes Some(1800); negative input None; runStep agrees.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A reader of Int keys and String values can feed a matching writer; an Int-valued writer is rejected at formation.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Compatible associated types do not prove transactional semantics, uniqueness or overwrite policy.

## Alternatives and trade-offs

Use a conversion stage when domains intentionally differ; do not suppress an equality constraint with a cast.

## References

- [Normative owner](../../../../../../../docs/spec/lang/typing/associated-types.md)
- [Full repository source](../../../../../../../examples/ecom/src/capability_workflow.telos) — locate `export data Pipeline`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
