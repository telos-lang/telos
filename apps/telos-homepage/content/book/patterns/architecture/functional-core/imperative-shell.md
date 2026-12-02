# Imperative Shell

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Move business decisions into a function over explicit inputs, then execute external effects in an orchestration boundary.

## Design

The commerce checkout workflow models request, stock, rules and decisions as arguments. Return an explicit outcome and let the shell handle repository publication or actual payment calls.

## Implementation reading

Read the [source module](../../../../../../../examples/ecom/src/workflows.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

## Demonstration and verification obligations

Expected behavior to establish: Identical inputs and policy produce the same domain decision; effect failure is handled by the shell rather than changing the pure calculation silently.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A function is not automatically pure. Real provider calls, time, randomness and mutable aliases must be made explicit.

## Alternatives and trade-offs

Use a state-transition interpreter when requests themselves must be stored or replayed.

## References

- [Normative owner](../../../../../../../docs/spec/lang/objects/values.md)
- [Full repository source](../../../../../../../examples/ecom/src/workflows.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
