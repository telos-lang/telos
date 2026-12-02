# Law-Bearing Trait

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A consumer relies on an iterator never producing another item after exhaustion.

## Design

Specify the Iter operation contract plus the sticky-exhaustion law. Each cursor owns the terminal state; adapters must preserve it. Test repeated next calls after None and prove no additional upstream polling.

### WorkflowStep declaration anatomy

![WorkflowStep declaration anatomy](diagrams/workflow-step-declaration.diagram.svg)

Source-linked declaration anatomy from the commerce example. Select the associated type or behavior to inspect its actual declaration line.

## Demonstration contract

A cursor yields its finite elements, then None forever. An adversarial producer that returns Some after None must be contained by a lawful adapter.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A trait signature cannot express every temporal law. Law tests complement, rather than replace, type checking.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/objects/traits.md)
- [Repository reference](../../../../../../../packages/universe/src/iteration/iter.telos); locate `trait Iter` (line 13).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
