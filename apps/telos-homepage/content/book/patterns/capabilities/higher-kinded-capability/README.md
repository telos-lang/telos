# Higher-Kinded Capability

**Status: substantive design head; standalone representative implementation pending.**

## Central pattern

Preserve a generic representation family through computation.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Constructor abstraction versus associated types](diagrams/capabilities-higher-kinded-capability-overview.diagram.svg)

Illustrative design alternatives, not an existing general Mapping API.

## Representative design

Map a value inside a type constructor without committing the consumer to List or Option.

A Mapping contract would abstract a type constructor F and a typed transformation from F<A> to F<B>. Specify the kind and application rules first; an implementation must define how it obtains the element and reconstructs F.

## Guarantees and trade-offs

Kinds and type functions govern formation, not functor laws, evaluation order or effect semantics. No existing general Mapping API is asserted. Use a concrete map operation or associated Item/Output when constructor polymorphism is unnecessary.

## Representative walkthrough

Read [Representation Mapping](representation-mapping.md) for the source-oriented design and expected demonstration. Mapping identity over a representation preserves its observable value; composition agrees with mapping composed functions. This is not an execution receipt.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Representation Mapping | F<A> to F<B>; proposed Mapping contract | [representation-mapping.md](representation-mapping.md) |
| Fixed-Parameter Constructor | Bind Result error parameter through a type function | [fixed-parameter-constructor.md](fixed-parameter-constructor.md) |

## Source and verification notes

- Source seed: [docs/spec/lang/typing/type-level-domains.md](../../../../../../../docs/spec/lang/typing/type-level-domains.md). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/typing/type-level-domains.md](../../../../../../../docs/spec/lang/typing/type-level-domains.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: CAP29.
