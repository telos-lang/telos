# Semantic identity and identity domains

Status: **current implementation, source-verified and focused-test-qualified**. Baseline: `50f88bba8`
(`feat/stable-tuples-closure`), reviewed 2026-12-15. Existing regression witnesses
are identified below; see qualification for execution receipts and limits.

This document describes identity in the semantic engine, not new language
semantics. The [architecture index](../../README.md) establishes the relationship
between implementation architecture and ratified language contracts.

## 1. Purpose and governing principle

An identity identifies an entity within the authority that establishes its
namespace. Equality of coordinates is neither proof of existence nor proof of
currentness, semantic equivalence, or executable authority. A declaration can
keep its name after its contract changes; a callable can keep its coordinate
after its body changes; an arena index can compare equal to one in an unrelated
arena. Each consumer must retain the authority required for the coordinate.

**Identity coordinate** means the identifying fields; **domain** means their
namespace; **provenance** means origin/attachment information that may be
non-identifying; **currentness** means validity against the relevant revision
and dependencies. **Portable reference** means a representation permitting
reconstruction in a destination context, not a guarantee that the referenced
entity exists or is authorized for use. **Relocation** translates local
coordinates into a destination domain.

The identity model has the following layers. These are authority relationships,
not a sequential compilation pipeline.

| Domain | Examples | Establishing authority |
|---|---|---|
| Project/module | ProjectIdentity, ModuleId, DeclarationId | Resolver/module universe |
| Declaration-owned | CallableId, FieldId, ImplId, VariantId | Declaration and source-contribution namespace |
| Canonical representations | TypeId, KindId, TypeParameterId | Type store and interning history |
| Local analysis | ExpressionId, BindingId, InferVarId, rigid identities | Owning analysis, arena or solving context |
| External handles | SnapshotId, SourceSiteRef, SnapshotTypeRef | Snapshot or store |
| Portable references | StableModuleRef, StableCallableRef, StableProjectRef | Persistent owner mapping and destination reconstruction |

A composite can span domains: RouteArmId contains a dispatch entry and a
canonical domain whose operands include store-local types.

## 2. Project, module and declaration identity

The semantic engine reexports identities from
[telos-modules identity](../../../../../telos-modules/src/identity.rs) and
[declaration planning](../../../../../telos-modules/src/declaration.rs).
It does not establish a second module namespace.

ProjectIdentity distinguishes resolved projects, the toolchain-owned Universe,
and synthetic projects. Resolved numeric coordinates belong to their project
universe; synthetic IDs are allocated locally. Neither is a durable package
identifier. ModuleId combines the project identity and a canonical project-relative
ModulePath. An import alias, leaf module name or filesystem path alone does not
identify a canonical module.

```rust
pub struct ModuleId {
    pub project: ProjectIdentity,
    pub path: ModulePath,
}

pub struct DeclarationId {
    pub module: ModuleId,
    pub name: Box<str>,
}
```

DeclarationId identifies the declaration coordinate, not its current kind,
signature, body or source span. Declaration shell planning predeclares identities
before resolving semantic graph edges; it does not imply that a shell is
realized. Deleting and recreating a declaration under the same coordinates can
reuse the coordinate without reusing its semantic products.

SymbolId in the [module linker](../../../../../telos-modules/src/linker.rs)
also contains a module and name, but represents a module-owned global symbol
for linking and module-binding operations. StaticConstantId uses that symbol
domain. Do not conflate the two just because their fields match.

StableProjectKey and StableModuleKey are legacy path-backed local keys.
ProjectSourceIdentity is filesystem-backed, not a durable cross-machine
identity. ProjectRevisionFingerprint records revision content, not an
independent declaration namespace.

## 3. Declaration-owned identities

Name- and selector-based coordinates differ from positional coordinates.
A position may be reused for a different entity after insertion or reordering.

