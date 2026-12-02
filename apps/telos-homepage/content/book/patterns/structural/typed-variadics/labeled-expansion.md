# Labeled Expansion

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Forward named arguments without converting them to positional arguments.

## Scenario

A pack of currency and audited labels supplies a reporting call.

## Design and breakdown

The labeled lane is replayed with **. Matching labels, not insertion order, determine the admitted invocation.

### Complete Pack replay retains both lanes

![Complete Pack replay retains both lanes](diagrams/report-pack-lanes.diagram.svg)

The miniature Pack(7, 300, currency: USD, audited: true) carries two positional and two keyed arguments. Complete replay preserves the lane distinction and labels.

## Complete source

File: [main.telos](examples/labeled-expansion/main.telos). Requires a compatible Universe.

```telos
fn describe(currency: String, audited: Bool) -> String {
  if audited { return currency + ":audited" }
  currency
}

let args = Pack(currency: "EUR", audited: false)
System.print(describe(**args))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/structural/typed-variadics/examples/labeled-expansion/main.telos
```

Expected output (not observed):

```text
EUR
```

## Guarantees and obligations

Unknown or duplicate labels must not silently be discarded.

## Alternatives and trade-offs

Use direct named arguments for fixed call sites and *** for complete mixed-lane forwarding.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Related repository source](../../../../../../../examples/ecom/src/report_packs.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
