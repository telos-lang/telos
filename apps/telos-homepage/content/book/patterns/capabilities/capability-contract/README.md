# Capability Contract

**Status: substantive head draft; representative source unverified.**

## Central pattern

Define a cohesive law-bearing semantic ability.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

### WorkflowStep declaration anatomy

![WorkflowStep declaration anatomy](diagrams/workflow-step-declaration.diagram.svg)

Source-linked declaration anatomy from the commerce example. Select the associated type or behavior to inspect its actual declaration line.

## Visual overview

![Capability contract and obligations](diagrams/capabilities-capability-contract-overview.diagram.svg)

Conformance and associated members are distinct from behavioral laws that need independent evidence.

## Representative design

Constrain a consumer to the smallest capability required by its task.

Readable and Writable are independent traits. report requires evidence only for Readable; the provider supplies its conformance.

### Complete miniature

From [the representative recipe](capability-segregation.md) and its [source](examples/capability-segregation/main.telos).

```telos
trait Readable {
  read -> Int
}
trait Writable {
  write(_ value: Int) -> Unit
}

data Snapshot(_ balance: Int)

impl Readable for Snapshot {
  read -> Int = balance
}

fn report<T>(_ source: T) -> Int where T |= Readable {
  source.read
}

System.print(report(Snapshot(42)))
```

Expected behavior:

```text
42
```

### Design forces and selection

Trait evidence admits operations; it does not prove authorization or prevent the original provider from exposing other operations. Use an authority-confined surface when omitted operations must be inaccessible, not merely absent from a generic bound.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Capability Segregation | Separate reading and writing; consumer requires only reading | [capability-segregation.md](capability-segregation.md) |
| Law-Bearing Trait | Hash/key coherence or sticky iterator exhaustion | [law-bearing-trait.md](law-bearing-trait.md) |
| Capability Taxonomy | Numeric Mul/RMul distinct from ordering | [capability-taxonomy.md](capability-taxonomy.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/capability_workflow.telos](../../../../../../../examples/ecom/src/capability_workflow.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/objects/traits.md](../../../../../../../docs/spec/lang/objects/traits.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [capabilities/foundations.md](../foundations.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: CAP01, CAP03, CAP04.
