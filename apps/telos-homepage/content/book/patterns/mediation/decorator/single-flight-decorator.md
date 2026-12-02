# Single-Flight Decorator

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Coalesce concurrent equivalent reads so that one underlying computation satisfies multiple waiters.

## Design

Key a registry of in-flight computations by complete authorized request identity. The first waiter becomes the producer; others join its result contract. Remove the entry after completion, and define how waiter cancellation and producer failure interact.

## Demonstration contract

Two overlapping identical reads execute once and receive equivalent admitted results. Distinct authorization scopes do not coalesce.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

Single-flight is not memoization after completion. It requires concurrency, synchronization and cancellation primitives; no current generic implementation is asserted.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
