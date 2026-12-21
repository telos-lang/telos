# Portable Tuple runtime recipes and constants

**Status:** Draft normative portability specification.
**Depends on:** 04-unit-nullary-tuple-identity.md, 11-direct-native-tuple-members.md, 14-runtime-tuple-physical-representations.md, 19-static-tuple-backing-and-views.md, 21-complete-tuple-type-reflection-shape.md, 24-runtime-tuple-type-representation-and-recipes.md, 25-tuple-lookup-and-slice-shape-calculus.md, 26-portable-tuple-semantic-type-graphs.md, 27-portable-checked-tuple-evidence.md, 28-portable-static-tuple-values-and-residuals.md.
**Owns:** Portable executable recipes for Tuple type/value reconstruction, result adaptation, layout linkage and executable attribute materialization. Runtime type semantics remain owned by 24; validation of instruction use by 30.

## Purpose

A runtime type recipe describes a type under an authenticated environment. A constant recipe describes a finite value. A physical layout describes a construction strategy. A native result recipe establishes a callable result contract. These products must agree where linked, but none substitutes for another.

Portable execution must reproduce the checked semantics without provider source or the producer's VM, overlay or local type store. Do not encode raw runtime object pointers, process-local type handles or unverified native binding indices.

## Current production schema and G1 foundation

| Source | Existing portable families |
| --- | --- |
| telos-compiler-artifact/src/executable/semantic.rs | PortableTypeRecipeV1, PortableTupleTypeElementV1, PortableTupleRemainderV1, PortableRuntimeTypeRecipeV1, PortableAnonymousProductKindV1, PortableAnonymousProductV1, PortableSurfaceTermV1 |
| telos-compiler-artifact/src/executable/constant.rs | ConstantRecipeV1::Unit, EmptyPack, Tuple, Pack |
| telos-compiler-artifact/src/attribute.rs | PortableMaterializationDescriptorV1, PortableStaticDescriptorV1, PortableDeferredStructuralKindV1, executable attribute recipe roots |
| telos-core/src/artifact/validate.rs | Package/executable authority admission |
| telos-core/src/artifact/semantic_materialize.rs | Runtime type reconstruction |
| telos-core/src/typing/context.rs | Registry-aware checked runtime Tuple formation |

PortableTypeRecipeV1 has tag 3 Tuple (positional), 5 Pack, 9 TupleLabeled, 21 OpenTuple; tags 16–18 are private kinded lane terms, not proper Pack types. PortableAnonymousProductKindV1 has tag 0 Tuple and tag 2 Pack, both with positional_len and labels. ConstantRecipeV1 tag 18 already supports positional values, labels and labeled_values; tag 20 duplicates that layout as Pack and tag 3 denotes EmptyPack.

G1e introduced executable schema V39 OpenTuple recipes. G1f added independently versioned ATTRIBUTES V2 and shared validate_tuple_type_recipes; the logs report reflected component relocation and source-denied ordered membership. Retain that established wire machinery. This specification extends it to all proper Tuple recipe consumers and checked result linkage; it does not propose reimplementing G1.

## Canonical type recipe family

The logical proper shape is the 26 model parameterized by recipe references:

~~~rust
struct TupleTypeRecipe {
    fixed: Vec<TupleTypeElementRecipe>,
    positional_remainder: TupleRemainderRecipe,
    labeled_remainder: TupleRemainderRecipe,
}
struct TupleTypeElementRecipe {
    label: Option<CanonicalSymbolEncoding>,
    payload: RecipeId,
}
enum TupleRemainderRecipe { Closed, Unconstrained, Typed(RecipeId) }
~~~

Reuse existing compact closed Tuple, TupleLabeled and OpenTuple variants if their combined canonical writer policy is unambiguous. The existence of distinct compact tags is not a distinct semantic type. Closed empty emits canonical Unit using the supported Unit type authority. Typed Never tails normalize closed at canonical formation; required Never remains. Preserve Unconstrained versus Typed(Any) and ordered fixed labels.

A recipe referencing a canonical digest must resolve to a validated type under the receiving metadata registry. A parameter recipe identifies its declaration/callable/implementation owner plus parameter index and validated environment. A symbolic lane recipe is not proper until the checked bridge establishes a proper Tuple. No runtime recipe claims a resolved shape when the relevant substitution is missing.

## Validation and instantiation

Validate all recipe pools and roots used by executable constants, callable signatures, structural surfaces, native results, data/product layouts, type tests and attributes. Root visitation includes embedded attribute materialization and nested static arguments. Do not validate only the main executable pool and assume auxiliary pools are safe.

Local checks establish indices, bounds, graph constraints, ordered labels, exact Symbol encoding and tail legality. Contextual checks establish owner identity, parameter scope, argument kinds, proper payload type and semantic canonicality. A typed tail referring to a bound type may normalize to Closed after substitution; a wire-literal bottom tail in a canonical open record must follow schema rejection rules. Distinguish canonical encoded shape from canonical instantiated shape.

Relocate all referenced IDs into the receiving registry/overlay; instantiate with the authenticated generic environment using checked canonical formation (24). Validate actual instantiated child types, not only the declared node tag. Cache only against the complete relevant recipe, environment and authority; no global result keyed by recipe index alone.

Runtime carrier type observation describes visible shape. Do not recover it from hidden backing or label-sorted lookup indices. No recipe creates a new proper Pack identity after cutover (31).

## Value constants and layout linkage

