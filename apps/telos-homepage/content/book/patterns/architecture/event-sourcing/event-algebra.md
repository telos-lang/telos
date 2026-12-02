# Event Algebra

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Represent observed facts with precise case-specific data rather than stringly typed event maps.

## Scenario

A credit and a closure event are independently printable.

## Design and breakdown

AccountEvent captures the case payload, while describe interprets events without modifying their representation.

## Complete source

File: [main.telos](examples/event-algebra/main.telos). Requires a compatible Universe.

```telos
data AccountEvent {
  Credited(_ amount: Int)
  Closed(_ reason: String)
}

fn describe(_ event: AccountEvent) -> String {
  match event {
    Credited(amount) => "credited \(amount)"
    Closed(reason) => "closed \(reason)"
  }
}

System.print(describe(Credited(8)))
System.print(describe(Closed("finished")))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/architecture/event-sourcing/examples/event-algebra/main.telos
```

Expected output (not observed):

```text
credited 8
closed finished
```

## Guarantees and obligations

A closed sum describes event alternatives, not durable ordering, event identifiers or schema evolution.

## Alternatives and trade-offs

Use an envelope product for independent metadata common to all persisted events.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/events.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
