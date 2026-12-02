# Pipeline

## 1. Canonical semantic path

```text
source syntax
  |
  v
checker / type formation
  |
  +--> TypeData -------------------------+
  |                                     |
  |     subtype / identity / normalize   |
  |                                     v
  +--> LocalType / proof constraints --> proof/conformance/GADT/coverage
  |
  +--> checked static body
  |       |
  |       v
  |    OperationalNode
  |       |
  |       +--> static evaluator
  |       +--> semantic operational artifact
  |
  +--> semantic artifact TypeV1
  |       |
  |       +--> import / relocation
  |
  +--> runtime metadata TypeNode
          |
          +--> RuntimeOverlayTypeNode
          |       |
          |       +--> relation
          |       +--> membership
          |       +--> descriptor materialization/projection
          |
          +--> executable lowering
                  |
                  +--> Bytecode
                  +--> PortableInstructionV1
                  +--> VM
```

No downstream layer owns alternate type semantics.

## 2. Static representation model

Observed current state:

```text
OperationalNode::TypeForm(T)
    => evaluator kinded-result register

OperationalNode::TypeValue(T)
    => first-class StaticValueData::Type(T)

OperationalNode::ReifyKindedResult(inner)
    Kinded<T> -> Value<TypeForm<K>>
```

Current intersection execution then performs an implicit inverse:

```text
Binary(TypeIntersection)
  -> Value<Type>
  -> if source_eval_lane == Kinded
       completed_kinded_result = T
```

### Target C1 model

The operational program must encode the result-domain transition explicitly.

Conceptually:

```text
Kinded<K> --reify--> Value<TypeForm<K>>
Value<TypeForm<K>> --denote/consume--> Kinded<K>
Kinded<K> --residualize--> Residual<K>
```

The exact implementation may be:

- a new `OperationalNode` adapter;
- typed nodes/results carrying result domains;
- a general evaluator continuation.

Acceptance criterion: `TypeIntersection` contains no unique knowledge of the surrounding source result lane.

## 3. Semantic normalization ownership

### Raw canonical structure

`TypeStore::intersection` is appropriate for representation-exact laws:

- flatten;
- exact duplicate removal;
- `Any`;
- `Never`;
- zero/one-member collapse.

### Relation-aware semantic canonicalization

`type_form_identity::intersection_bounded` and semantic antichain formation own subtype-dependent absorption.

This split should remain unless a deliberate canonical-normalizer abstraction supersedes it.

## 4. Proof/local representation

`LocalType` represents type structure containing scoped rigid variables. It cannot simply convert every intersection to a canonical `TypeId` because members may contain local rigids.

Required operations therefore include local structural recursion for:

- export/import;
- free-rigid collection;
- alpha equivalence;
- substitution/rewrite;
- proof-term conversion;
- root registration;
- conformance identity;
- GADT operations.

Where an operation is order-insensitive, deterministic local canonicalization must not depend on rigid source names.

## 5. Runtime formation

Runtime intersection formation should:

1. verify operands are admissible proper Type values;
2. flatten runtime overlay/base intersection representations;
3. remove exact duplicates;
4. apply Any/Never;
5. apply semantic absorption only through the bounded relation authority available in that runtime world;
6. intern/reuse canonical overlay forms where applicable;
7. reify/materialize descriptors lazily.

## 6. Reflection

```text
semantic/runtime type ref
    |
    v
DescriptorPlan::Intersection
    |
    v
TypeDescriptor.Intersection(members)
    |
    | validated reverse projection
    v
RuntimeOverlayTypeNode::Intersection
```

Reverse projection is an authority boundary. C3 must define whether noncanonical input is rejected or normalized.

## 7. Artifact boundaries

### Semantic

```text
TypeData::Intersection
    -> TypeV1::Intersection
    -> validated relocated TypeData::Intersection
```

Proof-local intersection terms must follow the corresponding proof wire representation and root traversal.

### Executable

```text
compiler-owned TypeForm.&
    -> Bytecode::RuntimeTypeIntersection
    -> PortableInstructionV1::RuntimeTypeIntersection
    -> V27 / ABI17 validation
    -> VM runtime_type_intersection
```

Compiler authority is established before this pipeline begins.

## 8. Membership

```text
target type value
  |
  +--> static admission/testability proof
  |
  +--> TestOf<B> carrier
  |
  v
canonical membership kernel
  |
  +--> is / is not
  +--> TestOf.admits
  +--> TestOf.narrow
  +--> type-pattern matching
  +--> handler selection
  +--> reflective matches
```

For an intersection, unresolved runtime constituents are conjunctive and each must be testable.
