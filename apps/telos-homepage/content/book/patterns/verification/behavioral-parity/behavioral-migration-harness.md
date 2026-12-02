# Behavioral Migration Harness

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Replace a behavioral implementation while detecting surface incompatibilities and changed observable behavior.

## Design

First compare the old required surface with the new candidate under a consistent viewer; then replay curated calls and run domain laws. Classify differences in admitted inputs, results, failures, effects and authority separately.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/tape_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("replaying on a different implementation reports exactly where it differs") || {
  let tape = Tape()
  let svc = Weave.of(Accounts()).with(Recording(tape)).build
  svc.open("a", balance: 200)
  svc.interest("a")
  svc.deposit("a", amount: 1)
  let divergences = Replay.against(tape, SavingsAccounts(rate: 10))
  Test.expectEqual(divergences.size, 1, "only interest differs")
  Test.expectContains("\(divergences.at(0))", "interest", "and it is named")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Replay against SavingsAccounts yields one divergence named interest; not universal equivalence.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A compatible candidate retains required coverage and matches recorded outcomes; a removed selector or changed result is reported as a distinct regression.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Surface compatibility is not semantic equivalence and historical recordings are incomplete. Retain negative tests and newly introduced boundary cases.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Repository reference](../../../../../../../packages/weave/src/mirror/surface_compat.telos); locate `class SurfaceCompat` (line 71).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
