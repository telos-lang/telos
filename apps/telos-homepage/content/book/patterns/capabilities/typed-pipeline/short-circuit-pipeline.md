# Short-Circuit Pipeline

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Stop a pipeline before invoking its next stage when a prior stage fails.

## Scenario

Valid positive amounts are doubled; a negative amount yields None.

## Design and breakdown

Validate returns an Option. compose matches the first output and calls double only in Some. Unlike Option-as-input composition, the second stage does not handle absence.

## Complete source

File: [main.telos](examples/short-circuit-pipeline/main.telos). Requires a compatible Universe.

```telos
data Positive private(_ value: Int)

impl Positive {
  Self.of(_ input: Int) -> Option<Positive> {
    if input <= 0 { return None }
    Some(Positive(input))
  }
}

fn double(_ input: Positive) -> Int = input.value * 2

fn compose(_ raw: Int) -> Option<Int> {
  match Positive.of(raw) {
    Some(value) => Some(double(value))
    None => None
  }
}
match compose(6) {
  Some(value) => System.print(value)
  None => System.print("invalid")
}
match compose(-1) {
  Some(value) => System.print(value)
  None => System.print("invalid")
}
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/capabilities/typed-pipeline/examples/short-circuit-pipeline/main.telos
```

Expected output (not observed):

```text
12
invalid
```

## Guarantees and obligations

The match controls activation; neither stage is automatically pure. A stateful second stage would need an explicit call-count test.

## Alternatives and trade-offs

Use Result to retain failure detail, and an associated-type composition wrapper for generic stages.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/typing/generic-constraints.md)
- [Related repository source](../../../../../../../examples/ecom/src/capability_workflow.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
