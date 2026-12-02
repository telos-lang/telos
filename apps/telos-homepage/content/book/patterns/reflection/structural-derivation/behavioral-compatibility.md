# Behavioral Compatibility

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Assess whether a replacement service continues to admit the previously promised operation surface.

## Design

Compare selector coverage, parameter admission and result guarantees under the same viewer. Include rest and labeled lanes; preserve direction of compatibility rather than checking equality of printed signatures.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/compat_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("a narrowed result is covered and a widened one is not") || {
  let narrowed = SurfaceCompat.between(
    TypeDescriptor.reflect<Accounts>(),
    TypeDescriptor.reflect<SavingsAccounts>(),
    viewer: Viewer.library
  )
  Test.expect(narrowed.isCompatible, "interest -> Int covers interest -> Number: \(narrowed.render)")
  let widened = SurfaceCompat.between(
    TypeDescriptor.reflect<SavingsAccounts>(),
    TypeDescriptor.reflect<Accounts>(),
    viewer: Viewer.library
  )
  Test.expect(not widened.isCompatible, "interest -> Number does not cover interest -> Int")
  Test.expectContains(widened.render, "interest", "the widened selector is named")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): SurfaceCompat: Int covers Number; reverse is incompatible and names interest.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A replacement covering every required call with compatible results passes; removing a required route or narrowing a required parameter domain produces an issue.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Surface compatibility does not establish behavioral equivalence or security. Follow it with semantic parity and authority tests.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/reflection/structural.md)
- [Repository reference](../../../../../../../packages/weave/src/mirror/surface_compat.telos); locate `class SurfaceCompat` (line 71).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
