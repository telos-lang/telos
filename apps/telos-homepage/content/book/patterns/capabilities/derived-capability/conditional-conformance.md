# Conditional Conformance

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A generic pair is usable as a hash key only when both components have lawful hash evidence.

## Design

Constrain a conditional Hash conformance by both component witnesses, and combine hashes consistently with the pair's key-equivalence relation. Do not derive the witness from public equality alone.

### Conditional evidence derivation

![Conditional evidence derivation](diagrams/conditional-evidence-derivation.diagram.svg)

Illustrative conditional conformance law. Element evidence is necessary for a provider whose declared conformance depends on it; the rule must actually exist and cannot be inferred from a similar representation.

## Demonstration contract

Pairs of hashable components can enter Map; an unsupported component prevents the conditional conformance. Equivalent pair keys produce equal hashes.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A synthesized implementation must preserve canonical hash semantics; equal hash alone does not establish key equivalence.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Repository reference](../../../../../../../docs/spec/lang/traits/hashing.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
