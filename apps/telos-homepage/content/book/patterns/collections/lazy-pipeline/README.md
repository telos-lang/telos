# Lazy Pipeline

**Status: substantive head draft; representative source unverified.**

## Central pattern

Compose traversal adapters without materializing intermediates unnecessarily.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Lazy iterator stages](diagrams/collections-lazy-pipeline-overview.diagram.svg)

Typed stages are lazy; matching displayed ports are not proof of canonical type identity.

## Representative design

Consume a finite prefix of a potentially unbounded cursor.

Iter.take constructs TakeIter with an upstream cursor and nonnegative count. It stops without polling upstream once its limit is reached, and remembers exhaustion.

## Guarantees and trade-offs

Taking N output items may require more than N upstream polls after filtering. Negative counts are argument errors. Use an eager collection slice for already materialized finite data; use take for streaming sources.

## Representative walkthrough

Read [Bounded Traversal](bounded-traversal.md) for the source-oriented design and expected demonstration. Taking zero items polls nothing; taking two yields at most two values; subsequent next remains None. This is not an execution receipt.

## Complete representative example

Compose element transformations and predicates without materializing an intermediate list. Iter.map changes Item; filter preserves the mapped item type. The cursor pulls lazily when next is requested.

Source: [main.telos](examples/map-filter/main.telos); see [Map–Filter](map-filter.md).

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

Expected output (not observed):

```text
4
6
true
```

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Map–Filter | Preserve item relationship through adapters | [map-filter.md](map-filter.md) |
| Flat Map | Nested traversal; exhaustion propagation | [flat-map.md](flat-map.md) |
| Bounded Traversal | Take from potentially infinite source | [bounded-traversal.md](bounded-traversal.md) |
| Strict Zip | Current StrictZipIter semantics; verify mismatch handling | [strict-zip.md](strict-zip.md) |

## Source and verification notes

- Source seed: [packages/universe](../../../../../../../packages/universe). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/traits/iteration.md](../../../../../../../docs/spec/lang/traits/iteration.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: I03.
