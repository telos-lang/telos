# Auditing Decorator

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Record a business action, its actor and outcome without treating operational tracing as a durable audit ledger.

## Design

Define a domain audit envelope containing actor, action, resource, decision, and a permitted correlation identifier. Record denial as well as successful execution under an explicit policy. An interceptor can capture the boundary; the ledger must have its own retention and durability contract.

## Demonstration contract

An admitted capture records success with the correct actor and resource. A denied or failed capture produces the appropriate audit outcome without logging credentials.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Audit must not silently change a successful action into an ambiguous retry. For atomic business/audit requirements use a transactional outbox or shared commit boundary.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Repository reference](../../../../../../../packages/weave/src/intercept/record.telos); locate `trait CallSink` (line 64).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
