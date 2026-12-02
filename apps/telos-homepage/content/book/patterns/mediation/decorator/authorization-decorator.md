# Authorization Decorator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Reject an unauthorized invocation before performing its underlying effect.

## Design

Place a policy gate before proceed. The policy needs the caller, resource scope, selector and any necessary admitted argument projections; return a domain denial or raise an appropriate admitted failure rather than fabricate an arbitrary Arm::Result.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/interception_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("a handler can veto one selector and pass the rest") || {
  let svc = Weave.of(Accounts()).with(Veto(Selector.parse("transfer(from,to,amount)").unwrap)).build
  svc.open("a", balance: 5)
  svc.open("b", balance: 0)
  let message = Test.expectRaises("transfer is vetoed", || {
    svc.transfer(from: "a", to: "b", amount: 1)
  })
  Test.expectContains(message, "vetoed transfer(from,to,amount)", "veto message")
  Test.expectEqual(svc.deposit("a", amount: 1), 6, "other selectors pass")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Veto rejects transfer, deposit returns 6; selector denial is not a full identity policy.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

An allowed request proceeds once; a denied request never reaches the target, including on a cache hit.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A generic interceptor cannot manufacture every possible result type. Use a domain wrapper or explicit transformed failure surface when denial belongs to the result algebra.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Repository reference](../../../../../../../packages/weave/src/intercept/gate.telos); locate `data Gate` (line 47).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
