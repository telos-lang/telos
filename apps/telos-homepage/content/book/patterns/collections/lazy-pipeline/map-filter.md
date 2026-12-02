# Map–Filter

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Compose element transformations and predicates without materializing an intermediate list.

## Scenario

Double values 1, 2, 3 and retain results greater than 2.

## Design and breakdown

Iter.map changes Item; filter preserves the mapped item type. The cursor pulls lazily when next is requested.

## Complete source

File: [main.telos](examples/map-filter/main.telos). Requires a compatible Universe.

```telos
let values = List<Int>()
values.append(1)
values.append(2)
values.append(3)

let cursor = values.iter.map(|value| { value * 2 }).filter(|value| { value > 2 })
System.print(cursor.next.unwrap)
System.print(cursor.next.unwrap)
System.print(cursor.next.isNone)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/collections/lazy-pipeline/examples/map-filter/main.telos
```

Expected output (not observed):

```text
4
6
true
```

## Guarantees and obligations

Filtering can poll several input elements for one output. Callback effects happen during consumption, not necessarily at adapter creation.

## Alternatives and trade-offs

Use eager collection operations when a reusable materialized result is needed.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
