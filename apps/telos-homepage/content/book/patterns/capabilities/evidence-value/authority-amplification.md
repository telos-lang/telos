# Authority Amplification

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A high-value refund requires two independent approvals before a stronger capability may be issued.

## Design

Place issuance behind a trusted factory. Accept two scoped witnesses, compare resource identity, check distinct principals and freshness, and issue a narrower refund capability only when every condition holds.

## Demonstration contract

Two valid distinct approvals for the same refund produce the grant; duplicated principal, wrong resource or expired evidence must fail.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Type distinctions can encode permission classes but cannot prove runtime independence or trust. Audit the factory and keep raw authority private.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/construction.md)
- [Related source or design material](../../../../../../../examples/ecom/src/authorization.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
