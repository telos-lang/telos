# Portable static Tuple values and residuals

**Status:** Draft normative portability specification.
**Depends on:** 03-variadic-binders-as-tuple-values.md, 04-unit-nullary-tuple-identity.md, 19-static-tuple-backing-and-views.md, 20-static-tuple-evaluation-and-slicing.md, 26-portable-tuple-semantic-type-graphs.md, 27-portable-checked-tuple-evidence.md.
**Owns:** Static graph encoding, representation closure, typed identity and portable residual products, including static attribute/surface values.

## Purpose

Portable static values represent semantic static values, not VM object identity. A static Tuple has finite visible contents; a residual construction is an unfinished semantic computation. They are distinct products. Static evaluator semantics, budgets and failure behavior remain owned by 20; backing/equality rules remain owned by 19.

## Existing static graph

telos-compiler-artifact/src/semantic/static_value.rs currently encodes StaticValueV1::Tuple (tag 9) and Pack (tag 14) separately, with tuples: Vec<Vec<ArtifactStaticValueId>>, pack_backings: Vec<StaticPackBackingV1> and packs: Vec<StaticPackSliceV1>. The encoder emits STATIC_VALUE_GRAPH_SCHEMA_V3 at the inspected baseline.

The existing Pack backing contains positionals, labels and labeled_values; slices carry backing, positional_start/len and labeled_start/len. This is useful machinery to transfer to Tuple, not a second static identity to preserve. Preserve existing value graph topological validation and bounded decoding. Static graph validation alone does not establish semantic type/declaration compatibility, which the receiving importer must check.

## Canonical static value encoding

~~~rust
struct TupleBacking {
    positionals: Vec<StaticValueId>,
    labels: Vec<StaticSymbolId>,
    labeled_values: Vec<StaticValueId>,
}
struct TupleView {
    backing: TupleBackingId,
    positional_start: u32,
    positional_len: u32,
    labeled_start: u32,
    labeled_len: u32,
}
~~~

New canonical output has one proper static Tuple family and canonical Unit. An implementation may use an equivalent compact positional encoding, a canonical dense backing or shared root/view records. It may not create a proper Pack value to express labels, a view or expansion. A view references an ultimate immutable backing, not a chain of unvalidated intermediate views.

The logical visible value is the concatenation of selected positional entries and selected labeled entries in their respective order. Preserve labels as exact canonical Symbols (26). Check matching label/value counts, unique labels in backing, valid child references, checked start+len arithmetic, bounds, no cycles forbidden by the existing static store, and canonical empty handling. No start+len wrapping or hidden-label access.

Zero visible arity normalizes to Unit, including views of nonempty backing. A full view may reuse the root. Singleton values retain Tuple identity. The serialized graph cannot use an incompatible underlying result type to justify a visible value.

## Typed identity versus language equality

Preserve the canonical typed static identity specified in 19, including type evidence for children where identity requires it. Two static values that compare equal at language level need not be interchangeable as static arguments or type-level products. Do not deduplicate by ordinary ==, printed value, process-local IDs or admission equivalence alone.

Canonical semantic fingerprint depends on visible ordered lane contents, exact labels and relevant typed static identity, not backing ID, hidden contents or view offset. A byte fingerprint of the representation may differ. Empty normalization occurs before semantic fingerprinting. Retain existing semantic distinctions for nested data, variants, Type/static terms and bound-family identities; do not flatten a nested Tuple value into its parent.

## Semantic closure and representation closure

A view of B,C over backing A,B,C,D has two dependency sets:

| Dependency | Meaning |
| --- | --- |
| Semantic | B,C and their labels/types/visible value dependencies |
| Representation | Backing record and all references necessary to decode it safely |

If the encoder preserves the root, include and validate its complete representation closure, even for hidden children. Hidden invalid references cannot be excused because the view does not observe them. If the encoder compacts to visible children, it may omit hidden dependencies only after proving equivalent visible typed identity and retaining all required semantic authority. A hidden child change need not invalidate visible semantic identity; it may invalidate a backing encoding or its acquisition dependency.

Graph traversal for relocation and for semantic fingerprinting must distinguish these roles. Deduplicate backing nodes where appropriate; do not expose hidden children in reflection/equality/hash. Repeated views should not mandate duplicated full root serialization; compacting is permitted, not required.

## Import and relocation

Validate local graph structure, value/tag compatibility, graph table bounds, canonical Symbols, range constraints, references and resource limits before trusted construction. Resolve all semantic type, declaration, variant, callable and static owner references in the receiving context (26). Reconstruct using the canonical static store, not raw IDs from the producer. Verify visible shape/type compatibility with the owning static checked product and canonical value contract.

