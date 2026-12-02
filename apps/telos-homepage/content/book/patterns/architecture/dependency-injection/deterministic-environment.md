# Deterministic Environment

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Inject a time-like dependency so tests can control otherwise variable input.

## Scenario

A fixed clock operation returns 100 and the workflow computes a deadline 30 units later.

## Design and breakdown

deadline accepts a zero-argument callable. The injected closure determines now, not a global wall clock.

## Complete source

File: [main.telos](examples/deterministic-environment/main.telos). Requires a compatible Universe.

```telos
fn deadline(_ ttl: Int, now: () -> Int) -> Int {
  now.call() + ttl
}

let fixed = || { 100 }
System.print(deadline(30, now: fixed))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/architecture/dependency-injection/examples/deterministic-environment/main.telos
```

Expected output (not observed):

```text
130
```

## Guarantees and obligations

A deterministic provider makes this one input reproducible; other effects and arithmetic still need explicit control.

## Alternatives and trade-offs

Use a richer Clock capability when time zones, monotonic time or multiple clock operations matter.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/objects/traits.md)
- [Related repository source](../../../../../../../examples/ecom/src/simulation.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
