# Associated-Stage Composition

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Compose independently implemented stages only when the first stage's output and the second stage's input satisfy an exact type relationship.

## Scenario

Validate a positive monetary amount before applying a fixed 10% discount. Invalid inputs remain absent, not silently converted to valid amounts.

## Design

Use a WorkflowStep trait owning Input and Output. A generic Pipeline requires both conformance witnesses and equality of the adjacent associated types. Use a simplified fixed discount policy with small integral inputs.

## Composition at a glance

![WorkflowStep stages with compatible associated input and output ports](diagrams/associated-stage-composition.diagram.svg)

The intermediate Option is supplied to DiscountStep even on absence. See the source for its explicit None propagation.

### Evidence for a well-formed typed pipeline

![Evidence for a well-formed typed pipeline](diagrams/associated-evidence-derivation.diagram.svg)

The Pipeline formation contract requires two independent conformances and equality of the intermediate associated types. The conclusion represents formation under the written premises; no behavioral law is inferred.

## Complete source

File: [main.telos](examples/associated-stage-composition/main.telos). This standalone loose-source example uses only Universe; no external package dependencies.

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

## Breakdown

### 1. Own the relation in the trait

WorkflowStep owns Input and Output. Each concrete conformance supplies its own types and compatible run behavior.

### 2. Preserve validation information

ValidateAmount yields Option<ValidatedAmount>. DiscountStep deliberately accepts that same type and propagates None. This is an Option-as-intermediate design, not a generic short-circuit interpreter.

### 3. State compatibility at formation

Pipeline requires two witnesses and an explicit qualified equality. The generic implementation can pass first.run(input) to second.run without erasure or a cast.

### 4. Execute and inspect

The positive input produces a net amount of 1800; a negative input produces None. The miniature fixes the discount at 10% with integer truncation and does not claim a general fiscal rounding policy.

## Demonstration

From the repository root, using a compatible locally built developer interpreter:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/capabilities/typed-pipeline/examples/associated-stage-composition/main.telos
```

Expected standard output (not an execution receipt):

```text
net: 1800
invalid amount
```

## Negative or failure case

Both ValidateAmount stages satisfy WorkflowStep, but the first returns Option<ValidatedAmount> and the second expects Money. Their adjacent types are not equal.

File: [reject.telos](examples/associated-stage-composition/reject.telos). Keep it separate from the positive program.

```telos compile_fail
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

fn reject() -> Pipeline<ValidateAmount, ValidateAmount> {
  Pipeline<ValidateAmount, ValidateAmount>(ValidateAmount(), ValidateAmount()) // ERROR: Output != Input
}
```

```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/capabilities/typed-pipeline/examples/associated-stage-composition/reject.telos
```

The intended semantic rejection must be distinguished from unrelated toolchain or parser failure.

## Guarantees and responsibilities

The current Pipeline supplies an inherent run operation; it is not itself a WorkflowStep unless a conformance is added. Equality is stronger than substitutability; relaxing it requires an explicit supported relationship. This example does not prove that every stage obeys business laws or has no side effects.

## Alternatives and trade-offs

For a one-off sequence, call the two stages directly. For generic short-circuit failure propagation, choose a separate fallible-stage capability with explicit Failure types.

## Verification and references

Source-backed adaptation of [examples/ecom/src/capability_workflow.telos](../../../../../../../examples/ecom/src/capability_workflow.telos). The standalone example is newly authored, not a verbatim excerpt.

See [head chapter](README.md) and [example registry](../../../verification/examples.json).

- [objects/traits.md](../../../../../../../docs/spec/lang/objects/traits.md)
- [typing/associated-types.md](../../../../../../../docs/spec/lang/typing/associated-types.md)
- [typing/generic-constraints.md](../../../../../../../docs/spec/lang/typing/generic-constraints.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
