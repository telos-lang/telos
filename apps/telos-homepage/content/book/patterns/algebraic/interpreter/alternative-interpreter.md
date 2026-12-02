# Alternative Interpreter

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A single checkout command algebra should support an in-memory simulation and an externally backed production interpreter.

## Design

Keep the command's indexed response contract stable; implement separate interpreters over explicit dependencies. A simulator returns deterministic state transitions; a production interpreter performs persistence/payment only behind its admitted effect boundary.

## Demonstration contract

Equivalent fixtures produce equivalent domain responses under a declared policy; production I/O failure must remain representable rather than be hidden by simulation success.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Interpreters share description, not necessarily effect semantics. Do not assume replay can reproduce nondeterministic external outcomes.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Repository reference](../../../../../../../examples/ecom/src/commands.telos); locate `export data SimulationCommand` (line 51).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
