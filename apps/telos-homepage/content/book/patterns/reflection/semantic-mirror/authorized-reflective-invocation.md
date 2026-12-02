# Authorized Reflective Invocation

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Perform a reflective send without recovering capabilities hidden by the original boundary.

## Design

Require a viewer-authorized executable acquisition plus a checked admitted argument and result contract. Retain the original confined receiver; do not use reflection to reconstruct its raw delegate.

### Reified Method metadata and binding

![Reified Method metadata and binding](diagrams/universe-method-reflection.diagram.svg)

Selected actual Method and BoundMethod declarations from Universe. Observational metadata belongs to the reified exact method, while binding produces a Function. The drawing does not invent additional invocation methods.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/reflective_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("an exact invocation runs the reflected arm and never re-dispatches") || {
  let savings = SavingsAccounts(rate: 10)
  savings.open("a", balance: 200)
  Test.expectEqual(savings.interest("a"), 20, "the override")
  let base = MethodIndex.of(Accounts().class).named(Symbol("interest")).at(0)
  match Message<Selector, Pack<String>, Number>(for: Selector.parse("interest(_)").unwrap, with: Pack("a")) {
    Result::Ok(message) => {
      Test.expectEqual(base.invoke(message, on: savings), 0, "the base arm, run on a subclass receiver (MTH-EXACT-ENTRY)")
    }
    Result::Error(error) => Test.expect(false, error.message)
  }
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Live SavingsAccounts interest returns 20; exact base Method returns 0; no private access is granted.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

An admitted selector activates correctly; an omitted selector or incompatible result fails at acquisition or the checked boundary.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Reflection of a type or signature is not a grant to invoke it. Dynamic recovery must respect the same authority model as ordinary sends.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/reflection/metadata.md)
- [Repository reference](../../../../../../../docs/spec/lang/reflection/authority.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
