# External Input Refinement

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Convert untrusted representation into an admissible domain value exactly once at a boundary.

## Design

Use a parser or structural check, then a validated factory. On failure retain an explicit domain outcome; never construct private evidence with unchecked external values.

## Implementation reading

Read the [source module](../../../../../../../examples/ecom/src/capability_workflow.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

The following bounded excerpt is from examples/ecom/src/capability_workflow.telos (line 17). It is **not** a complete standalone program. The linked file supplies the surrounding declarations and imports.

```telos
impl WorkflowStep for ValidateAmount {
  type Input = Money
  type Output = Option<ValidatedAmount>
  run(_ input: Money) -> Option<ValidatedAmount> {
    if input.minorUnits <= 0 { return None }
    Some(ValidatedAmount(input))
  }
}

export data DiscountStep(_ policy: DiscountPolicy)

impl WorkflowStep for DiscountStep {
  type Input = Option<ValidatedAmount>
  type Output = Option<Money>
  run(_ input: Option<ValidatedAmount>) -> Option<Money> {
    match input {
```

## Demonstration and verification obligations

Expected behavior to establish: Positive input yields a validated amount; zero or negative input yields a rejected outcome without entering the core.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A type test proves membership in a testable type, not business validation. Keep malformed input and policy denial distinct if needed.

## Alternatives and trade-offs

Use Option for indistinguishable absence, Result for meaningful failure reasons.

## References

- [Normative owner](../../../../../../../docs/spec/lang/diagnostic/README.md)
- [Full repository source](../../../../../../../examples/ecom/src/capability_workflow.telos) — locate `impl WorkflowStep for ValidateAmount`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
