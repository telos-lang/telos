# Current implementation state

## 1. Summary

The implementation is advanced but transitional. Telos now has intersection representations in semantic, local-proof, metadata, runtime-overlay, reflection, and executable layers. The dominant risk is no longer absence of the feature; it is **representation incompleteness and cross-layer semantic drift**.

The first current blocker is compile-time exhaustiveness for `LocalType::Intersection`. After that is repaired, the program must re-establish evidence for static evaluation and portable runtime behavior.

## 2. Public Universe surface

`packages/universe/src/type/type.telos` currently defines:

```telos
intrinsic type TypeForm<K: Kind>
intrinsic type AnyForm
type Type = TypeForm<Kind::Type>
intrinsic type SubtypeOf<B: Type>
intrinsic type TestOf<B: Type>

trait Narrow<B> {
  admits(_ value: Any) -> Bool = self.narrow(value).isSome
  narrow(_ value: Any) -> Option<B>
}

impl<K: Kind> TypeForm<K> {
  const native kind -> Kind
  const native shape -> TypeShape
  const native display -> String
  const native ==(_ other: AnyForm) -> Bool
  const native hash -> Int
  const native apply(***arguments: Any) -> Any
}

impl TypeForm<Kind::Type> {
  const native isSubtype(of other: Type) -> Bool
  const native isEquivalent(to other: Type) -> Bool
  const native |(_ other: Type) -> Type
  const native &(_ other: Type) -> Type
}
```

The file also records that compiler-derived `TestOf<B> |= Narrow<B>` witness synthesis is not implemented and therefore no blanket source impl is published.

## 3. Semantic canonical representation

### TypeData

`telos-semantic/src/types/store.rs` contains `TypeData::Intersection(Box<[TypeId]>)`.

`TypeStore::intersection` already owns representation-exact laws:

- flatten nested intersections;
- deduplicate exact canonical members;
- eliminate `Any`;
- collapse on `Never`;
- collapse zero/one-member results.

It deliberately does **not** decide hierarchy absorption or arbitrary disjointness.

That separation is appropriate: representation-only normalization is cheap and deterministic, while subtype absorption requires relation authority.

### Bounded semantic intersection

`telos-semantic/src/types/type_form_identity.rs::intersection_bounded`:

1. validates proper/closed operands;
2. applies representation-exact intersection formation;
3. performs bounded subtype checks in both directions;
4. absorbs a proven supertype;
5. preserves an explicit intersection when neither direction is proven;
6. propagates symbolic/blocked/dynamic/cancelled/budget/internal outcomes rather than inventing a conclusion.

This matches the conservative requirement in T0500–T0515.

### Equality and hash

The same file contains `equal_bounded` and `hash_bounded`.

Important observed properties:

- proper-type equality uses bounded mutual subtyping;
- nonproper/higher-kinded forms use structural semantic comparison;
- open forms can return symbolic rather than false;
- hashing memoizes by `TypeId`;
- unions/intersections are reduced to semantic antichains before hashing;
- member hashes are sorted/deduplicated before combination.

The remaining requirement is property-level proof that all equality paths imply hash agreement, including relocated/imported representations.

## 4. Local/rigid proof representation

`telos-semantic/src/types/rigid.rs` now contains:

```rust
LocalType::Union(Box<[LocalType<...>]>)
LocalType::Intersection(Box<[LocalType<...>]>)
```

Some generic traversals already handle both, for example free-rigid collection and GADT parameter occurrence.

However, C0 compilation proves the representation was not propagated through all proof/export/context consumers. This is the strongest immediate evidence of incomplete representation closure.

Union-site auditing additionally found union-specific logic in:

- `conformance_identity.rs`;
- `checker/context.rs`;
- `types/proof.rs`;
- `artifact/export/proof.rs`;
- `artifact/roots.rs`;
- `checker/coverage/domain.rs`;
- `checker/pattern.rs`;
- `checker/gadt_proof.rs`;
- `types/rigid.rs`.

Each site needs semantic classification rather than mechanical duplication.

## 5. Static operational IR

