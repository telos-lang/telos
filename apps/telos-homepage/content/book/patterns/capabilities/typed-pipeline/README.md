# Typed Pipeline

**Status: substantive head draft; representative source parsed; semantic and runtime verification pending.**

## Intent and motivation

A pipeline composes behavior by relating the outputs and inputs of independent stages. A generic relationship keeps intermediate types intact rather than erasing them into a universal representation.

## General design

Compose stages with precise intermediate relationships.

## Typed ports at a glance

![ValidateAmount output Option<ValidatedAmount> equals DiscountStep input](diagrams/associated-stage-composition.diagram.svg)

The shared port labels represent the associated-type equality required by Pipeline. They are not a substitute for its generic constraint.

### Evidence for a well-formed typed pipeline

![Evidence for a well-formed typed pipeline](diagrams/associated-evidence-derivation.diagram.svg)

The Pipeline formation contract requires two independent conformances and equality of the intermediate associated types. The conclusion represents formation under the written premises; no behavioral law is inferred.

## Complete representative example

File: [main.telos](examples/associated-stage-composition/main.telos). Shared with the [Associated-Stage Composition](associated-stage-composition.md) recipe.

```telos
data Money(_ minorUnits: Int)
data ValidatedAmount private(_ amount: Money)

trait WorkflowStep {
  type Input
  type Output

  run(_ input: Self::Input) -> Self::Output
}

data ValidateAmount()

impl WorkflowStep for ValidateAmount {
  type Input = Money
  type Output = Option<ValidatedAmount>

  run(_ input: Money) -> Option<ValidatedAmount> {
    if input.minorUnits <= 0 { return None }
    Some(ValidatedAmount(input))
  }
}

data DiscountStep()

impl WorkflowStep for DiscountStep {
  type Input = Option<ValidatedAmount>
  type Output = Option<Money>

  run(_ input: Option<ValidatedAmount>) -> Option<Money> {
    match input {
      Some(value) => Some(Money(value.amount.minorUnits - value.amount.minorUnits ~/ 10))
      None => None
    }
  }
}

data Pipeline<A, B>(
  _ first: A,
  _ second: B,
)
  where A |= WorkflowStep,
        B |= WorkflowStep,
        <A as WorkflowStep>::Output == <B as WorkflowStep>::Input

impl<A, B> Pipeline<A, B>
  where A |= WorkflowStep,
        B |= WorkflowStep,
        <A as WorkflowStep>::Output == <B as WorkflowStep>::Input
{
  run(_ input: A::Input) -> B::Output {
    second.run(first.run(input))
  }
}

fn describe(_ result: Option<Money>) -> String {
  match result {
    Some(value) => "net: \(value.minorUnits)"
    None => "invalid amount"
  }
}

let pipeline = Pipeline<ValidateAmount, DiscountStep>(
  ValidateAmount(),
  DiscountStep(),
)

System.print(describe(pipeline.run(Money(2000))))
System.print(describe(pipeline.run(Money(-1))))
```

## Walkthrough

**Own the relation in the trait.** WorkflowStep owns Input and Output. Each concrete conformance supplies its own types and compatible run behavior.

**Preserve validation information.** ValidateAmount yields Option<ValidatedAmount>. DiscountStep deliberately accepts that same type and propagates None. This is an Option-as-intermediate design, not a generic short-circuit interpreter.

**State compatibility at formation.** Pipeline requires two witnesses and an explicit qualified equality. The generic implementation can pass first.run(input) to second.run without erasure or a cast.

**Execute and inspect.** The positive input produces a net amount of 1800; a negative input produces None. The miniature fixes the discount at 10% with integer truncation and does not claim a general fiscal rounding policy.

## Demonstration

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/capabilities/typed-pipeline/examples/associated-stage-composition/main.telos
```

Expected output:

```text
net: 1800
invalid amount
```

## Pattern selection

Use exact associated equality for strict stage compatibility; add a conformance for recursive composition, a separate fallible contract for short circuiting, and a typed failure algebra when stage provenance matters.

## Guarantees and limits

- The existence of conformance evidence does not imply purity or business correctness.
- The demonstrated wrapper does not itself conform to WorkflowStep.

The individual recipes develop these alternatives with their own complete source and relevant negative checks.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Associated-Stage Composition | ValidateAmount and DiscountStep; reject pipeline-mismatch | [associated-stage-composition.md](associated-stage-composition.md) |
| Recursive Pipeline | Pipeline itself conforms to stage contract; proposed extension | [recursive-pipeline.md](recursive-pipeline.md) |
| Short-Circuit Pipeline | First failure prevents next stage activation | [short-circuit-pipeline.md](short-circuit-pipeline.md) |
| Stage-Indexed Failure | Sum retains originating stage error type | [stage-indexed-failure.md](stage-indexed-failure.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/capability_workflow.telos](../../../../../../../examples/ecom/src/capability_workflow.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/typing/generic-constraints.md](../../../../../../../docs/spec/lang/typing/generic-constraints.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [capabilities/typed-pipelines.md](../typed-pipelines.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: CAP05, CAP06.