| Identity | Coordinate | Important boundary |
|---|---|---|
| FieldId | declaration, name, side | field type excluded |
| StaticConstantId | module-owned SymbolId | binding, not nominal declaration |
| AssociatedTypeRequirementId | declaration owner, index | requirement coordinate, not witness |
| TypeMemberDeclarationId | declaration owner, TypeMemberSelector | member declaration, not application |
| VariantId | declaration, exact structural selector | not a variant family |
| VariantFamilyId | declaration, named selector base | loses selector shape |
| AssociatedFamilyId | declaration, selector base | general associated family |
| VariantFieldId | exact variant, payload index | positional |
| VariantConstructorId | exact variant | constructor invocation identity |
| DataComponentId | declaration, component index | positional |
| DataConstructorId | declaration | canonical data constructor |
| ImplId | module, ImplLocalId | implementation source-order index |
| ConformanceHeadId | source ImplId, head index | separate head, shared source owner |
| CallableParameterId | exact callable, parameter index | signature coordinate, not body binding |
| AssociatedStaticDomainDeclarationId | declaration owner, name | independent of impl fragment and owner specialization |
| StaticDomainDeclarationId | nominal or associated declaration | not an interned domain ID |
| StaticCaseId | static domain declaration, structural selector | not an interned constructor ID |

VariantId::family projects named exact cases into VariantFamilyId; subscript
selectors have no named family through that method. VariantFamilyId::associated
projects to the broader AssociatedFamilyId, which can also group class-side
callables. Payload and data-component indices are positions, not names.

ImplId establishes provenance for an implementation source block. Its local
coordinate is allocated in module source order. Combined conformances retain
that source owner for binders and members, while ConformanceHeadId distinguishes
each contributed trait reference by index. Reordering implementation blocks or
heads can change these coordinates; a reference to an implementation is not
proof of conformance applicability.

Static domain and case declaration identities remain distinct from store-local
StaticDomainId and AlgebraicStaticConstructorId. A declaration coordinate is not
the specialized type or value formed from it.

## 4. Callable ownership, entries and route arms

### 4.1 Exact ownership

```rust
pub enum CallableOwnerId {
    Declaration(DeclarationId),
    Variant(VariantId),
    Conformance(ImplId),
}
```

Declaration-owned behavior, exact variant-owned behavior and conformance-owned
witnesses are separate. A witness retains its source implementation identity
rather than borrowing the target declaration or trait identity.

CallableOwnerId::declaration projects a declaration or the enclosing declaration
of a variant; it panics for conformance owners. Use try_declaration when that
case is possible. module works for all three variants. The heterogeneous
PartialEq<DeclarationId> compares a variant with its enclosing declaration;
this is not exact owner equality. Two distinct CallableOwnerId values can both
compare equal to the same DeclarationId by this projection.

Module behavior uses the reserved non-source-spellable declaration name
`<module-behavior>` through module_behavior_declaration. This permits module
functions to share the declaration-owned callable representation without a
separate owner variant. CallableId::is_module_function also checks instance side.

### 4.2 Entry and contribution

```rust
pub struct DispatchEntryId {
    pub owner: CallableOwnerId,
    pub selector: Selector,
    pub side: DispatchSide,
}

pub struct CallableId {
    pub owner: CallableOwnerId,
    pub selector: Selector,
    pub side: DispatchSide,
    pub local: CallableLocalId,
}
```

DispatchEntryId identifies a selector-level surface row, not a body or an
individual typed arm. SourceCallableId is an alias for CallableId. A CallableId
identifies one authored or compiler-authored source contribution to that entry.
The local coordinate is assigned in source order; PRIMARY (zero) is the
one-callable compatibility convention. Neither signature types nor body
contents participate directly in these coordinates.

| Operation | Identity effect |
|---|---|
| CallableId::new | constructs primary contribution |
| DispatchEntryId::source_callable | constructs contribution at supplied local |
| CallableId::entry | discards local; projects to entry |
| CallableId::with_local / primary | changes local coordinate |
| CallableId::same_entry | compares owner, selector and side only |

These constructors and projections do not check existence. Primary means first
contribution, not selected arm, most specific arm or fallback.

### 4.3 Route identity

[Route identities](../../../../../telos-semantic/src/routes.rs) distinguish
semantic domain identity from source order:

```rust
pub struct RouteDomainId {
    pub binder: RouteBinder,
    pub parameters: Box<[RouteSlot]>,
}

pub struct RouteArmId {
    pub entry: DispatchEntryId,
    pub domain: RouteDomainId,
}
```

