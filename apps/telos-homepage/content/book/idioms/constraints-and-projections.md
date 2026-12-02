# Reading and writing generic constraints

**IDM-06 · Draft, spec-level; examples unverified**

A generic declaration is checked under the propositions it states. Write each proposition to express the actual relationship an implementation uses.

| Requirement | Idiom |
|---|---|
| A has a semantic conformance | A |= Trait |
| A is structurally or nominally a subtype of B | A <: B |
| Two types must be canonically equal | A == B |
| Parameter is a compile-time integer value | N: Int |
| Parameter is a unary type constructor | F: Type -> Type |
| Select a trait-owned associated type | <A as Trait>::Item |

The syntax is not interchangeable: an ordinary runtime equality test is not a generic type-equality proposition, and a structural protocol's membership is not a user-defined nominal conformance.

## Keep the contract next to the abstraction

The commerce Pipeline declares bounds at formation because an incompatible pair is not a meaningful Pipeline under its intended model. The same evidence appears on the generic inherent implementation that uses those members. See [typed pipelines](../patterns/capabilities/typed-pipelines.md).

A generic container that merely stores a value may instead introduce extra bounds only on behavior that needs them. The distinction is whether the constraint is required for the abstraction's existence or for a particular operation.

![Associated-type pipeline](../patterns/capabilities/typed-pipeline/diagrams/associated-stage-composition.diagram.svg)

## Project associated types carefully

Use an unqualified projection only when the intended owning member is established unambiguously. Use the trait-qualified form when comparing members belonging to distinct trait contracts. Do not assume that two associated members named Item are identical; their owning declarations and conformance evidence matter.

A bare trait is a conformance requirement, not a proper type. Use an explicit existential any TraitRef where the trait is dispatchable and erasure is appropriate, or retain a generic parameter when type relationships must remain accessible.

### Union and intersection in the subtype order

![Union and intersection in the subtype order](../patterns/structural/structural-projection/diagrams/union-intersection-lattice.diagram.svg)

Selected algebraic relations for incomparable proper types A and B, with distinct displayed nodes. Union is their least upper bound, intersection their greatest lower bound. For some concrete choices nodes coincide; this is not the full type lattice.

## Review checklist

Can the compiler derive every required operation from the written bounds? Is each equality required, or would a different relationship express the intended contract? Are unnecessary constraints limiting valid providers? Are associated projections tied to the correct evidence? Is dynamic checking being confused with static evidence?

References: [generic constraints](../../../../../docs/spec/lang/typing/generic-constraints.md), [associated types](../../../../../docs/spec/lang/typing/associated-types.md), [traits](../../../../../docs/spec/lang/objects/traits.md).
