# Secure Audited Stack

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Compose authorization and auditing so denied operations are visible but sensitive work cannot bypass admission.

## Design

Wrap the logical boundary with a minimized audit observer; inside it perform authorization before cache access and target activation. Keep raw target references out of callers' reach. Record denied outcomes without storing secret arguments.

### Interceptor entry and return order

![Interceptor entry and return order](diagrams/interceptor-round-trip.diagram.svg)

Illustrative nested call with one proceed per layer. Entry travels from outer to inner; successful return unwinds the stack in reverse. Policies may alter this behavior.

## Demonstration contract

An authorized operation is observed and proceeds; a revoked or denied operation is observed but never reaches the target or cache result.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Audit failure and authorization failure have distinct policies. The order of wrappers defines observable semantics; do not infer confinement merely from stack composition.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/proxies.md)
- [Repository reference](../../../../../../../packages/weave/src/intercept/weaver.telos); locate `class Weaver` (line 22).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
