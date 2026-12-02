# Optimistic Revision

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Reject writes based on a stale observed version rather than silently losing a concurrent update.

## Scenario

A row at revision 2 accepts a change based on 2, then rejects another based on 2.

## Design and breakdown

Row is a snapshot; replace checks the expected revision and returns a new row in Option.

![Optimistic revision admission](diagrams/architecture-revisioned-repository-overview.diagram.svg)

### Compare and update transaction

![Compare and update transaction](diagrams/compare-and-update.diagram.svg)

Illustrative successful optimistic update. The repository must implement the revision comparison and update atomically; a separate client-side read is not sufficient.

## Complete source

File: [main.telos](examples/optimistic-revision/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Row(_ revision: Int, _ value: String)

fn replace(_ row: Row, expected: Int, value: String) -> Option<Row> {
  if row.revision != expected { return None }
  Some(Row(row.revision + 1, value))
}

let row = Row(2, "old")
match replace(row, expected: 2, value: "new") {
  Some(updated) => {
    System.print(updated.revision)
    match replace(updated, expected: 2, value: "stale") {
      None => System.print("conflict")
      Some(_) => System.print("unexpected")
    }
  }
  None => System.print("unexpected")
}
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/architecture/revisioned-repository/examples/optimistic-revision/main.telos
```

Expected output (not observed execution):

```text
3
conflict
```

## Guarantees and obligations

The pure check illustrates the protocol, not atomic compare-and-swap. A real repository must enforce the comparison and write in one transaction.

## Alternatives and trade-offs

Use a lock or transactional conditional update at the persistence boundary.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/model.md)
- [Related repository source](../../../../../../../examples/ecom/src/repository.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
