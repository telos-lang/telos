# Unfolding Cursor

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Generate a traversal from an explicit state transition rather than a hidden mutable closure.

## Design

Store state S and a typed transition from S to an optional item/new-state pair. On Some, publish the new state and item; on None, move to sticky exhaustion. Decide whether the transition state is copied or owned.

### Cursor exhaustion is sticky

![Cursor exhaustion is sticky](diagrams/sticky-exhaustion.diagram.svg)

A finite cursor yields an element while available, and once exhausted returns None on every subsequent pull. The model does not define concurrent source mutation.

## Demonstration contract

Starting from 0, a transition yields 0, 1, 2 and then None without further transitions.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

Unfolding makes the state machine inspectable but does not prove purity or finiteness. Use take to bound consumption of potentially infinite sequences.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
