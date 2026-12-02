# Open Operation

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Extend behavior over a closed product/sum domain without changing its stored representation.

## Design

Place a new operation in an independent owner or implementation context and declare routes over existing exact variants. The set of domain cases remains closed; the set of external operations may grow.

## Demonstration contract

A new report operation consumes existing values without migrating their component layout; an unhandled admitted case is rejected or handled by a defined fallback.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Open operations do not make sums extensible. Use a trait or an interpreter when behavior is naturally owned by a domain contract.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/route-sets.md)
- [Related source or design material](../../../../../../../examples/ecom/src/dispatch_pricing.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
