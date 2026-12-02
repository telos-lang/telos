# Evidence Value

**Status: substantive head draft; representative source unverified.**

## Central pattern

Represent domain evidence through controlled construction and precise indices.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Witness issuance and scoped use](diagrams/capabilities-evidence-value-overview.diagram.svg)

An evidence value carries scope; the issuer and consumer have separate obligations.

## Representative design

Represent a permitted conversion with an explicit directional value.

Rate<F,T> owns a positive numerator and denominator behind a private constructor. convert consumes Amount<F> and yields Amount<T>.

### Complete miniature

From [the representative recipe](directed-witness.md) and its [source](examples/directed-witness/main.telos).

```telos
data USD()
data EUR()
data Amount<C: Type>(_ minorUnits: Int)
data Rate<F: Type, T: Type> private(_ numerator: Int, _ denominator: Int)

impl<F, T> Rate<F, T> {
  Self.of(_ numerator: Int, over denominator: Int) -> Option<Rate<F, T>> {
    if numerator <= 0 or denominator <= 0 { return None }
    Some(Rate<F, T>(numerator, denominator))
  }

  convert(_ amount: Amount<F>) -> Amount<T>
    = Amount<T>((amount.minorUnits * numerator) ~/ denominator)
}

match Rate<USD, EUR>.of(9, over: 10) {
  Some(rate) => System.print(rate.convert(Amount<USD>(100)).minorUnits)
  None => System.print("invalid rate")
}
```

Expected behavior:

```text
90
```

### Design forces and selection

The direction is typed; positivity is checked at creation. Integer truncation is a deliberate miniature policy, not general fiscal settlement. Use rational exact quantities and an explicit rounding policy for production settlement.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Indexed Permission | ApprovePurchase versus IssueRefund; reject mismatch | [indexed-permission.md](indexed-permission.md) |
| Scoped Grant | Static permission category plus runtime tenant check | [scoped-grant.md](scoped-grant.md) |
| Directed Witness | ExchangeRate<From,To>; wrong direction rejected | [directed-witness.md](directed-witness.md) |
| Authority Amplification | Trusted dual approval checks resource, principals, freshness | [authority-amplification.md](authority-amplification.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/authorization.telos](../../../../../../../examples/ecom/src/authorization.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/construction.md](../../../../../../../docs/spec/lang/product/construction.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [capabilities/authority-and-delegation.md](../authority-and-delegation.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: CAP18, CAP19, CAP22, CAP30, X04.
