# Structural Snapshot Test

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Compare a provider's authorized observable state before and after an operation.

## Design

Use the Inspector snapshot with an explicit viewer, depth and exclusion policy; compare snapshots through SnapshotDiff. Select stable observables and do not rely on hidden slots or incidental formatting.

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

Expected assertions (not observed): Equal circles have no delta; changed radius and area are reported independently of identity.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

Changing one intended visible coordinate yields the expected field delta; unchanged or excluded coordinates produce no unexpected difference.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Getter observations can have effects or nondeterministic values. Snapshot equality is not automatically semantic equality; keep assertions domain-specific.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Repository reference](../../../../../../../packages/weave/src/mirror/snapshot.telos); locate `class Inspector` (line 40).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
