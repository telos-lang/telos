# Typed Failure

**Status: substantive head draft; representative source unverified.**

## Central pattern

Preserve expected failure semantics through the public contract.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Explicit failure alternatives](diagrams/errors-typed-failure-overview.diagram.svg)

A Result-shaped sum separates successful and failed values from raised diagnostics.

## Representative design

Model absence explicitly when callers do not need a reason.

lookup returns Option<Int>; display exhaustively handles Some and None.

### Complete miniature

From [the representative recipe](optional-outcome.md) and its [source](examples/optional-outcome/main.telos).

```telos
fn lookup(_ id: Int) -> Option<Int> {
  if id == 7 { return Some(42) }
  None
}

fn display(_ value: Option<Int>) -> String {
  match value {
    Some(code) => "\(code)"
    None => "missing"
  }
}
System.print(display(lookup(7)))
System.print(display(lookup(8)))
```

Expected behavior:

```text
42
missing
```

### Design forces and selection

Option does not distinguish missing, denied and unavailable. Do not collapse those outcomes if callers must react differently. Use Result<T,E> or a domain sum when failure categories have meaning.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Optional Outcome | Absence without reason where appropriate | [optional-outcome.md](optional-outcome.md) |
| Domain Result | Failure alternatives with meaningful payloads | [domain-result.md](domain-result.md) |
| Failure Normalization | Translate provider-specific error to domain failure | [failure-normalization.md](failure-normalization.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/workflows.telos](../../../../../../../examples/ecom/src/workflows.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/diagnostic/result.md](../../../../../../../docs/spec/lang/diagnostic/result.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: E01.