A domain contains the binder shape and complete parameter pack in
selector order. RouteBinder currently stores only arity; multi-arm admission
rejects nonempty binders until alpha-normalized bound comparison and shared
inference are implemented. Do not infer support for generic multi-arm routes
from the identity representation. A slot includes label, rest mode, type operand and rest-value
role. RouteArm stores both its RouteArmId and its source_callable. Result type
and source provenance are not arm identity coordinates. Reordering source
contributions can change CallableId.local without changing the canonical arm
domain under the same type authority. A changed domain may change RouteArmId
without changing CallableId. A result-only edit may retain both but invalidate
the result product.

RouteDomainId contains TypeId operands: raw arm equality across independent
stores is not a portable domain comparison. Reconstruction must establish the
corresponding destination domain. Canonical ordering and specificity are governed
by [typed dispatch](../../typed-dispatch/README.md), not derived ordinal order.

### 4.4 Invocation and parameters

InvocationTargetId distinguishes Behavioral(CallableId), VariantConstructor,
DataConstructor and DataComponent. callable_id returns a callable only for the
behavioral variant. CallableId::variant_constructor constructs the canonical
class-side *binder owner* for generic parameters on a variant constructor;
it is not interchangeable with the constructor invocation target.

CallableParameterId identifies a signature parameter by callable and declaration
index. A body binding and a source attachment for that parameter are separately
identified; the association is explicit, not numeric equality.

## 5. Workspace, revision and snapshot identity

WorkspaceId is supplied by workspace construction authority. A raw constructor
does not allocate uniqueness; SemanticWorkspaceSession::new currently uses
WorkspaceId(1). SemanticRevision is a workspace-relative generation coordinate.
Its next operation is not itself publication or transaction validation.

```rust
pub struct SnapshotId {
    pub workspace: WorkspaceId,
    pub revision: SemanticRevision,
    pub store: TypeStoreId,
}

pub struct SnapshotTypeRef {
    pub store: TypeStoreId,
    pub id: TypeId,
}
```

A SnapshotId qualifies a snapshot by all three coordinates. Despite its name,
SnapshotTypeRef qualifies a type by store only, not workspace or revision.
It is a coordinate pair, not a checked resolution API. Consumers must establish
that the index is available in the compatible store state; a later allocation
may not exist in an earlier retained snapshot of the same store.

Ordinary workspace revisions retain the store identity in the tested session
lifecycle. Retained snapshots preserve earlier type denotations while later
revisions can extend the canonical arenas. They are not identical immutable
store states. Semantic revision validation and store compatibility are distinct.

TypeStore::fork_from_baseline preserves existing arena indices and assigns a
fresh store ID. Independent forks may allocate the same subsequent index for
different forms. TypeStore::extends_canonical_prefix checks reader compatibility,
including retained arena meaning; numeric equality alone is insufficient.
Ordinary cloning is used for retained store state and is not a substitute for
allocating an independent store namespace.

## 6. Canonical type and binder identities

[Type IDs](../../../../../telos-semantic/src/types/id.rs) are compact indices
into their establishing authority. TypeId identifies a type-level form, which
may be a proper type or an unsaturated higher-kinded form. KindId determines
the kind; numeric type equality is not semantic equivalence across stores.

| Identity | Domain |
|---|---|
| TypeId | interned type-level form |
| KindId | interned kind |
| ProperTypeId | type coordinate with established kind Type |
| RecordRowId, SurfaceRowId | corresponding interned row arena |
| VariantTypeId | interned exact variant identity |
| FamilyTypeId | interned family representation |
| TypeLambdaId | alpha-normalized lambda |
| ScopedTypeId | lambda-body arena |
| TypeParameterId | interned binder representation |
| StaticDomainId, AlgebraicStaticConstructorId | interned static domain/case |
| StaticValueId, StaticSymbolId | separate static value/symbol arena |
| InferVarId | inference context |
| RigidScopeId, RigidTypeVariableId | rigid environment and scope |

KindId reserves TYPE, ROW_OF_TYPE, POSITIONAL_TYPE_PACK, LABELED_TYPE_PACK,
COMPLETE_TYPE_PACK and SELECTOR_ROW at indices 0 through 5. RECORD_ROW and
TYPE_PACK are compatibility aliases. This convention does not confer portability
on arbitrary kind indices.

