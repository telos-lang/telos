# Closed Sum

**Status: substantive head draft; representative source unverified.**

## Central pattern

Model exhaustive alternatives and shared contracts.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Closed domain alternatives](diagrams/domain-closed-sum-overview.diagram.svg)

Illustrative case membership; the grouping is not a nominal inheritance tree.

## Representative design

Represent mutually exclusive outcomes without invalid combinations of optional fields.

PaymentOutcome is a closed sum. describe eliminates the cases explicitly, and each case owns only its meaningful payload.

### Complete miniature

From [the representative recipe](case-specific-payload.md) and its [source](examples/case-specific-payload/main.telos).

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

Expected behavior:

```text
txn-7
limit
```

### Design forces and selection

Exhaustiveness is a typing obligation; a valid reference or reason still depends on the payment provider. Use Option only when no reason is needed, or Result for conventional success/failure composition.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Case-Specific Payload | Payment outcome; each variant has only meaningful fields | [case-specific-payload.md](case-specific-payload.md) |
| Shared Variant Contract | Event source across differently shaped variants | [shared-variant-contract.md](shared-variant-contract.md) |
| Variant-Specific Behavior | Expression cases with shared evaluation requirement | [variant-specific-behavior.md](variant-specific-behavior.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/authorization.telos](../../../../../../../examples/ecom/src/authorization.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/sums-and-variants.md](../../../../../../../docs/spec/lang/product/sums-and-variants.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: D04, D05.
