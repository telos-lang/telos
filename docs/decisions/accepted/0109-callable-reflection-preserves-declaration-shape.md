# TDR-0109 — Callable reflection preserves declaration shape

- Ratified: 2026-11-13
- Status: Accepted
- Amends: [Runtime Typing Reflection](../../spec/lang/reflection/runtime-typing.md) §2–3
- Depends on: [TDR-0100](./0100-const-is-the-static-call-contract.md), [TDR-0108](./0108-type-descriptor-is-the-public-runtime-reification.md)
- Related: [Callable reflection](../../specs/callables/reflection.md), [ratified reflection design](../../spec/lang/reflection/runtime-typing.md), [typed methods](../../work/history/buildwork/ratified/methods.md)

## Context

The current `TypeDescriptor` source represents a callable with a
`CallableSignature` containing generic binders, a parameter-descriptor pack, a result
descriptor, and the declaration's `isConst` fact. The normative runtime-reflection
specification still described an older selector-bearing `CallableSignature` shape with
`CallableParameter` records. That older shape did not preserve the distinctions needed by
rest declarations and assigned setter values, and a rest declaration may accept several
exact selectors.

Leaving both shapes public would give route reflection and method reflection two competing
ways to describe one callable. The exact selector already belongs to a route or method
handle, while parameter/rest structure and generic binders belong to the callable
signature.

## Decision

The canonical source-owned callable signature is:

```telos
intrinsic data CallableSignature(
  generics: PositionalPack<GenericParameterDescriptor>,
  parameters: PositionalPack<ParameterDescriptor>,
  result: TypeDescriptor,
  isConst: Bool,
)

intrinsic data ParameterDescriptor {
  Positional(_ type: TypeDescriptor)
  Labeled(_ label: Symbol, _ type: TypeDescriptor)
  Rest(_ kind: RestKind, _ contract: RestContractDescriptor)
  Assigned(_ type: TypeDescriptor)
}
```

`RestKind` distinguishes positional, labeled, and complete rest parameters.
`RestContractDescriptor` distinguishes unconstrained, element, and lane contracts.
Generic parameters remain canonical descriptors with their kind, variance, and
normalized bounds. `isConst` is the declared static-call fact from TDR-0100; it is not a
general effect model. `Method#isConst` is a projection of this same retained declaration
fact.

`CallableSignature` does not contain a selector. Exact selector identity is carried by the
route, call key, or method handle. Declaration reflection retains declared generic binders
and parameter/rest shape. A route's instantiated signature substitutes descriptor types,
while the route retains the concrete exact selector separately.

`CallableDeclarationSignature` and its `CallableParameter` record are retired as legacy
reflection products. `ParameterDescriptor` is the canonical parameter representation.
`FieldSignature` remains source-owned and contains a `TypeDescriptor`.

## Consequences

- Method and route reflection share one source-owned signature product.
- Rest declarations preserve positional/labeled/complete collection mode and their element
  or lane contract without reconstructing these facts from selector text.
- Setter value types remain distinguishable through `Assigned`.
- Generic reflection preserves canonical binder information; alpha-renaming does not alter
  signature identity.
- `TypeDescriptor.Callable` and route descriptors consume this same signature shape.
- Reification must not return a legacy native `TypingPayload::Descriptor` under the
  source-owned `CallableSignature` type or replace unavailable facts with `Any`/`Dynamic`.
- This decision does not add callable subtyping rules or alter const evaluation behavior.

## Rejected alternatives

### Keep a selector-bearing signature as the canonical form

Rejected. A rest declaration can serve multiple exact selectors, and selector identity is
already carried by route metadata. The older parameter form also failed to preserve all
rest-contract and assigned-value distinctions.

### Keep `CallableDeclarationSignature` as a parallel runtime signature

Rejected. Two public signature authorities would drift in generic substitution, rest
handling, or constness. Tooling that needs a selector can compose it with the canonical
signature at the route or method-handle boundary.