ProperTypeId is a public wrapper. TypeStore::proper_type checks kind TYPE
for an existing valid type coordinate. Direct construction assumes the caller
has established that invariant; the Rust representation does not enforce it.
TypeId::DUMMY and raw/index constructors are not validation APIs.

StaticValueRef carries StaticValueStoreId and StaticValueId, not TypeStoreId.
The static-value arena is a separate authority even when its payload references
type forms. See [static value store](../../../../../telos-semantic/src/static_value/store.rs).

### 6.1 Generic parameter identity and historical meaning

TypeParameterOwner distinguishes Declaration, Callable and Impl. The logical
binder coordinate is (owner, declaration-order index), while TypeParameterId
identifies the interned binder meaning.

TypeStore::intern_type_parameter includes name, kind, value classifier, variance
and mode when selecting a semantic binder version. A changed meaning can select
a new ID; a previously interned meaning can be reselected. Earlier semantic
versions remain available. Source attachment is not part of this semantic
interning key; movement can refresh live binder provenance without changing the
binder ID. Frozen binder records are not refreshed in place.
The current owner/index lookup selects the current version, not every historical
one. See [parameter data](../../../../../telos-semantic/src/types/parameter.rs)
and [interning](../../../../../telos-semantic/src/types/store.rs).

| Edit | Logical coordinate | Interned binder |
|---|---|---|
| Initial binder | owner/index | P0 |
| Kind changes | same | P1 |
| Only source span moves | same | P1 |
| Original complete meaning restored | same | P0 |

P0 and P1 are illustrative, not literal arena numbers. The detailed canonical
storage and normalization algorithms are described in
[type-store interning](type-store-interning.md).

## 7. Analysis-local identity

Checking contexts allocate binding and expression ordinals. Their constructors
can start at zero, including BodyId(0). ExpressionId combines BodyId and
LocalExpressionId, but is not therefore unique across all callable products.

SemanticSnapshot::formal_binding and formal_expression look up a CallableId
first, then the local coordinate. The containing snapshot/analysis establishes
authority. ExplanationRef similarly pairs a CallableId with an ExplanationId;
SemanticSnapshot::explanation_node uses that callable to choose the arena. No
particular explanation ordinal is guaranteed for a given expression. For example two independently checked callables can both contain
BindingId(0) and ExpressionId { owner: BodyId(0), local: LocalExpressionId(0) }.

| Identity | Owning context |
|---|---|
| BindingId | callable/body analysis |
| BodyId, LocalExpressionId, ExpressionId | body/analysis namespace |
| FlowNodeId, FlowEdgeId | owning flow graph |
| PredicateId | owning predicate representation |
| ExplanationId | owning explanation graph |
| DiagnosticCauseId | owning causal analysis |
| CallResolutionId | owning call-resolution representation |
| InternalSemanticIncidentId | owning incident collection |
| AnalysisIncidentId | compatibility alias |
| InferVarId | inference context |
| RigidScopeId, RigidTypeVariableId | rigid environment, with scope established by its records |

Rigid variables represent fixed but abstract types; inference variables are
unknowns for a solving process. Neither raw identity is a canonical type form.
The local scopes, escape rules and proof transport belong to their own mechanisms.

## 8. Source-site identity and attachment

SourceOwner is Module(ModuleId) or Callable(CallableId). SourceSiteId combines
that owner and a SourceSiteLocalId. Site ordinals are allocated separately per
owner. SourceRange is attachment metadata, not an identity coordinate. This
does not imply that local ordinals survive arbitrary edits.

SourceSiteRef contains a complete SnapshotId and SourceSiteId.
SourceSiteRef::resolve_for requires equality of the snapshot coordinate.
SemanticSnapshot::resolve_site_ref then checks actual existence in the source
index. Construction does not prove existence. The same site coordinate in
another snapshot is not a valid target for the old reference.

SemanticTargetId is heterogeneous: Binding(SourceSiteId) refers to the local
binding declaration site; Declaration, ModuleBinding, Callable, Field, Module,
Variant, VariantFamily, VariantField, DataComponent, StaticDomain, StaticCase,
AssociatedType and TypeMember refer to their respective canonical owner domains.
Do not assign a blanket persistence lifetime to the enum.

