# Authority Delegation

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Constrain actual delegated executable authority, not just static views.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

### Owner, delegated surface and admission boundary

![Owner, delegated surface and admission boundary](diagrams/restricted-authority-boundaries.diagram.svg)

Illustrative separation of owner authority, a restricted read-only grant and a dynamic admission gate. A retained reference is not automatically confined by static typing; returned values may carry authority of their own.

## Visual overview

![Attenuated receiver authority](diagrams/capabilities-authority-delegation-overview.diagram.svg)

A restricted surface omits operations. A separate revocation gate rejects future calls without revoking the owner.

## Representative design

A previously granted service must stop admitting future operations after revocation.

Share one Revoker between the grant and Gate interceptor. Gate checks revocation before proceeding; retain the original target only in the trusted owner.

## Guarantees and trade-offs

A check-before-send gate does not guarantee cancellation of already admitted calls or confine a raw target leaked elsewhere. Prefer a restricted surface for permanent attenuation; combine with revocation for time-varying authority.

## Representative walkthrough

Read [Revocable Capability](revocable-capability.md) for the source-oriented design and expected demonstration. An invocation before revoke may proceed; after revoke a new invocation must fail without touching the target. This is not an execution receipt.

## Complete package-backed representative example

Grant.revocable separates proxy authority from ownership.

Read the [complete test module](../../../../../../../packages/weave/tests/src/capability_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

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

Expected assertions (not observed): Deposit succeeds at 4; revocation denies the next call, increments denied once, and the owner can still deposit to 5.

See [Revocable Capability](revocable-capability.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Protection Proxy | Generated read-only surface; omitted routes and downcasts rejected | [protection-proxy.md](protection-proxy.md) |
| Restricted Family | Restrict broad send fragment; omitted activations rejected | [restricted-family.md](restricted-family.md) |
| Revocable Capability | Shared gate; explicit failure and in-flight policy | [revocable-capability.md](revocable-capability.md) |
| Behavioral Membrane | Prevent authority leaks through results and callbacks | [behavioral-membrane.md](behavioral-membrane.md) |
| Interface as Authority Segregation | Different service roles receive independently confined capabilities | [interface-as-authority-segregation.md](interface-as-authority-segregation.md) |

## Source and verification notes

- Source seed: [docs/spec/lang/dispatch/capabilities.md](../../../../../../../docs/spec/lang/dispatch/capabilities.md). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/authority.md](../../../../../../../docs/spec/lang/dispatch/authority.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [capabilities/authority-and-delegation.md](../authority-and-delegation.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: CAP20, CAP21, CAP23, P06, B05.
