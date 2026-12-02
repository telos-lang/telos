# Transformation Coherence

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Prevent a type map from collapsing distinct admitted routes into an ambiguous exposed route.

## Design

Analyze the transformed selector and route domains before exposing the adapter. If two original contracts map to an overlapping domain, require coherent selection and a compatible result; otherwise reject formation.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/transformers_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("the transformed surface keeps every selector of the source") || {
  let svc = Weave.of(Accounts()).transforming<Attempted>(Catching()).build
  match svc.balance("nobody") {
    Result::Ok(found) => Test.expectEqual(found, Option<Int>::None, "result wrapped, not unwrapped")
    Result::Error(_) => Test.expect(false, "balance never fails")
  }
  match svc.describe("a", verbose: false) {
    Result::Ok(text) => Test.expectEqual(text, "a: 0", "overload survives the rekey")
    Result::Error(_) => Test.expect(false, "describe never fails")
  }
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Attempted preserves Option nesting and overloads: balance Ok(None), labeled describe Ok(a: 0).

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

Mapping two disjoint routes onto one indistinguishable input without a coherent resolution is rejected. An injective or explicitly resolved map remains usable.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

Type-level transformations must preserve more than individual signatures: they must preserve the route-set contract as a whole.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/transformers.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