Source indices can associate a CallableParameterId, BindingId and SourceSiteId
without treating them as interchangeable. Cross-callable lookups retain the
callable owner. See [source index](../../../../../telos-semantic/src/source_index/mod.rs)
and [site builder](../../../../../telos-semantic/src/source_index/builder.rs).

## 9. Portable identity and reconstruction

### 9.1 Local stable keys versus wire references

[Local stable keys](../../../../../telos-semantic/src/stable_identity.rs) for
variants, families and fields still contain live DeclarationId coordinates.
They are owner-qualified reflection keys, used by
[telos-core reflection metadata](../../../../../telos-core/src/modules/reflection_metadata.rs)
for exact variants, their payload fields and named families. They are not
self-contained durable cross-project wire references. The wire representation lives in
[telos-type-meta](../../../../../telos-type-meta/src/identity.rs).

| StableProjectRef variant | Coordinates |
|---|---|
| Builtin | namespace, version |
| Package | package, version, artifact fingerprint |
| SourceArtifact | logical URI, source fingerprint |
| Session | session fingerprint |

Session representations are not eligible as durable artifact owners.
StableIdentityContext selects project representations according to conversion
purpose: publishing override, resolver-authorized package owner, source
provenance, or query-fingerprint identity. Query mode may use a path-derived
fingerprint or session identity for unregistered resolved projects. A query
fingerprint representation does not establish durable numbering authority.

Conversion of resolved project identity requires an explicit context or appropriate
active scope; context-free reverse conversion recognizes the canonical built-in
Universe. Active artifact scopes can resolve other exact project bindings.
These helpers are not substitutes for module-world owner validation.

### 9.2 Source-callable encoding

StableCallableRef retains tagged owner, dispatch side and encoded selector.
The encoder appends U+001F and decimal local ordinal only for non-primary
contributions. The primary encoding is unchanged from the one-callable form.

The splitter returns primary for an unsuffixed selector; a suffix must parse as
a nonzero u32. It does not validate the selector or independently enforce
canonical decimal spelling. The subsequent decoder must validate its selector
portion. Encoding an ordinal preserves its representation, not stability under
reordering.

All four callable decoders now split the source-local suffix before
validating the selector and reconstruct the supplied local coordinate:

| Decoder | Owner authority |
|---|---|
| metadata::stable_identity::from_stable_callable | Metadata project conversion scope |
| StableOwnerCatalog::callable | Explicit module-world catalog |
| StableOwnerCatalog::callable_with_allocation_budget | Explicit catalog plus allocation accounting |
| artifact::import::import_stable_callable_with_allocation_budget | Budgeted legacy owner conversion |

The earlier non-budgeted asymmetry was a real representation defect:
the catalog decoder is used by query-key import, checked callable
binding/expression/dispatch side tables, witness import and other products
whose callable coordinates are not generally restricted to primary arms.
The metadata decoder is used by portable documentation-owner import.
The reconciliation changes both non-budgeted decoders to share the
existing splitter; neither the primary wire representation nor allocation-
budgeted decoding is changed.

The new source_callable_local_roundtrips_through_all_owner_codecs witness
covers declaration, variant and conformance owners, both dispatch sides,
primary and several non-primary coordinates including u32::MAX, and malformed
suffix rejection. It does not certify every artifact consumer's subsequent
semantic authorization. The accepted suffix grammar still follows the
existing splitter; this tranche does not introduce a wire-format tightening.

### 9.3 Destination owner authority

[StableOwnerCatalog](../../../../../telos-semantic/src/artifact/identity.rs)
binds the module world and caller's populated ProjectUniverse. It requires exact
persistent external project bindings, rejects session owners, requires an
internal module to occur in the module world, and allows external project owners
only through the explicit allowlist. It validates module path components and
requires a single declaration path component. Variant reconstruction validates
canonical selector encoding.

The catalog reconstructs native identity coordinates; declaration existence,
product validation and executable authority are separate checks performed by
the appropriate consumers. An external project allowlist is not by itself a
proof that every member of that project exists.

