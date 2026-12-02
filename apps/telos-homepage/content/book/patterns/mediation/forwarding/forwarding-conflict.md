# Forwarding Conflict

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Resolve competing delegates that offer the same selector before publishing a facade.

## Design

Compute the combined surface contracts and detect overlap. Choose an explicit local operation or disambiguating route that satisfies the resulting contract rather than relying on insertion order.

## Demonstration contract

Two incompatible forwarded entries produce the intended conflict diagnostic; an explicitly coherent resolution admits the selector.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

A conflict is a formation problem, not a runtime failover opportunity. Use a composite with a specified selection policy when runtime choice is intended.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/forwarding.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
