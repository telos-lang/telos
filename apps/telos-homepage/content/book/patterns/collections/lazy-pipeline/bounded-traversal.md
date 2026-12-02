# Bounded Traversal

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Consume a bounded number of items from a traversal.

## Scenario

Take two from 4, 9, 12, and then observe exhaustion.

## Design and breakdown

TakeIter limits successful outputs and stops polling after its terminal transition. The upstream cursor is left positioned at the next unused item.

## Complete source

File: [main.telos](examples/bounded-traversal/main.telos). Requires a compatible Universe.

```telos
let values = List<Int>()
values.append(4)
values.append(9)
values.append(12)

let cursor = values.iter.take(2)
System.print(cursor.next.unwrap)
System.print(cursor.next.unwrap)
System.print(cursor.next.isNone)
System.print(cursor.next.isNone)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/collections/lazy-pipeline/examples/bounded-traversal/main.telos
```

Expected output (not observed):

```text
4
9
true
true
```

## Guarantees and obligations

This does not cap callback execution time or the number of upstream polls inside a filter. Use independent cursors when sharing advancement is undesirable.

## Alternatives and trade-offs

Use slicing for random-access materialized data.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Related repository source](../../../../../../../packages/universe/src/iteration/take.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
