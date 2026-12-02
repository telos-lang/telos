# Callable Mirror

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Inspect a provider's callable surface without assuming that every displayed operation can be invoked.

## Design

Reflect the viewer-relative surface, selectors and route signatures; inspect parameter lanes and result contracts. Distinguish selector identity, family acquisition and exact implementation identity.

### Reified Method metadata and binding

![Reified Method metadata and binding](diagrams/universe-method-reflection.diagram.svg)

Selected actual Method and BoundMethod declarations from Universe. Observational metadata belongs to the reified exact method, while binding produces a Function. The drawing does not invent additional invocation methods.

## Demonstration contract

Two overload selectors with different argument shapes remain separately observable; unavailable selectors are not synthesized from names.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Metadata observation does not imply executable authority. Use certified acquisition before activation.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/reflection/metadata.md)
- [Repository reference](../../../../../../../packages/weave/src/mirror/mirror.telos); locate `class Mirror` (line 16).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
