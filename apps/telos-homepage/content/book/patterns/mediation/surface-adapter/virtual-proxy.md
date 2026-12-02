# Virtual Proxy

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Delay acquisition of an expensive implementation until the first admitted operation.

## Design

Keep a typed surface and an explicit unrealized/realized/failed state. Resolve or construct the target once under a defined synchronization policy, then activate only if the target satisfies the surface. Decide whether failure is cached or retried.

## Demonstration contract

Constructing the proxy performs no acquisition; the first valid operation realizes it; subsequent operations follow the chosen reuse policy.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Lazy realization is an effect and does not preserve all timing semantics. It is different from Postponing, which maps a selected result into deferred behavior.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/transformers.md)
- [Repository reference](../../../../../../../packages/weave/src/intercept/transform.telos); locate `data Postponing` (line 74).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
