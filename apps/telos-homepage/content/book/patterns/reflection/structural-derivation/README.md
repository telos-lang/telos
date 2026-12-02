# Structural Derivation

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Derive useful metadata and comparisons from admitted structure.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Snapshot changes at named paths](diagrams/reflection-structural-derivation-overview.diagram.svg)

Expected snapshot changes from the Weave example, not a passing execution receipt.

## Representative design

Compare observable snapshots without assuming access to every hidden state coordinate.

Inspector captures a depth-bounded, viewer-relative snapshot. SnapshotDiff compares paths and renders differences; choose which getters or data are admissible before inspection.

## Guarantees and trade-offs

A getter snapshot is not necessarily a canonical structural product decomposition. Getters may have effects, cycles or unstable values. Use explicit domain projections for stable schema and audit semantics.

## Representative walkthrough

Read [Structural Diff](structural-diff.md) for the source-oriented design and expected demonstration. Changing a visible field yields a corresponding path delta; hidden or excluded fields are not inferred from absence. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/snapshot_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("snapshot diffs name exactly the paths that changed") || {
  let inspector = Inspector.standard(depth: 2)
  let before = inspector.snapshot(Circle(radius: 2))
  let same = inspector.snapshot(Circle(radius: 2))
  let after = inspector.snapshot(Circle(radius: 3))
  Test.expectEqual(SnapshotDiff.between(before, same).size, 0, "equal state, no delta")
  let deltas = SnapshotDiff.between(before, after)
  let paths = List<String>()
  for delta in deltas {
    paths.append(delta.path)
  }
  Test.expect(paths.contains(".radius"), "radius changed")
  Test.expect(paths.contains(".area"), "area changed")
  Test.expect(not paths.contains(".name"), "name did not change")
}
```

Expected assertions (not observed): Equal snapshots have no delta; radius and area change, name does not.

See [Structural Diff](structural-diff.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Schema Derivation | Product and sum schema; hidden components policy | [schema-derivation.md](schema-derivation.md) |
| Structural Diff | Compare authorized snapshots | [structural-diff.md](structural-diff.md) |
| Behavioral Compatibility | Compare route contracts across versions | [behavioral-compatibility.md](behavioral-compatibility.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/schema.telos](../../../../../../../examples/ecom/src/schema.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/reflection/structural.md](../../../../../../../docs/spec/lang/reflection/structural.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: R03, R04.
