# Case-Specific Payload

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Represent mutually exclusive outcomes without invalid combinations of optional fields.

## Scenario

An approved payment has a reference; a declined payment has a reason.

## Design and breakdown

PaymentOutcome is a closed sum. describe eliminates the cases explicitly, and each case owns only its meaningful payload.

## Complete source

File: [main.telos](examples/case-specific-payload/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data PaymentOutcome {
  Approved(_ reference: String)
  Declined(_ reason: String)
}

fn describe(_ outcome: PaymentOutcome) -> String {
  match outcome {
    Approved(reference) => reference
    Declined(reason) => reason
  }
}

System.print(describe(Approved("txn-7")))
System.print(describe(Declined("limit")))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/closed-sum/examples/case-specific-payload/main.telos
```

Expected output (not observed execution):

```text
txn-7
limit
```

## Guarantees and obligations

Exhaustiveness is a typing obligation; a valid reference or reason still depends on the payment provider.

## Alternatives and trade-offs

Use Option only when no reason is needed, or Result for conventional success/failure composition.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/authorization.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
