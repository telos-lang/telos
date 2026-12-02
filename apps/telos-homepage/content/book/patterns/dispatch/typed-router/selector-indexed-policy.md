# Selector-Indexed Policy

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Attach policies to exact operation selectors without merging different argument shapes.

## Design

Key the policy registry by selector identity and, where needed, admitted route/argument contract. RetryPolicy's SelectorPattern coverage is a concrete source example of choosing policy by selector.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/aspects_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("rewrite edits only packs of the registered type") || {
  let counter = Counter(clock: ManualClock(0), cost: Duration.milliseconds(1))
  let bump = Rewrite<Pack<Int>>(
    pattern: SelectorPattern.from(#double(_)),
    edit: |arguments| { Args.incremented(arguments) }
  )
  let svc = Weave.of(counter).with(bump).build
  Test.expectEqual(svc.double(4), 10, "double(5)")
  Test.expectEqual(svc.add(1, 2), 3, "unmatched selector untouched")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Rewrite selects #double(_) and Pack<Int>; double(4) returns 10, add(1,2) stays 3.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

One selector receives a retry policy and another does not; overloaded selectors with different labels or arity remain distinguishable.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A matching selector pattern is not evidence of result compatibility or authorization. Keep activation checking separate.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Repository reference](../../../../../../../packages/weave/src/intercept/retry.telos); locate `data RetryPolicy` (line 94).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
