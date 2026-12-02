# Selective Delegation

**Status: specification-level design draft; implementation demonstration pending.**

## Intent and scenario

Expose a selected portion of an implementation without duplicating its behavior.

## Design

Choose a finite set of selector contracts and specify their destination. A local override or competing forwarding entry must be resolved by the authoritative forwarding rules; forwarding creates no new ancestry.

## Design status

This is a specification-level design. No source-facing API or complete implementation is asserted. A dedicated positive and negative example must be authored after the language surface is established.

## Demonstration and verification obligations

Expected behavior to establish: Calls to retained selectors reach the intended target. A selector omitted from the advertised surface is unavailable through that surface.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Forwarding is not automatically authority confinement; results, dynamic sends and reflection must respect the delegated boundary.

## Alternatives and trade-offs

Use an explicit wrapper when behavior needs adaptation instead of direct forwarding.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/forwarding.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
