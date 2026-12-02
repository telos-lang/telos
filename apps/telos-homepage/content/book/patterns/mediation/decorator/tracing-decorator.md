# Tracing Decorator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Correlate nested operation activations with the surrounding call tree.

## Design

Tracer maintains depth and sequence and uses an injected clock. A shared tracer across layers represents nested calls; ensure each successful enter has a corresponding leave on both exit paths.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/interception_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("nested intercepted calls form one call tree") || {
  let tracer = Tracer(ManualClock(0))
  let accounts = Accounts()
  accounts.open("a", balance: 1)
  let ledger = Weave.of(accounts).with(Tracing(tracer)).build
  let teller = Weave.of(Teller(ledger)).with(Tracing(tracer)).build
  Test.expectEqual(teller.payday("a", amount: 4), 5, "payday result")
  Test.expectEqual(tracer.count, 3, "payday, deposit, balance")
  Test.expectEqual(tracer.maxDepth, 2, "calls through the ledger nest under payday")
  let depths = List<Int>()
  for record in tracer.records {
    depths.append(record.depth)
  }
  Test.expectEqual(depths.join(","), "0,1,1", "pre-order depths")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Shared Tracer joins teller and ledger calls; payday returns 5, depths 0,1,1, maximum depth 2.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: Nested calls get increasing depth and ordered sequence; a failure does not corrupt subsequent depth.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A shared mutable tracer needs an explicit concurrency model. It is not distributed tracing or automatic sensitive-data redaction.

## Alternatives and trade-offs

Use a flat recorder for a simple sequence, or explicit propagated correlation context across asynchronous boundaries.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/tracing.telos) — locate `class Tracer`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
