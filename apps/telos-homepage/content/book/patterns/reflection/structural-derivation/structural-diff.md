# Structural Diff

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Compare observable snapshots without assuming access to every hidden state coordinate.

## Design

Inspector captures a depth-bounded, viewer-relative snapshot. SnapshotDiff compares paths and renders differences; choose which getters or data are admissible before inspection.

![Snapshot changes at named paths](diagrams/reflection-structural-derivation-overview.diagram.svg)

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/snapshot_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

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

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Equal snapshots have no delta; radius and area change, name does not.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: Changing a visible field yields a corresponding path delta; hidden or excluded fields are not inferred from absence.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A getter snapshot is not necessarily a canonical structural product decomposition. Getters may have effects, cycles or unstable values.

## Alternatives and trade-offs

Use explicit domain projections for stable schema and audit semantics.

## References

- [Normative owner](../../../../../../../docs/spec/lang/reflection/structural.md)
- [Full repository source](../../../../../../../packages/weave/src/mirror/snapshot.telos) — locate `class SnapshotDiff`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
