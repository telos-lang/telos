# Capabilities, evidence and authority

**PHI-05 · Foundational philosophy · Draft; examples unverified**

Capability-oriented development is an architectural discipline, not a replacement for the object model. It asks which operations a consumer needs, what contracts those operations obey, what relationships the compiler can establish, and what access a particular value actually confers.

## Five independent dimensions

| Dimension | Question | Telos mechanism |
|---|---|---|
| Semantic ability | What contract is satisfied? | Trait and conformance |
| Relational evidence | Which types must agree? | Associated types and constraints |
| Structural availability | What calls may this consumer perform? | Protocol and surface subtyping |
| Executable behavior | What operation can be passed? | Callable, Family, Method |
| Runtime authority | Which operations are actually delegated? | Attenuated capability, restricted Family, trusted issuer |

The categories overlap in application design but are not interchangeable. A trait declares a named contract, not a capability token. A protocol provides structural typing, not an authorization decision. A callable may have side effects, and the fact that an operation is type correct does not establish that a particular principal is allowed to invoke it.

![Three different semantic relationships](../visuals/gallery/semantic-relations.diagram.svg)

## Read the generic contract

A consumer of a workflow stage can declare the exact evidence it needs. This source excerpt comes from [capability_workflow.telos](../../../../../examples/ecom/src/capability_workflow.telos):

```telos
export fn runStep<S>(_ step: S, input: S::Input) -> S::Output
  where S |= WorkflowStep {
  step.run(input)
}
```

The caller supplies a stage with a conformance witness; the compiler can relate the accepted input to the returned output. The function need not know the stage's representation or inherit from a superclass. It also need not erase the input or output to Dynamic.

## The principle of minimum adequate abstraction

A direct function is appropriate for a fixed calculation. A callable is appropriate for an interchangeable computation. A trait becomes useful when a named law or a relationship among types matters. A protocol is useful when independently authored values can already supply compatible behavior. Runtime attenuation becomes necessary when exposing a restricted static interface does not sufficiently confine authority.

Avoid introducing a capability because a class happens to have a method with that name. Identify the consumers, the laws and relationships they require, and what alternative implementations would actually satisfy those contracts.

### Revocable capability state

![Revocable capability state](../patterns/capabilities/authority-delegation/diagrams/revocable-grant.diagram.svg)

Revocation changes future admission for the delegated grant. The receiver's owner authority remains distinct, and in-flight behavior is outside this model.

## Security boundary

A restricted generated surface excludes target routes not retained by its creation evidence. That says nothing about authority reachable through returned objects, captured global resources, native code, or the domain policy of the retained operation. Draw the full authority graph before calling a design least-authority.

The developer resource expands this philosophy through the [capability foundations](../patterns/capabilities/foundations.md), [typed pipelines](../patterns/capabilities/typed-pipelines.md), and [authority and delegation](../patterns/capabilities/authority-and-delegation.md).

Specification owners: [traits](../../../../../docs/spec/lang/objects/traits.md), [constraints](../../../../../docs/spec/lang/typing/generic-constraints.md), [surfaces](../../../../../docs/spec/lang/dispatch/surfaces.md), [attenuation](../../../../../docs/spec/lang/dispatch/capabilities.md).
