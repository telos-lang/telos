# Uniform Result Map

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Transform each selected result through one type-level mapping rather than erase the result to a common dynamic type.

## Design

The TransformSend examples include Catching, Timed, Postponing and Quieting. Each maps the selected result under a corresponding result constructor; maintain selector and argument coherence.

![Uniform result transformation](diagrams/mediation-surface-adapter-overview.diagram.svg)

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

Expected assertions (not observed): Attempted preserves successful value type: deposit Ok(5), overdraft Error.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A transformed operation exposes the mapped result contract, not the original result type with an unchecked wrapper.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A result mapping changes the surface and may change evaluation/failure timing. It is not an ordinary transparent interceptor.

## Alternatives and trade-offs

Use Intercept when the original result type must remain unchanged.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/transformers.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/transform.telos) — locate `impl<S> TransformSend<S, Same, Attempted>`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
