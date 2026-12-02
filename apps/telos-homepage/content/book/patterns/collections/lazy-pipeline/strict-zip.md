# Strict Zip

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Pair aligned items and distinguish equal-length exhaustion from mismatched lanes.

## Scenario

Pair 1, 2 with A, B and then observe ordinary exhaustion.

## Design and breakdown

StrictZipIter retains both item types and checks each pull. A length mismatch throws ZipLengthMismatchError; this positive miniature exercises aligned input.

### Strict zip termination and mismatch

![Strict zip termination and mismatch](diagrams/strict-zip-state.diagram.svg)

Illustrative control paths: two values yield a pair, two exhausted inputs end iteration, unequal exhaustion reports a mismatch. Failure endpoint represents the reported error, not a specified post-error recovery policy.

## Complete source

File: [main.telos](examples/strict-zip/main.telos). Requires a compatible Universe.

```telos
let left = List<Int>()
left.append(1)
left.append(2)
let right = List<String>()
right.append("A")
right.append("B")

let cursor = left.iter.zip(right.iter)
let first = cursor.next.unwrap
let second = cursor.next.unwrap
System.print(first[0])
System.print(first[1])
System.print(second[0])
System.print(second[1])
System.print(cursor.next.isNone)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/collections/lazy-pipeline/examples/strict-zip/main.telos
```

Expected output (not observed):

```text
1
A
2
B
true
```

## Guarantees and obligations

A mismatch can consume an unmatched item before being detected. The implementation sets its terminal flag before raising.

## Alternatives and trade-offs

Use a separate explicitly truncating policy when a longer suffix should be discarded.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Related repository source](../../../../../../../packages/universe/src/iteration/zip.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