Existing static graph interning and frozen-prefix mechanisms should be reused; no separate global static Tuple store. Failed import cannot publish a malformed root, static argument, attribute or residual as trusted. A representation-only compaction may change byte digest and table identity, but not canonical static semantic identity. See 31 for commit boundaries.

## Residual computations

A fully resolved static Tuple backing is not an encoding for partially evaluated construction. When residualization is permitted by 20, encode a source-ordered checked construction plan or a semantically equivalent residual form. Preserve lexical/static dependencies, contribution mode, key reservation state, payload/expansion terms, already established values, outstanding operations and the result contract.

~~~rust
enum StaticTupleProduct {
    Value(StaticValueRef),
    Residual {
        construction: CheckedConstructionRef,
        lexical_environment: PortableStaticEnvironment,
        continuation: PortableResidualState,
        result: TypeRef,
    },
}
~~~

This is an abstract product, not a promise that every live interpreter continuation is portable. Export only residual states supported by the existing residual algebra and authenticated environment. Do not serialize stack pointers, host closures, arbitrary mutable evaluator state, pending unvalidated effects or private builder objects. When a state cannot be reconstructed without replaying completed effects or changing evaluation order, it is not portable; mark the product unavailable/recompute under legitimate authority or reject.

A lane-separated residual may be used after ordering-sensitive computation, label reservation and expansion dependencies are resolved, as specified in 20. Before that point, it is insufficient. For example, a duplicate dynamic/computed label must fail at its prescribed reservation boundary before the later payload executes; a residual loader cannot evaluate payloads first and reconstruct labels afterward.

Resume only under the correct lexical/static substitution and checked construction authority (27). Recheck dependent classifications as required. Preserve failed required static demand, cancellation and exhaustion as non-success; no broad static value or Unit substitute. A genuinely residualizable runtime dependency is not a failed required computation.

## Attribute and structural surface inventory

| Production file | Families requiring coordinated migration |
| --- | --- |
| telos-compiler-artifact/src/attribute.rs | PortableAttributeStaticValueV1 (Tuple/Pack), PortableStaticDescriptorV1, PortableMaterializationDescriptorV1, PortableDeferredStructuralKindV1 |
| telos-compiler-artifact/src/executable/semantic.rs | PortableSurfaceStaticValueV1 (Tuple/Pack), PortableSurfaceStaticArgumentV1, PortableSurfaceTermV1 (Tuple/Pack type terms) |
| telos-compiler-artifact/src/semantic/operational.rs | Operational Tuple terms; inspect every static residual producer/consumer |
| telos-compiler-artifact/src/module_world.rs | LiteralV1::Tuple; audit representable module literals rather than assume all static values use the same graph |

Attribute static arguments and surface static arguments must preserve exact visible typed identity and lane topology. Any embedded type term uses 26, executable materialization descriptor uses 29, and schema admission uses 31. Migrating only StaticValueGraphV1 is insufficient. Do not reinterpret existential pack coercion or private lane/static terms as proper Tuple values merely because their names contain Pack.

G1f already reports ATTRIBUTES V2 support for OpenTuple type recipes, including reflected data-component relocation. This does not migrate proper static Pack arguments or descriptors; those remain this tranche's obligation. Existing unrelated unsupported declared-rest products remain unsupported unless separately specified.

## Compatibility and failure boundary

Legacy positional Tuple values may be decoded if canonical identity and dependent authority can be preserved. Legacy Pack backings/slices may be reused as storage only after the explicit 31 compatibility policy establishes a valid semantic translation; a Pack value's equality, type identity and empty behavior may differ from Tuple. A mechanically valid backing is not sufficient migration evidence. Invalid or incompatible graphs reject/rebuild; do not publish an approximation.

## Qualification obligations

- Round trip mixed/labeled/static nested values and slices, Unit, full views, shared backings and compacted views in independent stores.
- Compare canonical typed static identity separately from language equality; preserve exact symbol encodings and nested type values.
- Mutate counts, ranges (including overflow), backing references, label duplicates, hidden child references, cycles, owner/type references and typed static result authority.
- Exercise residual export/resume with exact/dependent labels, expansion, already established values and failure order; reject unsupported live continuation state.
- Exercise actual attribute and surface static value export/import, executable materialization and relocation, not just the standalone static graph codec.
- Test representation-only changes and visible-child edits against actual semantic reuse dependencies.
- Verify source and artifact-backed static evaluator results separately from optimizer-folded runtime constants.

Do not claim static Pack retirement before all these product families have migrated or been explicitly rejected at a version boundary.
