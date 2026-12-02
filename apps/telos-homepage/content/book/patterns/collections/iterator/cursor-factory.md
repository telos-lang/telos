# Cursor Factory

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Produce a fresh cursor for each independent traversal of a repeatable source.

## Scenario

Two List cursors independently start at 4; one can advance to 9 without moving the other.

## Design and breakdown

List.iter returns a new ListIter; each owns position and exhaustion. Source storage remains shared.

![Repeatable source, independent cursors](diagrams/collections-iterator-overview.diagram.svg)

### Independent cursor pulls

![Independent cursor pulls](diagrams/independent-cursors.diagram.svg)

Selected calls from the cursor factory miniature: two List.iter results have independent positions. The List is shared; mutation during traversal is a separate policy.

### Iterable source versus stateful cursor

![Iterable source versus stateful cursor](diagrams/universe-iteration-contracts.diagram.svg)

The Universe Iterate and Iter traits define separate source and pull capabilities. Their associated Item types must agree; selecting a member opens the corresponding source line.

## Complete source

File: [main.telos](examples/cursor-factory/main.telos). Requires a compatible Universe.

```telos
let values = List<Int>()
values.append(4)
values.append(9)

let first = values.iter
let second = values.iter
System.print(first.next.unwrap)
System.print(first.next.unwrap)
System.print(second.next.unwrap)
System.print(first.next.isNone)
System.print(first.next.isNone)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/collections/iterator/examples/cursor-factory/main.telos
```

Expected output (not observed):

```text
4
9
4
true
true
```

## Guarantees and obligations

Fresh cursor state does not imply a snapshot of mutable List storage. Avoid source mutation during iteration unless the contract explicitly permits it.

## Alternatives and trade-offs

Use a single-pass Iter when independent traversal is not required.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

### Iter · source declaration

![Iter · source declaration](diagrams/source-declaration-d3dc12e8d875616fe681.diagram.svg)

Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.
