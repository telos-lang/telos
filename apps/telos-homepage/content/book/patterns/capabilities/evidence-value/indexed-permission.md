# Indexed Permission

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Make the class of permission explicit in the static domain of an evidence value.

## Scenario

A buyer may obtain Approve but cannot obtain Refund from the policy factory.

## Design and breakdown

Permission<P> is indexed by a const sum classifier. issue tests the simulated policy and privately constructs the witness. approve accepts only its own classifier.

## Complete source

File: [main.telos](examples/indexed-permission/main.telos). Requires a compatible Universe.

```telos
const data Kind {
  Approve
  Refund
}

data Permission<P: Kind> private(_ principal: Int)

impl<P: Kind> Permission<P> {
  Self.issue(_ principal: Int, buyer: Bool) -> Option<Permission<P>> {
    if not buyer or not (P === Kind::Approve) { return None }
    Some(Permission<P>(principal))
  }
}

fn approve(_ permission: Permission<Kind::Approve>) -> Int = permission.principal

match Permission<Kind::Approve>.issue(7, buyer: true) {
  Some(permission) => System.print(approve(permission))
  None => System.print("denied")
}
match Permission<Kind::Refund>.issue(7, buyer: true) {
  Some(_) => System.print("unexpected")
  None => System.print("denied")
}
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/capabilities/evidence-value/examples/indexed-permission/main.telos
```

Expected output (not observed):

```text
7
denied
```

## Negative fixture

A Refund witness cannot satisfy the Approve permission parameter. File: [reject.telos](examples/indexed-permission/reject.telos).

```telos compile_fail
const data Kind {
  Approve
  Refund
}

data Permission<P: Kind> private(_ principal: Int)

impl<P: Kind> Permission<P> {
  Self.issue(_ principal: Int, buyer: Bool) -> Option<Permission<P>> {
    if not buyer or not (P === Kind::Approve) { return None }
    Some(Permission<P>(principal))
  }
}

fn approve(_ permission: Permission<Kind::Approve>) -> Int = permission.principal

fn reject(_ permission: Permission<Kind::Refund>) -> Int {
  approve(permission)
}
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/capabilities/evidence-value/examples/indexed-permission/reject.telos
```

The intended semantic diagnostic remains to be verified independently of parse and bootstrap success.

## Guarantees and obligations

This is an in-process token, not cryptographic authorization; real principals, resource scope, freshness and revocation need additional checks.

## Alternatives and trade-offs

Use a runtime role check when a single boundary handles all authorization; use typed evidence when permissions flow across internal operations.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/product/construction.md)
- [Related repository source](../../../../../../../examples/ecom/src/authorization.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
