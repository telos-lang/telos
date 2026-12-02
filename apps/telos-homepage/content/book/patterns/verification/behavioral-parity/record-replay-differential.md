# Record–Replay Differential

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Compare a candidate implementation against previously observed calls under a declared equivalence relation.

## Design

Recording stores Take values in Tape; Replay.against reports Divergence values for a candidate. Capture inputs and expected outcomes under a deliberate observation policy.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/tape_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("a recording replays identically on a fresh instance") || {
  let tape = Tape()
  let svc = Weave.of(Accounts()).with(Recording(tape)).build
  svc.open("a", balance: 200)
  svc.deposit("a", amount: 50)
  svc.balance("a")
  svc.describe("a", verbose: false)
  Test.expectRaises("recorded failure", || { svc.withdraw("a", amount: 9999) })
  Test.expectEqual(tape.size, 5, "five takes")
  let divergences = Replay.against(tape, Accounts())
  Test.expectEqual(divergences.size, 0, "same implementation, same history")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Five takes including failure, zero divergences on fresh Accounts.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: An equivalent candidate yields no divergences on the recorded cases; a changed result or failure yields a divergence.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Replay is only as complete as the tape and cannot reproduce unrecorded time, concurrency or side effects. Use sanitized inputs.

## Alternatives and trade-offs

Use direct law tests for invariants independent of a historical implementation.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Full repository source](../../../../../../../packages/weave/src/testing/tape.telos) — locate `class Replay`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
