# Revisioned Repository

**Status: substantive head draft; representative source unverified.**

## Central pattern

Preserve value snapshots and detect conflicting updates.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Optimistic revision admission](diagrams/architecture-revisioned-repository-overview.diagram.svg)

Only a matching expected revision admits the update; atomicity is an implementation obligation.

## Representative design

Reject writes based on a stale observed version rather than silently losing a concurrent update.

Row is a snapshot; replace checks the expected revision and returns a new row in Option.

### Complete miniature

From [the representative recipe](optimistic-revision.md) and its [source](examples/optimistic-revision/main.telos).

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

Expected behavior:

```text
3
conflict
```

### Design forces and selection

The pure check illustrates the protocol, not atomic compare-and-swap. A real repository must enforce the comparison and write in one transaction. Use a lock or transactional conditional update at the persistence boundary.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Persistent Repository | Write returns new repository and row | [persistent-repository.md](persistent-repository.md) |
| Optimistic Revision | Reject stale update; verify version policy | [optimistic-revision.md](optimistic-revision.md) |
| Historical Snapshot | Retain previous value for reporting and replay | [historical-snapshot.md](historical-snapshot.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/repository.telos](../../../../../../../examples/ecom/src/repository.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/model.md](../../../../../../../docs/spec/lang/product/model.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: X03.
