# Collection Builder

**Status: substantive head draft; representative source unverified.**

## Central pattern

Construct persistent values through capability-guided accumulation.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

### Persistent update and shared storage

![Persistent update and shared storage](diagrams/persistent-storage-sharing.diagram.svg)

Illustrative persistent tree update: a new root and changed branch coexist with the old version, while an unchanged leaf can be shared. This is a storage design illustration, not a claim about exact Map allocation or current implementation layout.

## Visual overview

![Persistent update preserves previous state](diagrams/collections-collection-builder-overview.diagram.svg)

Persistent update preserves the previous mapping, not deep immutability of referenced elements.

## Representative design

Construct a revised collection while retaining the prior value for readers.

Use the current persistent collection surface, not List.append, which mutates. Map is a Value; inspect the native update operations and verify old/new observations.

## Guarantees and trade-offs

Persistence of collection structure is not deep immutability of arbitrary element references. Avoid promising constant-time changes or zero allocations. Use a mutable builder for a local batch, then freeze where the actual API supports it.

## Representative walkthrough

Read [Persistent Update](persistent-update.md) for the source-oriented design and expected demonstration. A change to one key produces a new mapping; the old mapping continues to return the previous value. This is not an execution receipt.

### Bounded and frozen storage contracts

![Bounded and frozen storage contracts](diagrams/universe-dense-storage-contract.diagram.svg)

Actual internal storage declarations. BoundedStorage owns mutable capacity and initialized elements; FrozenStorage exposes the stable read surface. Freeze copies initialized values without a deep freeze of payloads, according to the source documentation.

## Complete representative example

Update a mapping without changing the previously observed value. Map.setting returns a Map<K,V> rather than mutating its receiver. Read both values through get.

Source: [main.telos](examples/persistent-update/main.telos); see [Persistent Update](persistent-update.md).

```telos
let original = Map<String, Int>().setting(1, for: "x")
let revised = original.setting(2, for: "x")
System.print(original.get("x").unwrap)
System.print(revised.get("x").unwrap)
```

Expected output (not observed):

```text
1
2
```

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Typed Collector | Collect requires matching Item | [typed-collector.md](typed-collector.md) |
| Local Mutation and Freeze | Build mutable state then freeze; aliases and shallow guarantee | [local-mutation-freeze.md](local-mutation-freeze.md) |
| Persistent Update | Map/List updated values with prior snapshot preserved | [persistent-update.md](persistent-update.md) |
| Hash Index | Require canonical Hash where keyed semantics need it | [hash-index.md](hash-index.md) |

## Source and verification notes

- Source seed: [packages/universe](../../../../../../../packages/universe). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/traits/collection-capabilities.md](../../../../../../../docs/spec/lang/traits/collection-capabilities.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: I04, I05.
