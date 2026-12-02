# Authority as evidence and executable access

**CAP18–CAP23 · Draft, source-backed and spec-level; examples unverified**

## Intent

Separate the knowledge that an operation exists, a trusted policy decision permitting an operation, and possession of an executable capability through which the operation can be performed.

## Indexed permission evidence

The commerce example uses a static permission classifier:

```telos
export const data PermissionKind {
  ApprovePurchase
  IssueRefund
  PostJournal
  ReadReports
}

export data Permission<P: PermissionKind> private(
  _ principal: EntityId<PrincipalKey>,
  _ scope: OrganizationScope,
)
```

A factory supplies the token only if the role admits the permission:

```telos
impl<P: PermissionKind> Permission<P> {
  Self.issue(_ principal: Principal) -> Option<Permission<P>> {
    if not permits(principal.role, permission: P) { return None }
    Some(Permission<P>(principal.id, principal.scope))
  }

  kind -> PermissionKind = P
}
```

The exact source is [authorization.telos](../../../../../../examples/ecom/src/authorization.telos). This is deliberately a simulated token, not a cryptographic credential. In particular, the Principal value is constructed from application data. A production boundary must establish that the principal and role came from trusted authentication and policy state; restricted token construction does not make arbitrary supplied role claims authentic.

The [permission mismatch fixture](../../../../../../examples/ecom/verification/negative/permission-mismatch.telos) passes an IssueRefund token to a purchase approval operation. The intended error is a static permission-kind mismatch. That does not test the dynamic organization scope, expiry, revocation or concurrent policy changes.

## Restrict actual executable authority

Suppose a reporting component needs lookup access to a repository. Passing a value under a narrower protocol type limits ordinary statically admitted calls but does not change the target's exact runtime surface.

The authoritative attenuation constructor instead promises a generated closed surface:

```telos
native Self.attenuate<S, T>(
  _ value: T
) -> S::Closed
  where S |= Protocol,
        T::Surface <: S::Requirements::Open
```

This is a specification excerpt from [capabilities.md](../../../../../../docs/spec/lang/dispatch/capabilities.md), not a runnable call site. Creation proves the required route contracts against the creator's viewer. The generated value has retained required routable entries and its own reserved root base; optional and open-tail operations are not copied. An omitted exact shape still admitted by a retained symbolic rest domain is not an omitted route.

## Compare authority mechanisms

| Design | What the consumer receives | What remains to establish |
|---|---|---|
| Typed permission | Evidence of a policy decision | Authenticity, scope, time and lifecycle |
| Open structural view | A static contract | Whether dynamic authority is confined |
| Attenuated object | Restricted generated runtime surface | Authority of retained behavior and returned values |
| Bound Family | Acquired executable behavior | Scope of the acquired selector fragment |
| Restricted Family | Narrower closed effective callable fragment | Retained route behavior and lifecycle |

An executable capability can return another privileged object. Authority is transitive through reachable values, not just the immediate selector list. Least authority requires reviewing results, callbacks, captures, errors and ambient effects as well as the initial surface.

## Revocation and amplification

Neither an immutable token nor an attenuated surface inherently expires. A revocable resource can use a shared policy gate checked at activation. The failure path must satisfy the operation's contract: use an admitted typed result, an appropriate exception contract, or a deliberately transformed surface. Decide what happens to in-flight operations; revocation cannot undo completed effects.

A trusted issuer may combine independent approvals to issue a stronger capability. It must establish scope equality, appropriate principals, freshness and policy, not merely combine two nominal types. This is a proposed application design pattern, not a builtin authorization system.

## Verification plan

- Validate retained operations, rejected omitted routes, and dynamic/reflection/downcast boundaries.
- Reject unauthorized construction and mismatched static permission indices.
- Test resource scope, expiry, policy changes, revocation and in-flight operations separately.
- Test authority conveyed through results and callbacks, including accidental target exposure.

References: [authority](../../../../../../docs/spec/lang/dispatch/authority.md), [attenuation](../../../../../../docs/spec/lang/dispatch/capabilities.md), [typed callables](../../../../../../docs/spec/lang/dispatch/typed-callables.md), [reflection authority](../../../../../../docs/spec/lang/reflection/authority.md).
