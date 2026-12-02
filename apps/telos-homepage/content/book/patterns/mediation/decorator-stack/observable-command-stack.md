# Observable Command Stack

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Correlate an interpreted command with timing and replay observations without conflating observations with business facts.

## Design

Place tracing around a command interpreter; record selected command inputs and domain outcomes under a deliberate replay policy. Avoid capturing opaque capabilities as replayable data. Define how interpreter failures become observations.

![Nested interceptor order](diagrams/mediation-decorator-stack-overview.diagram.svg)

### Interceptor entry and return order

![Interceptor entry and return order](diagrams/interceptor-round-trip.diagram.svg)

Illustrative nested call with one proceed per layer. Entry travels from outer to inner; successful return unwinds the stack in reverse. Policies may alter this behavior.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/interception_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("the last layer added runs first") || {
  let trail = List<String>()
  let svc = Weave.of(Accounts())
    .with(Tag("a", trail))
    .with(Tag("b", trail))
    .with(Tag("c", trail))
    .build
  svc.open("x", balance: 1)
  Test.expectEqual(trail.join(" "), "c> b> a> <a <b <c", "stacking order")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Tags compose inside-out: c> b> a> <a <b <c. This checks order, not a production logging policy.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A command yields its usual response plus a trace and a reproducible observation; replay against an equivalent candidate finds no differences for the captured cases.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Observations are not an event-sourced domain ledger. Replay does not automatically recreate time or external effects.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/proxies.md)
- [Repository reference](../../../../../../../packages/weave/src/testing/tape.telos); locate `data Recording` (line 56).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