The ambient adapter in artifact/identity.rs has a narrower lifetime contract
than a stored catalog: with_owner_scope borrows the module world and project
universe for a closure, installs thread-local state and restores the previous
state on normal return or unwind. Nested scopes are supported.

Its scoped helpers first try the catalog, then try metadata conversion
even when the catalog refuses. Metadata from_stable_project can resolve an
exact binding in its own active artifact identity scope, including a
publishing override. This fallback is not equivalent to explicit module-world
admission. Callers requiring strict catalog membership must use the catalog
or an independently established admission boundary. This document does not
certify all ambient import callers as enforcing that stronger policy.

### 9.4 Callable-local relocation

[CallableAnalysisIdentityOrdinals](../../../../../telos-semantic/src/artifact/export.rs)
provides canonical local numbering to semantic and executable side-table
producers. The builder checks the analysis owner, at most one expression body
namespace, and agreement between expression/binding map keys and their records.
It assigns dense local ordinals; the surrounding map also numbers flow,
explanation, causal and pattern entities.

For example, source expressions (BodyId(8), local 2/7/19) may become portable
ordinals 0/1/2 and be reconstructed in a destination body with those local
ordinals. Raw source IDs are not promised to survive. Consumers must use the
shared numbering projection rather than independently numbering attachments.

The canonical callable export path rejects internal incidents, expression call
resolution handles and flow-edge predicate handles for which it has no portable
owner. This is a restriction of that path, not a general prohibition on all
representations of the associated semantic facts. The full persistence manifest
and validation lifecycle are outside this document.

## 10. Equality, hashing, ordering and source evolution

Derived Eq, Hash and Ord operate on represented coordinates. They do not certify
subtyping, dispatch specificity, stable wire numbering, or query currentness.
A semantic input/product fingerprint describes relevant computation content;
a Rust hash of an ID is not that fingerprint.

| Identity family | Edit/lifetime behavior | Portability |
|---|---|---|
| Workspace/revision/snapshot | caller and generation scoped | not durable project identity |
| Module/declaration | same project mapping/path/name can retain coordinates | stable owner references |
| Field/variant/case/family | owner/name or selector sensitive | owner-qualified representation where defined |
| Impl/conformance head | source order sensitive | stable owner and position |
| Dispatch entry | owner/selector/side sensitive | owner and selector reconstruction |
| Callable | additionally contribution-order sensitive | stable callable reference; see codec limitation |
| Parameter/payload/component | owner and index sensitive | owner-qualified position where supported |
| Route arm | entry and canonical domain sensitive; result excluded | relocate domain operands |
| TypeStoreId | ordinary session retention; fresh baseline fork | local authority |
| TypeId/KindId/auxiliary arena IDs | arena-relative; preserved prefix where established | reconstruct/relocate |
| TypeParameterId | binder meaning/version sensitive | binder reconstruction |
| Binding/expression/flow/explanation | owning analysis scoped | canonical local relocation where admitted |
| SourceSiteId/Ref | owner-local; exact snapshot guard for Ref | not independently durable |
| SnapshotTypeRef | store-qualified; coordinate availability required | not directly portable |
| Inference/rigid | solving or proof context | only explicit supported proof reconstruction |

An unchanged coordinate after an edit must be paired with query currentness
before reusing products. A changed coordinate need not imply a change in the
underlying language semantics (for example reordered callable contributions).

## 11. Invariant reference

These descriptive labels are local documentation anchors, not new language
diagnostic codes or runtime enforcement mechanisms.

