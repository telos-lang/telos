# Iterator

**Status: substantive head draft; representative source unverified.**

## Central pattern

Separate stateful traversal from source creation.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Repeatable source, independent cursors](diagrams/collections-iterator-overview.diagram.svg)

Fresh cursors share source storage but own independent position and exhaustion; mutation safety is separate.

### Independent cursor pulls

![Independent cursor pulls](diagrams/independent-cursors.diagram.svg)

Selected calls from the cursor factory miniature: two List.iter results have independent positions. The List is shared; mutation during traversal is a separate policy.

## Representative design

Traverse an indexed source while making position and exhaustion explicit.

ListIter stores cursor state and reads through List's indexed operations. A generic indexed cursor needs a source, a reader, a valid extent and a terminal state.

## Guarantees and trade-offs

Mutating the underlying source while traversing needs an explicit invalidation or snapshot policy. Iteration is not random access itself. Use a pull cursor for sources without meaningful indices.

## Representative walkthrough

Read [Indexed Cursor](indexed-cursor.md) for the source-oriented design and expected demonstration. A finite sequence yields each indexed element once, then None repeatedly; no read is attempted beyond the extent. This is not an execution receipt.

### Iterable source versus stateful cursor

![Iterable source versus stateful cursor](diagrams/universe-iteration-contracts.diagram.svg)

The Universe Iterate and Iter traits define separate source and pull capabilities. Their associated Item types must agree; selecting a member opens the corresponding source line.

## Complete representative example

Produce a fresh cursor for each independent traversal of a repeatable source. List.iter returns a new ListIter; each owns position and exhaustion. Source storage remains shared.

Source: [main.telos](examples/cursor-factory/main.telos); see [Cursor Factory](cursor-factory.md).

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

Expected output (not observed):

```text
4
9
4
true
true
```

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Pull Cursor | Next callback drives traversal; proposed factory design | [pull-cursor.md](pull-cursor.md) |
| Indexed Cursor | Source and indexed reader; bounds and exhaustion | [indexed-cursor.md](indexed-cursor.md) |
| Unfolding Cursor | Explicit state transition; sticky exhaustion | [unfolding-cursor.md](unfolding-cursor.md) |
| Cursor Factory | Fresh independent cursor per source request | [cursor-factory.md](cursor-factory.md) |
| Shared Cursor Base | Factor exhaustion mechanics; proposed reusable base | [shared-cursor-base.md](shared-cursor-base.md) |

## Source and verification notes

- Source seed: [packages/universe](../../../../../../../packages/universe). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/traits/iteration.md](../../../../../../../docs/spec/lang/traits/iteration.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: I01, I02.

### Iter · source declaration

![Iter · source declaration](diagrams/source-declaration-d3dc12e8d875616fe681.diagram.svg)

Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.
