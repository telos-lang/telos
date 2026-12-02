# Capability foundations: contracts, evidence and composition

**CAP01–CAP04, CAP12 · Draft, source-backed; examples unverified**

## Intent

Describe the smallest cohesive semantic or behavioral requirement of a consumer, preserve the relationships among requirements, and choose nominal conformance or structural compatibility deliberately.

## A concrete capability

The commerce workflow source declares:

```telos
export trait WorkflowStep {
  type Input
  type Output
  run(_ input: Self::Input) -> Self::Output
}
```

This contract describes one executable relationship. It does not impose storage or ancestry. Two implementations can use different internal representations and different associated types.

A generic operation can use the contract directly:

```telos
export fn runStep<S>(_ step: S, input: S::Input) -> S::Output
  where S |= WorkflowStep {
  step.run(input)
}
```

The evidence for S |= WorkflowStep establishes the trait-owned Input and Output members. It is not merely a test for the existence of a method named run.

## Distinct semantic relationships

![Illustrative store with superclass, trait conformance and structural subtyping relations](../../visuals/gallery/semantic-relations.diagram.svg)

The illustrated declarations are hypothetical; the three relation kinds are not interchangeable.

## Choose nominal or structural requirements

The commerce pricing example uses a different kind of contract:

```telos
protocol QuoteService {
  price(_ offering: Offering, context: PricingContext) -> DispatchQuote
  ...
}
```

```telos
export fn requestQuote(_ service: QuoteService, offering: Offering,
  context: PricingContext) -> DispatchQuote {
  service.price(offering, context: context)
}
```

Here the consumer only needs a compatible surface. The open extension tail permits additional behavior. The protocol is structural, so a provider does not need a user-written QuoteService conformance.

| Property | Trait | Protocol |
|---|---|---|
| Identity | Nominal | Structural row |
| Compatibility | Explicit or derived conformance evidence | Subtyping |
| Associated obligations | Trait-owned members and witnesses | Callable surface contracts |
| Typical use | Algorithmic contract, laws, reusable defaults | Consumer-defined operations, service composition |
| Value type | Explicit any TraitRef where dispatchable | Protocol itself is a structural type |

Matching method signatures are not sufficient to infer a nominal contract. Two traits can own the same requirement and remain distinct. Conversely, adding a trait solely to express a consumer's surface can unnecessarily couple independent packages.

## Read constraint syntax precisely

| Syntax | Meaning |
|---|---|
| T |= Contract | Conformance evidence |
| T <: Surface | Subtyping |
| A == B | Canonical type equivalence |
| T: Type | Binder-domain classification |
| T |= First + Second | Conjunction of requirements on the same subject |
| <T as Contract>::Item | Trait-qualified member projection |

Associated types owned by different traits need not agree merely because their names match. Combine traits with equality constraints where the algorithm requires compatibility. The [typed pipeline](typed-pipelines.md) shows this explicitly.

## Semantic laws are not just signatures

Hashing, ordering, iteration and transaction behavior impose laws beyond their function signatures. A cursor returning None must remain exhausted under the Iter contract. A hash key must obey the canonical relation required by hash collections. Trait conformance establishes the admitted witness; lawfulness requires appropriate implementation and tests.

A generic capability with a broad contract should not be invented simply because a method can be implemented. Define a meaningful contract first, then define its conformance.

## Trade-offs

A capability should be cohesive, not mechanically reduced to one selector. A transactional operation may need several operations whose invariants are linked. A single callable is often simpler than a trait when the only requirement is an executable computation and no reusable semantic contract or associated relation is needed.

## Sources and evidence

Actual excerpts: [capability_workflow.telos](../../../../../../examples/ecom/src/capability_workflow.telos), [dispatch_pricing.telos](../../../../../../examples/ecom/src/dispatch_pricing.telos).
Specification: [traits](../../../../../../docs/spec/lang/objects/traits.md), [generic constraints](../../../../../../docs/spec/lang/typing/generic-constraints.md), [associated types](../../../../../../docs/spec/lang/typing/associated-types.md), [surfaces](../../../../../../docs/spec/lang/dispatch/surfaces.md).
Related: [derived capabilities](derived-capabilities.md), [capability philosophy](../../philosophy/capabilities-and-evidence.md).
