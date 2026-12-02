# Positional Expansion

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Forward a heterogeneous positional lane without reconstructing individual arguments.

## Scenario

A two-position pack is replayed into a function taking Int and String.

## Design and breakdown

Pack owns the original ordered positions. * expansion replays the positional lane at the call site.

### Complete Pack replay retains both lanes

![Complete Pack replay retains both lanes](diagrams/report-pack-lanes.diagram.svg)

The miniature Pack(7, 300, currency: USD, audited: true) carries two positional and two keyed arguments. Complete replay preserves the lane distinction and labels.

## Complete source

File: [main.telos](examples/positional-expansion/main.telos). Requires a compatible Universe.

```telos
fn describe(_ id: Int, _ name: String) -> String {
  "\(id):\(name)"
}

let args = Pack(7, "Ada")
System.print(describe(*args))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/structural/typed-variadics/examples/positional-expansion/main.telos
```

Expected output (not observed):

```text
7:Ada
```

## Guarantees and obligations

Expansion preserves order and typing; it does not invent missing positional arguments.

## Alternatives and trade-offs

Use *** for a pack that contains both positional and labeled arguments.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Related repository source](../../../../../../../examples/ecom/src/report_packs.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