`telos-semantic/src/static_definition.rs::OperationalNode` distinguishes:

- `TypeForm(TypeId)`: kinded result;
- `TypeValue(TypeId)`: first-class descriptor value;
- `ReifyKindedResult(inner)`: explicit kinded-to-value adapter.

`telos-semantic/src/artifact/operational.rs` introduces an `ExpressionLane::{Value, Kinded}` and explicitly reifies kinded parameters when they become binary TypeForm operands.

This demonstrates that the implementation already recognizes the two lanes.

### Current asymmetry

There is no corresponding explicit value-to-kinded node.

Instead, `telos-semantic/src/static_eval/machine.rs` handles `StaticBinaryOp::TypeIntersection` specially:

```text
evaluate value operands
  -> eval_const_native_type_intersection
  -> StaticValueData::Type(...)
  -> if source_eval_lane == Kinded:
         write completed_kinded_result
     else:
         push value
```

That closes one narrow execution path but couples operation semantics to the surrounding source lane.

C1 must generalize this boundary so other TypeForm-valued operations and nested constructs do not each need operation-specific lane knowledge.

## 6. Runtime metadata and membership

Runtime support is substantial:

- `RuntimeOverlayTypeNode::Intersection`;
- `TypeNode::Intersection`;
- runtime relation traversal;
- environment materialization/substitution;
- descriptor planning/materialization;
- inspection;
- canonical identity relocation;
- runtime membership with conjunctive all-member semantics;
- runtime intersection construction/normalization.

`telos-core/src/typing/membership.rs::runtime_type_intersection` exists and has focused kernel coverage.

The remaining work is systematic consumer classification, not initial implementation.

## 7. Reflection

`packages/universe/src/type/shape.telos` exposes an intersection shape.

`telos-core/src/typing/descriptor_project.rs` already accepts `"Intersection"` and constructs an overlay intersection from projected members. Tests around this code exist.

C3 must verify the complete round-trip and authority/closedness policy rather than assuming the existence of one branch proves reflection completeness.

## 8. Semantic artifacts

Observed implementation includes:

- `TypeV1::Intersection { members }`;
- import/export conversion;
- type-root traversal;
- canonical validation;
- kind validation.

`telos-semantic/src/types/artifact.rs` already rejects:

- fewer than two / duplicate canonical members at one import boundary;
- nested intersection members;
- `Any` and `Never` within a multi-member canonical intersection;
- improper-kind intersection structure.

C3 still needs version compatibility, relocation, stable ordering/fingerprints, proof-local intersection wire support, and source-independent round trips.

## 9. Executable artifacts

Current executable progression includes:

- V24 / ABI14: runtime union;
- V25 / ABI15: subtype/equivalence runtime TypeOp;
- V26 / ABI16: TypeForm equality/hash;
- V27 / ABI17: runtime intersection.

`RuntimeTypeIntersection` has portable instruction encoding, prototype/image version guards, bytecode conversion, VM dispatch, and stack validation tests.

Contrary to older handoff state, a source-denied V27 integration test already exists in `telos-core/tests/core/modules/static_callable_artifact.rs`.

Both the V26 identity and V27 intersection integration tests require a fresh pass after C0 restores compilation.

## 10. Runtime membership and TestOf

The implementation already has broad `TestOf<B>` machinery, but current specs explicitly distinguish:

- semantic subtype evidence;
- runtime testability;
- reusable `Narrow<B>` trait evidence.

Do not collapse these.

C4 needs an explicit representation/admission matrix and must verify one-kernel agreement across surfaces.

## 11. Generated artifacts

`artifacts/universe.telosc` and `telos-native-surface/src/generated.rs` are currently modified in the shared dirty tree. They are not trustworthy as final release evidence until the semantic and executable schemas stabilize and final regeneration is performed.

## 12. Immediate conclusion

The correct immediate sequence is:

1. restore representation closure for `LocalType::Intersection`;
2. compile the relevant crates;
3. rerun the static intersection test;
4. rerun source-denied V26/V27 tests;
5. use the resulting failures—not stale handoff assumptions—to drive C1 onward.