| Label | Contract |
|---|---|
| SEM-ID-NAMESPACE | Interpret local coordinates only in their established authority. |
| SEM-ID-DECL-COORDINATE | Declaration identity is not product currentness. |
| SEM-ID-OWNER-EXACT | Exact callable owners retain declaration/variant/conformance distinction. |
| SEM-ID-ENTRY-CALLABLE | Entry and source contribution are different coordinates. |
| SEM-ID-CALLABLE-ORDINAL | Source contribution ordinals are order-sensitive. |
| SEM-ID-ARM-DOMAIN | Arm identity excludes result type and source ordinal. |
| SEM-ID-CONFORMANCE-HEAD | Combined heads retain shared source implementation. |
| SEM-ID-STORE-LOCAL | Raw arena coordinates require their establishing store. |
| SEM-ID-STORE-PREFIX | Preserved indices do not imply identical store identity. |
| SEM-ID-PROPER-TYPE | Proper type requires an established kind-Type invariant. |
| SEM-ID-BINDER-VERSION | Binder meaning can select historical or new identity. |
| SEM-ID-PROVENANCE | Attachment metadata need not participate in identity. |
| SEM-ID-ANALYSIS-LOCAL | Local analysis coordinates require their owning product. |
| SEM-ID-SNAPSHOT-SITE | Resolve site references under their owning snapshot. |
| SEM-ID-TYPE-QUALIFICATION | Store-qualified type handle is not full snapshot qualification. |
| SEM-ID-PORTABLE-OWNER | Portable reconstruction requires destination owner authority. |
| SEM-ID-LOCAL-RELOCATION | Translate portable local ordinals into destination coordinates. |
| SEM-ID-NUMBERING-AUTHORITY | Semantic/executable producers share local numbering. |

## 12. Source ownership map

| Source | Principal symbols |
|---|---|
| [identity.rs](../../../../../telos-semantic/src/identity.rs) | identity families, owner projections, callable encoding |
| [types/id.rs](../../../../../telos-semantic/src/types/id.rs) | arena and solving IDs |
| [types/parameter.rs](../../../../../telos-semantic/src/types/parameter.rs) | TypeParameterOwner, TypeParameterData |
| [types/store.rs](../../../../../telos-semantic/src/types/store.rs) | proper_type, fork_from_baseline, extends_canonical_prefix, intern_type_parameter |
| [routes.rs](../../../../../telos-semantic/src/routes.rs) | RouteDomainId, RouteArmId, RouteArm |
| [snapshot.rs](../../../../../telos-semantic/src/snapshot.rs) | formal_binding, formal_expression, resolve_site_ref |
| [session.rs](../../../../../telos-semantic/src/session.rs) | workspace construction, revision authority |
| [checker/context.rs](../../../../../telos-semantic/src/checker/context.rs) | binding/expression allocation |
| [types/rigid.rs](../../../../../telos-semantic/src/types/rigid.rs) | rigid environment allocation |
| [stable_identity.rs](../../../../../telos-semantic/src/stable_identity.rs) | local variant keys |
| [metadata/stable_identity.rs](../../../../../telos-semantic/src/metadata/stable_identity.rs) | StableIdentityContext, portable conversions |
| [artifact/identity.rs](../../../../../telos-semantic/src/artifact/identity.rs) | StableOwnerCatalog, canonical_selector |
| [artifact/export.rs](../../../../../telos-semantic/src/artifact/export.rs) | callable_analysis_identity_ordinals, CallableAnalysisOrdinalMap |
| [artifact/import.rs](../../../../../telos-semantic/src/artifact/import.rs) | destination reconstruction |

## 13. Regression witnesses and qualification

Existing tests are source witnesses, not a claim that a new full suite has run.

| Source | Test or contract |
|---|---|
| [identity diagnostics](../../../../../telos-semantic/tests/semantic/foundations/identity_diagnostics.rs) | snapshot_identity_keeps_workspace_revision_and_store_domains_distinct |
| [parameter identity](../../../../../telos-semantic/tests/semantic/integration/parameter_identity.rs) | callable_parameter_identity_connects_signature_binding_and_source_site |
| [source index](../../../../../telos-semantic/tests/semantic/integration/source_index.rs) | source_site_ref_rejects_stale_snapshot; source_site_identity_is_owner_qualified |
| [type store revisions](../../../../../telos-semantic/tests/semantic/incremental/type_store_revisions.rs) | one_session_has_one_type_store_identity_across_revisions; retained_old_snapshot_preserves_type_denotation_after_later_revisions |
| Same | generic_parameter_semantic_edits_version_ids_and_preserve_old_denotations; generic_parameter_source_moves_refresh_provenance_without_changing_semantic_identity |
| Same | aggregate_where_kind_edit_reselects_historical_parameter_and_nominal_identity; distinct_workspace_sessions_have_distinct_snapshot_workspace_ids (explicit workspace IDs) |
| identity.rs unit tests | conformance_callable_is_source_owned_without_declaration_owner |
| canonical_image.rs unit tests | type_store_and_static_value_store_prefix_and_fork_invariants |
| [diagnostics](../../../../../telos-semantic/tests/semantic/foundations/diagnostics.rs) | explanation_refs_disambiguate_callable_local_ids (revised) |
| metadata/stable_identity.rs | source_callable_local_roundtrips_through_all_owner_codecs (new) |
| [type model](../../../../../telos-semantic/tests/semantic/foundations/type_model.rs) | cross_store_identity_distinctness |
| Same | store_qualified_type_reference_does_not_prove_snapshot_availability (new) |
| routes.rs | route_order_never_skips_distinct_rest_value_roles |
| artifact/export.rs unit tests | callable_owner_graph_round_trips_with_local_relocation; durable_numbering_requires_identity_authority_and_preserves_publishing |

