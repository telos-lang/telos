# Derived Capability

**Status: substantive design head; standalone representative implementation pending.**

## Central pattern

Derive, promote or specialize capabilities under justified evidence.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

### Conditional evidence derivation

![Conditional evidence derivation](diagrams/conditional-evidence-derivation.diagram.svg)

Illustrative conditional conformance law. Element evidence is necessary for a provider whose declared conformance depends on it; the rule must actually exist and cannot be inferred from a similar representation.

## Visual overview

![Conditional derivation](diagrams/capabilities-derived-capability-overview.diagram.svg)

Missing prerequisite evidence does not establish derived conformance.

## Representative design

An algorithm consumes an iterable while the caller holds a cursor.

Keep Iter.Item and Iterate.Cursor/Item related by explicit equality. An adapter that returns the same cursor is single-pass; a genuine source allocates or creates independent cursor state on each request.

## Guarantees and trade-offs

Conformance does not imply replayability. Never promise fresh independent traversal for a cursor that returns itself. Use an explicit factory-backed source when callers must traverse repeatedly.

## Representative walkthrough

Read [Blanket Adaptation](blanket-adaptation.md) for the source-oriented design and expected demonstration. For a fresh source, two cursors begin at the first item independently. For a self-returning cursor, a second traversal may see exhaustion. This is not an execution receipt.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Conditional Conformance | Generic pair hash only when component laws permit | [conditional-conformance.md](conditional-conformance.md) |
| Blanket Adaptation | Iter implies Iterate; sticky exhaustion | [blanket-adaptation.md](blanket-adaptation.md) |
| Representation Promotion | Finite sequential source buffered into seekable source | [representation-promotion.md](representation-promotion.md) |
| Evidence-Directed Specialization | Hash dedup vs linear; compare semantics and cost | [evidence-directed-specialization.md](evidence-directed-specialization.md) |

## Source and verification notes

- Source seed: [packages/universe](../../../../../../../packages/universe). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/traits/iteration.md](../../../../../../../docs/spec/lang/traits/iteration.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [capabilities/derived-capabilities.md](../derived-capabilities.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: CAP08, CAP09, CAP10, CAP11.
