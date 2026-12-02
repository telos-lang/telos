# Checked Result Boundary

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Prevent a dynamic or foreign result from entering a precise domain without a certified check.

## Design

Treat the result as untrusted representation, then apply the required membership/shape check or validated conversion. Only the successful checked path may expose the refined value.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/transformers_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("catching turns raised errors into results on a new surface") || {
  let svc = Weave.of(Accounts()).transforming<Attempted>(Catching()).build
  match svc.deposit("a", amount: 5) {
    Result::Ok(balance) => Test.expectEqual(balance, 5, "success is Ok")
    Result::Error(error) => Test.expect(false, "deposit must not fail: \(error.message)")
  }
  match svc.withdraw("a", amount: 50) {
    Result::Ok(_) => Test.expect(false, "overdraft must fail")
    Result::Error(error) => Test.expectContains(error.message, "below 50", "failure is data")
  }
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Catching normalizes raised errors: deposit Ok(5), overdraft Error.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A compatible returned value enters the typed consumer; an incompatible value yields the specified boundary failure rather than an unchecked cast.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A successful membership test does not prove business invariants or external authenticity. Use validated construction for those obligations.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/diagnostic/README.md)
- [Repository reference](../../../../../../../packages/weave/src/dispatch/reflective.telos); locate `class Send` (line 21).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
