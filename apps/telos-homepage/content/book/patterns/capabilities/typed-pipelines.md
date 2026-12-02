# Associated-type pipelines

**CAP05–CAP07 · Draft, source-backed; examples unverified**

## Intent

Compose heterogeneous operations while retaining the input, output and intermediate types that make their composition valid. Avoid runtime casts and the premature erasure of the intermediate representation.

## A concrete business workflow

The commerce example has two independent stages: validate a positive monetary amount and apply a discount to the validated result. Validation can fail, so the second stage accepts Option<ValidatedAmount>, not just a raw amount.

The actual source declarations are:

```telos
export trait WorkflowStep {
  type Input
  type Output
  run(_ input: Self::Input) -> Self::Output
}

export data ValidateAmount()
export data ValidatedAmount private(_ amount: Money)
```

```telos
impl WorkflowStep for ValidateAmount {
  type Input = Money
  type Output = Option<ValidatedAmount>
  run(_ input: Money) -> Option<ValidatedAmount> {
    if input.minorUnits <= 0 { return None }
    Some(ValidatedAmount(input))
  }
}
```

```telos
export data DiscountStep(_ policy: DiscountPolicy)

impl WorkflowStep for DiscountStep {
  type Input = Option<ValidatedAmount>
  type Output = Option<Money>
  run(_ input: Option<ValidatedAmount>) -> Option<Money> {
    match input {
      Some(value) => Some(policy.apply(value.amount))
      None => None
    }
  }
}
```

These are source excerpts, not independently compilable files; imports and the remaining source are in [capability_workflow.telos](../../../../../../examples/ecom/src/capability_workflow.telos).

## Composition is a relationship

```telos
export data Pipeline<A, B>(_ first: A, _ second: B)
  where A |= WorkflowStep, B |= WorkflowStep, <A as WorkflowStep>::Output == <B as WorkflowStep>::Input

impl<A, B> Pipeline<A, B>
  where A |= WorkflowStep, B |= WorkflowStep, <A as WorkflowStep>::Output == <B as WorkflowStep>::Input
{
  run(_ input: A::Input) -> B::Output {
    second.run(first.run(input))
  }
}
```

The constraint relates the two independent witnesses. It rules out forming a Pipeline whose first result does not equal the second input, under the current declaration's equality contract. The method needs neither a dynamic cast nor a runtime type-selection branch to connect those two values.

```text
Money
  -> ValidateAmount
  -> Option<ValidatedAmount>
  -> DiscountStep
  -> Option<Money>
```

The existing test associatedTypesComposeAValidatedPricingPipeline expects a 2,000-minor-unit amount with a 10% discount to become 1,800; a negative amount returns None. These are source expectations, not a new test receipt.

## Intended negative behavior

```telos compile_fail
from ecom.capability_workflow import Pipeline, ValidateAmount

fn reject() -> Pipeline<ValidateAmount, ValidateAmount> {
  Pipeline<ValidateAmount, ValidateAmount>(ValidateAmount(), ValidateAmount()) // ERROR: Output != Input
}
```

Both stages have valid WorkflowStep evidence. Their composition is invalid because Option<ValidatedAmount> is not Money. The negative fixture isolates the relationship rather than simply attempting to call an unknown method.

## Recursive composition and typed failures

The existing Pipeline has an inherent run method, not a WorkflowStep conformance. A possible extension would give the wrapper a conformance with Input = A::Input and Output = B::Output, permitting recursively nested pipelines. This is a design proposal, not part of the cited source.

For richer failure semantics, a different contract could expose Failure and return Result<Output,Failure>. A two-stage composition could then use a sum distinguishing First(error) and Second(error), preserving both failure types. Propagate failures deliberately: unlike the existing Option-as-intermediate model, a short-circuiting pipeline should not invoke its second stage after the first returns failure.

## When to use this pattern

Use it when a sequence is reused, independently composed, or checked as part of a public generic API. For one local pair of calls, direct composition may be clearer. Exact equality is a deliberate restrictive policy; an alternative that accepts a subtype or an explicit conversion needs its own relation and evidence.

Verification: [positive source](../../../../../../examples/ecom/src/capability_workflow.telos), [negative source](../../../../../../examples/ecom/verification/negative/pipeline-mismatch.telos), [associated types](../../../../../../docs/spec/lang/typing/associated-types.md), [constraints](../../../../../../docs/spec/lang/typing/generic-constraints.md).
