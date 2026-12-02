# Dependency Injection

**Status: substantive head draft; representative source unverified.**

## Central pattern

Make environmental dependencies explicit and substitutable.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Consumer-owned capability requirements](diagrams/architecture-dependency-injection-overview.diagram.svg)

Production and test adapters can satisfy one consumer-owned contract.

## Representative design

Supply the operations a workflow needs without coupling it to a concrete runtime service container.

Separate clock, ID generation, persistence and publication capabilities. Pass their evidence or typed callable operations to the shell; use deterministic providers for simulation.

## Guarantees and trade-offs

Injection does not prove that effects are equivalent or that a provider is authorized. Pass individual operations for small consumers; aggregate capabilities only when the environment is genuinely coherent.

## Representative walkthrough

Read [Capability Environment](capability-environment.md) for the source-oriented design and expected demonstration. A fixed clock and deterministic ID source make repeated tests predictable. Substituting a provider retains the admitted operation contract. This is not an execution receipt.

## Complete representative example

Inject a time-like dependency so tests can control otherwise variable input. deadline accepts a zero-argument callable. The injected closure determines now, not a global wall clock.

Source: [main.telos](examples/deterministic-environment/main.telos); see [Deterministic Environment](deterministic-environment.md).

```telos
fn deadline(_ ttl: Int, now: () -> Int) -> Int {
  now.call() + ttl
}

let fixed = || { 100 }
System.print(deadline(30, now: fixed))
```

Expected output (not observed):

```text
130
```

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Capability Environment | Clock, identifier source, writer, publisher | [capability-environment.md](capability-environment.md) |
| Behavior-Oriented Injection | Pass callable family instead of whole service | [behavior-oriented-injection.md](behavior-oriented-injection.md) |
| Deterministic Environment | Fixed clock and ID source for simulation | [deterministic-environment.md](deterministic-environment.md) |
| Replay Environment | Recorded decisions and effects; define fidelity | [replay-environment.md](replay-environment.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/simulation.telos](../../../../../../../examples/ecom/src/simulation.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/objects/traits.md](../../../../../../../docs/spec/lang/objects/traits.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: CAP26, CAP27.
