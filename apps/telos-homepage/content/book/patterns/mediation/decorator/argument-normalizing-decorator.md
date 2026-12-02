# Argument-Normalizing Decorator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Normalize admitted arguments before forwarding without changing the selected surface contract.

## Design

Use the selected invocation's typed argument projections and rebuild only an admitted argument pack. For example, normalize a customer search string while preserving its label, optionality and result contract. Revalidate selection if rewriting may change the applicable route.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/interception_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("proceed(with:) replaces the selected arm's arguments") || {
  let counter = Counter(clock: ManualClock(0), cost: Duration.milliseconds(1))
  let svc = Weave.of(counter).with(Bump()).build
  Test.expectEqual(svc.double(4), 10, "double(5) after the bump")
  Test.expectEqual(svc.add(1, 2), 3, "a two-argument pack is not a Pack<Int> and passes through")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Bump verifies Arm::Arguments before replay; double(4) returns 10 and add(1,2) stays 3.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A whitespace-normalized search reaches the target with the expected arguments. A change to arity, labels or types is rejected at the boundary.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Normalization may alter dispatch membership or business identity. Prefer normalization in a validated domain constructor if it must happen consistently everywhere.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Repository reference](../../../../../../../packages/weave/src/intercept/rewrite.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
