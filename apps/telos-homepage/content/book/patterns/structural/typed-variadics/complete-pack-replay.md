# Complete Pack Replay

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Replay both positional and labeled argument lanes without losing the original selector shape.

## Scenario

A report accepts an id, amount, currency and audited flag.

## Design and breakdown

Pack holds both argument lanes; *** expands the complete pack at the call boundary.

### Complete Pack replay retains both lanes

![Complete Pack replay retains both lanes](diagrams/report-pack-lanes.diagram.svg)

The miniature Pack(7, 300, currency: USD, audited: true) carries two positional and two keyed arguments. Complete replay preserves the lane distinction and labels.

### Argument coordinates bind to selector lanes

![Argument coordinates bind to selector lanes](diagrams/pack-selector-mapping.diagram.svg)

Illustrative mapping of the complete replay example. Positions match in order and named arguments retain their labels; this diagram does not implement binding.

## Complete source

File: [main.telos](examples/complete-pack-replay/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
fn summarize(_ id: Int, _ amount: Int, currency: String, audited: Bool) -> String {
  if audited { return currency + ":audited" }
  currency
}

let arguments = Pack(7, 300, currency: "USD", audited: true)
System.print(summarize(***arguments))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/structural/typed-variadics/examples/complete-pack-replay/main.telos
```

Expected output (not observed execution):

```text
USD:audited
```

## Negative fixture

Complete replay cannot omit the required audited label. File: [reject.telos](examples/complete-pack-replay/reject.telos).

```telos compile_fail
fn summarize(_ id: Int, _ amount: Int, currency: String, audited: Bool) -> String {
  if audited { return currency + ":audited" }
  currency
}

let arguments = Pack(7, 300, currency: "USD")
let invalid = summarize(***arguments)
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/structural/typed-variadics/examples/complete-pack-replay/reject.telos
```

The intended semantic diagnostic remains to be verified independently of parse and bootstrap success.

## Guarantees and obligations

Labels and lane order are not interchangeable. A typed pack is not an untyped argument array.

## Alternatives and trade-offs

Use * or ** separately when forwarding only one lane intentionally.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Related repository source](../../../../../../../examples/ecom/src/report_packs.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

### PositionalPackView · source declaration

![PositionalPackView · source declaration](diagrams/source-declaration-bddda21987abacbacca9.diagram.svg)

Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.

### LabeledPackView · source declaration

![LabeledPackView · source declaration](diagrams/source-declaration-e35eb1951e753c160359.diagram.svg)

Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.
