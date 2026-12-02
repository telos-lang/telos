# Revocable Capability

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

A previously granted service must stop admitting future operations after revocation.

## Design

Share one Revoker between the grant and Gate interceptor. Gate checks revocation before proceeding; retain the original target only in the trusted owner.

### Revocable capability state

![Revocable capability state](diagrams/revocable-grant.diagram.svg)

Revocation changes future admission for the delegated grant. The receiver's owner authority remains distinct, and in-flight behavior is outside this model.

### Owner, delegated surface and admission boundary

![Owner, delegated surface and admission boundary](diagrams/restricted-authority-boundaries.diagram.svg)

Illustrative separation of owner authority, a restricted read-only grant and a dynamic admission gate. A retained reference is not automatically confined by static typing; returned values may carry authority of their own.

## Complete package-backed demonstration

Grant.revocable separates proxy authority from ownership.

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/capability_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("a revoked proxy rejects every call and the target is unharmed") || {
  let accounts = Accounts()
  let grant = Grant.revocable(accounts)
  Test.expectEqual(grant.proxy.deposit("a", amount: 4), 4, "before revocation")
  grant.revoker.revoke
  let message = Test.expectRaises("after revocation", || { grant.proxy.deposit("a", amount: 1) })
  Test.expectContains(message, "revoked", "revocation message")
  Test.expectEqual(grant.revoker.denied, 1, "one denial")
  Test.expectEqual(accounts.deposit("a", amount: 1), 5, "the target itself is still reachable by its owner")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Deposit succeeds at 4; revocation denies the next call, increments denied once, and the owner can still deposit to 5.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: An invocation before revoke may proceed; after revoke a new invocation must fail without touching the target.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A check-before-send gate does not guarantee cancellation of already admitted calls or confine a raw target leaked elsewhere.

## Alternatives and trade-offs

Prefer a restricted surface for permanent attenuation; combine with revocation for time-varying authority.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/authority.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/gate.telos) — locate `class Revoker`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
