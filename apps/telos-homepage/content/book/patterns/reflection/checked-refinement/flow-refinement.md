# Flow Refinement

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Narrow a broad value through a compiler-recognized membership test before reading a specific component.

## Scenario

A value may be an identifier or another value; a matching identifier yields its integer.

## Design and breakdown

The subject has type Any. The successful is branch admits the Identifier projection; the false branch handles non-membership.

### Membership test branches

![Membership test branches](diagrams/membership-branches.diagram.svg)

The successful branch can read Identifier.value after a fixed-target membership test. The other branch returns a separate description. This models control flow, not a mutable object state.

### Refinement narrows the static type

![Refinement narrows the static type](diagrams/nominal-refinement-order.diagram.svg)

Selected subtype relations of the illustrative Identifier data type. A successful membership test admits the narrower Identifier observation. The arrows are subtype facts, not control-flow transitions.

## Complete source

File: [main.telos](examples/flow-refinement/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Identifier(_ value: Int)

fn describe(_ candidate: Any) -> String {
  if candidate is Identifier {
    return "\(candidate.value)"
  }
  "not an identifier"
}

System.print(describe(Identifier(7)))
System.print(describe("other"))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/reflection/checked-refinement/examples/flow-refinement/main.telos
```

Expected output (not observed execution):

```text
7
not an identifier
```

## Guarantees and obligations

A failed proof of subtype is not proof of disjointness. Runtime tests require a testable semantic target.

## Alternatives and trade-offs

Use a closed sum and match when all alternatives are known and controlled.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/typing/type-tests.md)
- [Related repository source](../../../../../../../docs/spec/lang/typing/type-tests.md) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
