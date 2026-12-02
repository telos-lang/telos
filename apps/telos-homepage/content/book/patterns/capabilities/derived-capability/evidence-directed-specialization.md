# Evidence-Directed Specialization

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Remove duplicate keys while using a faster index when lawful Hash evidence is available.

## Design

Specify one equality relation first. Select a hash-backed implementation only when its canonical equivalence agrees with the algorithm's contract; otherwise use a linear scan. The static evidence branch must actually refine the needed constraint.

### Conditional evidence derivation

![Conditional evidence derivation](diagrams/conditional-evidence-derivation.diagram.svg)

Illustrative conditional conformance law. Element evidence is necessary for a provider whose declared conformance depends on it; the rule must actually exist and cannot be inferred from a similar representation.

## Demonstration contract

Both implementations retain the same first representatives and order on equivalent inputs; test collisions as well as duplicates.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Hash specialization may change semantics if public == and Hash key equivalence differ. Do not optimize by silently switching relations.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Repository reference](../../../../../../../docs/spec/lang/traits/hashing.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