Focused debug qualification should include these witnesses, rustdoc generation
with private items and broken intra-doc links denied, and a whitespace check.
### Initial qualification receipt — 2026-12-15

The ten Rust source changes were checked against HEAD after removing Rustdoc
lines: the remaining source text is identical (apart from leading whitespace).
All relative Markdown links resolve and Markdown whitespace checks and
`git diff --check` for the ten Rust files passed.

Only existing debug executables were used for test execution; these predate the
documentation edits and may predate other concurrent source changes. They do
not constitute a fresh-build receipt. The worktree had approximately 1.1 GiB
available and a concurrent compiler test build was observed. No new Cargo
build, Rustdoc generation or release build was attempted.

| Debug executable | Result |
|---|---|
| semantic-4d370bac0a56ce40 | 10 passed, 1 failed |
| telos_semantic-e71e97d55eec2a77 | 4 passed after retrying the prefix/fork witness |

The integration witness
`explanation_refs_disambiguate_callable_local_ids` failed at its assumption
that an expression's explanation is ExplanationId(0): actual ID was 1.
It did not reach the subsequent owner-qualified resolution assertions.
The implementation of explanation_node is source-inspected; the failing
witness is not a passing qualification receipt. A fresh reproduction should
distinguish allocation-order expectations from owner qualification.

The prefix/fork witness initially overflowed the default test-thread stack
when the binary was invoked directly. It passed on retry with
`RUST_MIN_STACK=16777216` (the repository Cargo configuration sets 33554432).
The other thirteen successful witnesses passed on the first run. No test or
runtime code was changed. The non-primary callable codec discrepancy remains
unverified by execution.

### Reconciliation of the initial gaps

The explanation witness now uses the actual expression explanation IDs,
verifies exact owner-arena node identity, and independently chooses a shared
local coordinate across the two arenas. It no longer assumes an expression
must be the first explanation allocated. The old failed receipt remains
historical evidence; the revised witness passed fresh execution.

The callable codec discrepancy has been repaired as described in section 9.2.
See the [tranche qualification ledger](../qualification.md) for the current
build and witness status; the initial receipt above must not be interpreted
as qualification of the later code changes.

### Final focused qualification — 2026-12-15

The combined reconciliation of DOC-SEM-01 through DOC-SEM-03 passed all
54 freshly compiled debug witnesses (31 library, 23 integration), and
private-item Rustdoc generation with broken intra-doc links denied. See the
[qualification ledger](../qualification.md) for exact witness names, build
receipts and remaining scope limitations. The initial receipts above are
historical, not the current qualification status.

## 14. Limitations and related mechanisms

SnapshotTypeRef naming, public ProperTypeId construction and caller-assigned
WorkspaceId are accurately described here without changing those APIs.
The concrete local-key consumer and callable reconstruction paths are now
identified. Complete authorization of every ambient import caller and
portability of all auxiliary proof/analysis identities remain separate
artifact and proof mechanisms.

This document does not specify interning normalization, revision transactions,
query observation/publication, route admission/specificity, inference solving,
static evaluation, or complete artifact authorization. Those mechanisms have
their own implementation ownership and should reference this identity model
rather than redefine it. See [typed dispatch](../../typed-dispatch/README.md)
and [runtime data representation](../../data-representation/README.md).