The finite constant value schema may reuse ConstantRecipeV1::Tuple:

~~~rust
struct TupleConstant {
    positionals: Vec<ConstantId>,
    labels: Vec<CanonicalSymbolEncoding>,
    labeled_values: Vec<ConstantId>,
}
~~~

The recipe must encode the visible ordered value and preserve relevant exact typed identity. Unit is the sole nullary value. Constants can be dense even when originally represented by an immutable view, provided visible typed identity and observations are preserved (28). No raw metadata pointer, live argument window, virtual scalar plan or mutable builder is a portable constant.

Validate child reference closure, count/label equality, uniqueness, checked cardinalities and allowed dependency cycles under the existing constant pool rules. Validate typed value reconstruction against the associated canonical type contract where one exists. A correct-looking shape with an incompatible child type is insufficient.

A PortableAnonymousProductV1 layout describes finite storage, not the type's unbounded admission domain. Validate positional count, ordered labels, total count, logical/physical mapping, component representation and linked exact type recipe. A broad open checked type may admit a finite constructed value, but must not be used as if it specified the value's exact concrete layout. Keep exact value type and checked admission type distinct. The layout must not flatten nested Tuple boundaries (16).

Construction or materialization of a constant may choose any qualified carrier with equivalent semantics. Representation-specific allocation decisions remain in the runtime/optimizer rather than the constant wire identity.

## Specialized native results

For canonical explicit Tuple operations, 11/25 require the actual result to satisfy the specialized checked type. A compatible broad native declaration is not a proof that a specialized result can be reified correctly.

~~~rust
struct TupleResultRecipe {
    site: CheckedLookupSiteRef,
    route: StableCallableRef,
    environment: PortableTypeEnvironment,
    receiver: RuntimeTypeRecipeRef,
    result: RuntimeTypeRecipeRef,
    adaptation: ResultAdaptation,
}
enum ResultAdaptation {
    DirectCertified,
    ConstructOption { payload: RuntimeTypeRecipeRef },
    CertifiedAdapter { contract: StableContractRef },
}
~~~

These names are illustrative. Prefer the existing runtime type recipe, call-site specialization and native anchor mechanisms. A separate result record is needed only where they cannot express the relation. The recipe is tied to 27's authenticated operation and key, not arbitrary native signature text.

For a known safe lookup with payload J, the checked result is Option<J>. For a recognized common union route, J is the canonical joined payload from 25; do not build an unrelated Union<Option<A>, Option<B>> contract or treat those types as interchangeable. None also requires the correct instantiated result authority, including Option<Never>. A Some value must contain an admissible payload and have the appropriate reified variant/result identity even through Any and subsequent runtime type tests. Preserve nested Option boundaries.

The implementation may construct the correct Option directly or use a certified adaptation with equivalent observable semantics. It cannot relabel a broadly instantiated incompatible Option or waive membership checks based solely on nominal constructor spelling. For raising operations, preserve the declared error behavior; no Option wrapping or error erasure. For safe impossible operations, evaluate required receiver/key effects before returning None.

Validate selected route, native contract/ABI revision, key and generic environment, canonical payload/result linkage, variant owner and exact result recipe. The same native recipe reused at a different site must be independently applicable there. Physical optimization (including direct reads or constant None) must satisfy the identical checked result contract.

## Structural surface and attribute materialization

PortableSurfaceTermV1 currently has proper Tuple and Pack terms with independent tails; PortableSurfaceStaticValueV1 has separate value cases. Proper surface types use the canonical shape and contextual recipe authority above, and static argument values use 28. Preserve surface viewer/access and recursive binder authority; do not reduce structural surface tests to ordinary nominal membership if their existing contracts differ.

PortableMaterializationDescriptorV1 and PortableStaticDescriptorV1 in attribute.rs must migrate all proper Pack cases to lane-capable Tuple or explicit incompatible-version rejection. DeferredStructuralKindV1 cannot retain a separate observable Pack classifier after cutover. Preserve deferred materialization dependencies and typed result authority; do not eagerly reify arbitrary metadata merely to serialize a descriptor.

Attribute pool versions, canonical recipe ID remapping and root traversal are independent of the main executable schema. G1f's ATTRIBUTES V2 handling is a precedent: all publication paths agree on directory and payload versions, and shared recipe validation applies to both pools. Any later schema change must audit both ordinary and inventory publication paths (31).

## Qualification obligations

| Case | Required evidence |
| --- | --- |
| Closed/mixed/open recipes | Same canonical shape, label order and both tails in a fresh VM |
| Generic instantiation | Owner/index and kind validation; Any/Never substitution; nested scope |
| Type/value separation | Open type never authorizes a false finite layout |
| Constants | Unit, nested/labeled values, visible view compaction, exact Symbol identity |
| Native results | Some, None, Option<Never>, nested and union payloads; runtime membership through Any |
| Forged recipe | Wrong route, key, owner, payload, result, layout, child type or invalid index rejected |
| Auxiliary pools | Attribute and surface roots relocated and independently validated |
| Capacity | Checked counts, offsets and recipe/table bounds |
| Compatibility | V39/ATTRIBUTES V2 retained where appropriate; future variants require declared schema support |

Run the real source-to-executable export and independently validated fresh-VM installation; codec-only success cannot certify actual native result construction. Source-free G1 recipe qualification is a subset of these obligations. Preserve separate evidence for canonical type, runtime value, checked result and physical allocation.
