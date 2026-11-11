# Audit of `next` against the proposed typed-dispatch architecture

I audited the live `telos-lang/telos` repository on the `next` branch, including the semantic identity/surface/signature layers, module-function collection and linking, effective surfaces, trait dispatch, query products and persistence policy, semantic/artifact wire formats, lowering projection, executable semantic pools, bytecode caches, and the VM's current method-dispatch authority.

The audited head remained:

```text
branch: next
HEAD:   670be33f2866eb512e8804f2260a2a579b901377
commit: fix(lang014): preserve fatal faults through initialization
```

The attached typed-dispatch architecture was written against `f34c8ca76daceab4d6a0f88a11de8e8015d0eda5`. typed-dispatch-architecture The current branch is **8 commits ahead and 0 behind** that baseline. Those intervening commits do not implement the proposed typed-route architecture—the proposed `routes.rs` and `route_relation.rs` do not yet exist—but they materially deepen the artifact, lowering, bottom-intrinsic, bilateral-dispatch, and VM control infrastructure around the seams that typed dispatch will use.

The conclusion is important:

> **The four architectural specifications remain directionally correct, but they now need a substantial repository-conformance revision before implementation.**

The largest changes are not to Telos's route semantics. They are to **identity, persistence, module-source classification, trait/conformance integration, semantic storage, lowering integration, and the migration path from the current mutable VM method world to immutable dispatch worlds**.

Several parts of the current specifications describe infrastructure as though it must be newly invented; `next` already has better, more specific infrastructure that should be reused.

---

## 1. Executive findings

I would classify the audit findings this way:

| Area | Current specification | Repository reality | Required action |
|---|---|---|---|
| Selector-entry vs arm identity | Correct direction | `CallableId` is still exactly owner + selector + side | **Mandatory identity redesign** |
| Source callable identity | Proposed session-local `CallableLocalId` | Stable callable IDs are pervasive in artifacts, queries and runtime recipes | **Specification is insufficient; add a portable source-callable identity layer** |
| Route recognition | Semantic collection groups duplicates | `telos-modules` rejects exact-selector duplicates **before semantic signatures exist** | **Recognition must begin one layer earlier** |
| Module-world routes | Suggested route-aware artifact change | V7/V8 already encode one selector → one function entry | **Preserve current module-world format** |
| Surface storage | Generic route table sketches | `SurfaceMap` already supports source maps + allocation-budgeted frozen sorted maps | **Reuse existing surface storage authority** |
| Semantic tables | New `BTreeMap<…, Arc<…>>` sketches | `ParentMap`, `OrderedMap`, frozen budgeted maps already implement incremental/source-free overlays | **Rewrite storage prescriptions around existing primitives** |
| Route relation | New relation wrapper | Existing bounded relation engine has budget/cancellation/unknown preservation | **Good seam; integrate rather than duplicate** |
| Effective route aggregation | Replace callable conflict handling | `build_effective_surface` also owns definitions, native anchors, stored properties and conditional members | **Route accumulation must preserve all existing side products** |
| Trait/conformance routes | Treated mostly as another arm source | Current trait dispatch converges and selects by `CallableId` | **Major missing integration design** |
| Query persistence | Proposed `ValueAndEvidence/EvidenceOnly/SessionOnly` | Current policy is `EligibleStructural/OpenWorld/Unsupported` plus independent product-location/root gates | **Artifact spec taxonomy must be corrected** |
| Module route query persistence | Proposed portable exact route products | `ModuleBehaviorRoute` is explicitly **unsupported** for query-image reuse | **Do not assume it becomes persisted query state** |
| Semantic artifact schema | Generic schema revision | Current semantic world writes schema **V15** | **Typed routes need V16+ semantic-world evolution** |
| Module-world schema | Implied schema change | Current module-world V8 already has appropriate entry identity | **No V9 required merely for arm multiplicity** |
| Lowering | New route-invocation map | `ModuleLoweringSemantics`, `LoweringSite`, bilateral plans and resolved invocations already exist | **Extend existing attachment architecture** |
| Executable plan storage | New plan structures | `ExecutableSemanticPool` already uses indexed typed side tables | **Put route plans into this architecture** |
| Runtime cache | Separate world caches proposed | Current bytecode already has per-site monomorphic ICs guarded by global `world_version` | **Migration must preserve ordinary IC hot path and separate route cache state** |
| Runtime authority | Immutable `DispatchWorld` proposed | `ClassObject.methods` is mutable live authority today | **This is a major VM architecture replacement, not a small extension** |
| Exact arm invocation | Arm binding assumed available | Current exact callable materialization often re-lookups by selector | **Mandatory route-arm → executable binding authority** |
| Receiver closure | `Final/Sealed/Open` | Hierarchy product has no inheritance policy today | **New semantic/artifact product genuinely required** |

The strongest correction to my previous architectural analysis is the identity issue: **the proposed three-identity model is not enough for the compiler that actually exists.**

---

# 2. The first specification change must be a four-level identity model

The current source still defines `CallableId` as:

```rust
pub struct CallableId {
    pub owner: CallableOwnerId,
    pub selector: Selector,
    pub side: DispatchSide,
}
```

See [`telos-semantic/src/identity.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-semantic/src/identity.rs#L467-L473).

And current stable identity is equally selector-level:

```rust
pub struct StableCallableRef {
    pub owner: StableCallableOwnerRef,
    pub side: StableDispatchSide,
    pub selector: Box<str>,
}
```

See [`telos-type-meta/src/identity.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-type-meta/src/identity.rs#L112-L118).

That validates the architecture specification's diagnosis that a split is unavoidable. But the specification's proposed solution is incomplete.

## 2.1 The current spec proposes three identities

The attached architecture distinguishes:

```text
DispatchEntryId
CallableId + CallableLocalId
RouteArmId
```

and explicitly says the local callable ID is not a portable artifact identity. typed-dispatch-architecture

That conflicts with the current compiler.

Today, stable callable identity is not merely a convenience for method lookup. It participates in:

- callable-signature artifacts;
- callable-body/query identities;
- trait surfaces;
- conformance witness selections;
- runtime call-environment recipes;
- semantic-world records;
- type-parameter ownership;
- source-free lowering reconstruction;
- executable target projection.

For example, the semantic artifact importer reconstructs `CallableId` directly from `StableCallableRef` in [`artifact/identity.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-semantic/src/artifact/identity.rs#L140-L167).

Making `CallableId.local` session-only without replacing those persistent uses would break the artifact model.

## 2.2 The architecture should explicitly define four identities

I recommend changing the specification to:

```rust
/// One behavior row. Semantic selector identity.
pub struct DispatchEntryId {
    pub owner: CallableOwnerId,
    pub selector: Selector,
    pub side: DispatchSide,
}

/// One authored/compiler-produced source body.
///
/// This identity is allowed to churn under source reordering but must be
/// serializable when persistent products need to name the body.
pub struct SourceCallableId {
    pub entry: DispatchEntryId,
    pub local: CallableLocalId,
}

/// One admitted semantic arm.
///
/// Independent of body identity and source order.
pub struct RouteArmId {
    pub entry: DispatchEntryId,
    pub domain: RouteDomainId,
}

/// Optional explicit executable identity if executable products need a distinct
/// namespace from source callables.
pub struct ExecutableArmId {
    pub arm: RouteArmId,
    pub implementation: ImplementationDisambiguator,
}
```

The first three are definitely required; the fourth can remain a representation decision if one semantic arm is guaranteed exactly one executable provider in a published world.

### Portable equivalents

The artifact layer should similarly distinguish:

```rust
StableDispatchEntryRef
StableSourceCallableRef
StableRouteArmRef
```

The crucial rule should be:

```text
source callable identity
    may depend on source contribution ordering/disambiguation

route arm identity
    MUST NOT depend on source ordering/disambiguation
```

That retains the architecture's desirable property:

> Moving a declaration may churn source/body analysis while leaving the canonical route semantic fingerprint unchanged.

But it does not make source bodies impossible to name in `.telosc`.

---

# 3. `CallableLocalId` should be portable as a **source identity**, not a route identity

I therefore recommend modifying the existing statement:

> "`CallableLocalId` ... is not a portable artifact identity."

That is too strong for this repository.

A better statement is:

> `CallableLocalId` is not a portable **route-semantic identity**. It may participate in a stable source-callable reference used to name a declaration/body within a source artifact or query image. Reordering may change that source identity and cause source-analysis churn, but canonical route-arm identity and route fingerprints exclude it.

That is a better fit for the existing compiler.

A plausible stable representation is:

```rust
pub struct StableSourceCallableRef {
    pub entry: StableDispatchEntryRef,
    pub local: u32,
}
```

This is analogous to existing `ImplLocalId`: stable enough to name a source contribution, but deliberately not part of higher-level semantic equivalence.

---

# 4. `CallableOwnerId::Conformance` must remain first-class

The current owner model is:

```rust
pub enum CallableOwnerId {
    Declaration(DeclarationId),
    Variant(VariantId),
    Conformance(ImplId),
}
```

[`identity.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-semantic/src/identity.rs#L383-L393)

This matters because the attached spec often explains route ownership primarily in terms of classes/declarations and module behavior.

The revised specification must explicitly state:

```text
DispatchEntryId.owner: CallableOwnerId
```

not merely `DeclarationId`.

That means route entries can be owned by:

```text
ordinary declaration behavior
variant behavior
conformance-local behavior
synthetic module behavior
```

This becomes especially important for trait witness routes.

---

# 5. Route recognition currently fails **before semantic collection**

This is one of the most important implementation findings.

The architecture says repeated ordinary callables should become route candidates and duplicate classification should happen only after semantic signatures are known. typed-dispatch-architecture

But `next` currently rejects those duplicates in `telos-modules`, earlier than `telos-semantic`.

## 5.1 Current source classifier

`ModuleSourceContributionCollection` contains:

```rust
pub struct ModuleSourceContributionCollection {
    contributions: Vec<ModuleSourceContribution>,
    ambiguous_selectors: BTreeSet<Selector>,
    pub collisions: Vec<ModuleSourceContributionCollision>,
    ...
}
```

and then classifies **every** repeated exact selector as a collision.

[`telos-modules/src/interface.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-modules/src/interface.rs#L49-L85)

Later:

```rust
if let Some(collision) = source_contributions.collisions.first() {
    return Err(InterfaceError::DuplicateBehaviorSelector { ... });
}
```

[`interface.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-modules/src/interface.rs#L625-L637)

This means:

```telos
fn parse(_ value: Int) -> Int = value
fn parse(_ value: Text) -> Text = value
```

never reaches the proposed semantic `RouteSetBuilder`.

## 5.2 The architecture must add a new seam in `telos-modules`

The four-part specification currently starts the recognition change too late.

It should explicitly add:

```text
telos-modules/src/interface.rs
```

as a required architectural seam.

The classifier needs to distinguish:

| Contributions under one selector | Source/interface classification |
|---|---|
| function + function | **callable candidate group**, not collision |
| function + binding/property/declaration getter | hard namespace/behavior collision |
| non-callable + non-callable | existing collision |
| function candidate group with equal eventual domains | semantic duplicate-arm error later |
| function candidate group with incoherent domains | semantic route-set error later |

A sensible source representation would be:

```rust
pub struct ModuleSourceEntryContributions {
    pub selector: Selector,
    pub callables: Vec<ModuleSourceCallableContribution>,
    pub non_callable: Option<ModuleSourceContribution>,
}
```

or equivalent.

---

# 6. Module linking and module semantics need **different projections** of that group

An important subtlety follows.

The semantic compiler needs **all** callable declarations:

```text
parse(Int)
parse(Text)
```

but the module namespace/linker needs only:

```text
selector parse(_)
    → local module behavior entry
```

Therefore `ModuleSourceContributionCollection` should expose two conceptual views:

```rust
fn behavior_entries(&self)
    -> Iterator<OneEntryPerSelector>;

fn callable_candidates(&self, selector: &Selector)
    -> Iterator<SourceCallableContribution>;
```

The module linker should see one entry.

The semantic route builder should see all arms.

This is a better boundary than teaching the linker about arm specificity.

---

# 7. Do **not** redesign module-world V7/V8 merely to support multiple arms

This is a concrete correction to the attached artifact architecture.

Current module-world schema 7 already encodes:

```rust
ModuleRouteV1 {
    module,
    public_selector,
    target,
    span,
}
```

with:

```rust
RouteTargetV1::LocalFunction {
    selector
}
```

[`module_world_v7.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-compiler-artifact/src/module_world_v7.rs#L22-L36)

Current schema 8 then persists the final linked target:

```rust
LinkedRouteTargetV1::Function {
    module,
    selector,
}
```

[`module_world_v8.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-compiler-artifact/src/module_world_v8.rs#L15-L21)

That is already exactly the right abstraction:

```text
public selector
       ↓
one module behavior entry
```

Multiple typed arms live **inside** that entry.

### Required spec correction

The artifacts specification should say:

> Module-world schema remains selector-entry authority. Arm contracts belong to the semantic-world route records. Arm multiplicity alone does not require changing the module-world wire format.

This avoids unnecessary schema churn.

A module-world V9 may eventually be required for an unrelated reason, but **typed arms by themselves do not require it**.

---

# 8. The semantic-world schema does require a new version

The current semantic world writes schema **V15**:

```rust
pub const SEMANTIC_WORLD_SCHEMA_V15: u32 = 15;
...
out.write_u32(SEMANTIC_WORLD_SCHEMA_V15);
```

[`semantic/world.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-compiler-artifact/src/semantic/world.rs#L4071-L4083)  
[`semantic/world.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-compiler-artifact/src/semantic/world.rs#L4139-L4154)

Typed routes do require a semantic-world revision because the current schema assumes:

- `StableCallableRef = owner + side + selector`;
- one callable fact per selector surface row;
- trait surface members name that callable;
- callable signatures use that identity;
- declaration surfaces serialize instance/class callable facts;
- there are no route-arm/set/coherence records.

Therefore the architecture should stop speaking abstractly about “a schema revision” and explicitly target:

```text
SemanticWorld V16 or later
```

assuming no intervening schema change lands first.

The new schema should include at minimum:

```text
StableSourceCallableRef
StableDispatchEntryRef
StableRouteDomainRef / domain fingerprint
StableRouteArmRef
DeclaredRouteSetRecord
route-aware DeclarationSurfaceRecord
InheritancePolicy
sealed-hierarchy/closure product where exported
```

Potential effective-set/certificate records should depend on the persistence decision discussed below.

---

# 9. `StableCallableRef` is a cross-cutting migration, not a local identity edit

This point deserves emphasis.

Current `StableCallableRef` is used throughout:

```text
telos-type-meta
semantic world
query images
trait surfaces
callable signatures
stored-property records
runtime call-environment recipes
artifact import/export
lowering
```

For example, `TraitSurfaceMemberV1` currently contains:

```rust
pub callable: StableCallableRef,
pub signature: CallableSignatureRecordV1,
```

and the current semantic world contains declaration surfaces with callable facts.

Therefore changing stable callable identity will create a wide compiler-artifact migration.

The specification should explicitly list:

```text
telos-type-meta/src/identity.rs
telos-semantic/src/metadata/stable_identity.rs
telos-semantic/src/artifact/identity.rs
telos-compiler-artifact/src/semantic/world.rs
telos-compiler-artifact/src/query.rs
runtime call-environment recipe wire records
trait-surface wire records
```

as affected identity surfaces.

The current architecture document underestimates this ripple.

---

# 10. Surface storage should reuse `SurfaceMap`

The attached architecture proposes:

```rust
pub struct MemberSurface {
    ...
    pub routes_by_selector: SurfaceMap<Selector, RouteSurfaceEntry>,
}
```

That part is good.

But the surrounding table sketches later drift toward ordinary `BTreeMap<Id, Arc<T>>` structures.

The actual `SurfaceMap` is already carefully designed for the project's source/artifact split:

```text
source workspace:
    HashMap

frozen artifact:
    Arc<BudgetedSortedMap>
```

with allocation-budgeted frozen construction.

That existing infrastructure should become **normative implementation guidance**.

A route-aware `MemberSurface` should therefore be approximately:

```rust
pub struct MemberSurface {
    pub fields: SurfaceMap<String, TypeKnowledge>,
    ...

    pub routes_by_selector:
        SurfaceMap<Selector, RouteSurfaceEntry>,

    pub stored_properties:
        SurfaceMap<String, StoredPropertyProduct>,
}
```

and artifact import must go through the same budgeted frozen path.

Do **not** create a second route-surface container abstraction.

---

# 11. Likewise, route semantic tables should follow the existing `ParentMap` model

`ParentMap` already implements exactly the pattern the typed route architecture needs:

```rust
pub struct ParentMap<K, V> {
    parent: Option<Arc<Self>>,
    frozen: Option<Arc<BudgetedSortedMap<K, V>>>,
    local: BTreeMap<K, V>,
}
```

[`parent_map.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-semantic/src/parent_map.rs#L8-L15)

It provides:

- constant-time attachment of immutable canonical parents;
- source/local overlay mutations;
- frozen allocation-budgeted imported storage;
- deterministic iteration;
- prevention of shadowing canonical identities.

This is substantially more appropriate than introducing unrelated:

```rust
BTreeMap<RouteArmId, Arc<RouteArm>>
```

tables as a new architectural idiom.

### Revised recommendation

The specification should define **semantic keys and ownership**, but say that canonical route stores are implemented using repository-standard persistent/frozen maps:

```rust
pub type RouteArmTable =
    ParentMap<RouteArmId, Arc<RouteArm>>;

pub type DeclaredRouteSetTable =
    ParentMap<DispatchEntryId, Arc<DeclaredRouteSet>>;

pub type EffectiveRouteSetTable =
    ParentMap<EffectiveRouteSetKey, Arc<EffectiveRouteSet>>;
```

or equivalent `OrderedMap`/budgeted structures when immutable indexing is more appropriate.

The exact value indirection (`Arc` versus inline compact record) remains an optimization decision.

---

# 12. `CallableSignatureTable` can adapt cleanly—once identity is fixed

The current signature table already supports:

- source-local overlays;
- parent tables;
- artifact-frozen signatures;
- owner→callable indexes;
- module→callable indexes.

Its main blocker is simply that two same-selector declarations currently have the same `CallableId`.

Once source callable identity becomes:

```text
entry + local source-callable ID
```

the existing table architecture can naturally hold:

```text
parse(_ Int)
parse(_ Text)
```

as separate canonical signatures.

This means the architecture does **not** need a second “pre-route signature database.”

It should instead preserve:

```text
CallableSignatureTable
    = source callable signature authority

DeclaredRouteSet
    = admitted grouping of those source signatures
```

That is cleaner.

---

# 13. The surface-level `callable_signatures: Selector -> CallableSignature` must disappear as authority

Current `MemberSurface` still has both:

```text
callables_by_selector: Selector -> CallableId
callable_signatures:   Selector -> CallableSignature
```

Those are inherently single-arm representations.

The route migration should replace their authoritative role with:

```text
routes_by_selector: Selector -> RouteSurfaceEntry
```

while the canonical full source signatures remain in `CallableSignatureTable`.

If compatibility views are temporarily retained, the specification should constrain them:

```text
legacy single-callable projection exists only when
the entry has exactly one unconditional arm
```

A multi-arm entry must never be projected by arbitrarily choosing an arm.

---

# 14. `build_effective_surface` is still the right seam, but the spec oversimplifies its responsibilities

The architecture correctly identifies `build_effective_surface` as the aggregation seam. typed-dispatch-architecture

The source audit confirms that.

However, current `build_effective_surface` does substantially more than resolve selector conflicts.

It maintains or contributes to:

```text
effective callable definitions
native anchors
conditional inherent members
stored-property/accessor relationships
diagnostics
primary/inherent precedence
```

Current selector uniqueness is enforced through:

```rust
reserved_selectors:
    HashMap<(DispatchSide, Selector), EffectiveMemberOrigin>
```

A route migration cannot simply replace this with a minimal `RouteSetBuilder` and ignore the other products.

## 14.1 Recommended accumulator

The design should become closer to:

```rust
enum EffectiveEntryAccumulator {
    Route(EffectiveRouteAccumulator),
    NonCallable(EffectiveMemberOrigin),
}

struct EffectiveRouteAccumulator {
    entry: DispatchEntryId,

    arms: Vec<RouteArmCandidate>,

    // Existing side products retained per contribution.
    definitions: Vec<EffectiveCallableDefinition>,
    native_anchors: Vec<NativeAnchorCandidate>,
    conditional: Vec<ConditionalArmCandidate>,
}
```

After certification:

```text
arm candidate
    → RouteArmId
    → RouteArm
    → exact body definition
```

The current side products should be keyed at **arm/source-callable granularity**, not selector granularity where that becomes ambiguous.

---

# 15. Native method anchors must be audited for arm multiplicity

This follows directly from the previous finding.

Any existing code that says, conceptually:

```text
owner + side + selector → native anchor
```

becomes ambiguous after typed routes.

The architecture specification should add a rule:

> Native executable bindings are arm-level implementation facts. A multi-arm selector may have zero, one, or several native arms, and native-anchor identity must not collapse them by selector.

This applies equally to intrinsic/native implementations and source bodies.

---

# 16. Conditional inherent members need an explicit route-instantiation model

The current compiler already has sophisticated conditional-inherent dispatch machinery. The proposed architecture is correct to reuse `InherentImplSpecialization` rather than invent another guard language.

But current lowering still projects a conditional invocation to one callable:

```rust
pub struct ConditionalInvocationSpec {
    pub callable: CallableId,
    pub declaring_owner: DeclarationId,
    pub side: DispatchSide,
    pub call_environment_recipe: ...,
}
```

[`semantic_lowering.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-core/src/modules/semantic_lowering.rs#L571-L582)

With typed routes, the conditional step may determine **which subset of arms is active**, not one final callable.

That strengthens the earlier proposal for a route template/instantiation distinction:

```text
EffectiveRouteTemplate
    = full symbolic contribution set

receiver specialization
    + conditional evidence
        ↓

InstantiatedEffectiveRoute
    = active arm subset
```

This should be made explicit in the architecture rather than leaving `EffectiveRouteSet(receiver, entry)` as an opaque potentially duplicated object.

---

# 17. The current receiver resolver should be extended, not replaced

`SurfaceDispatchResolver` is already a substantial authority. It owns:

- declaration surfaces via `ParentMap`;
- conditional member sets;
- receiver type→declaration mapping;
- inherent impl domains;
- module/declaration indexing;
- frozen import reconstruction.

The proposed architecture correctly says it should remain receiver-resolution authority.

The source audit suggests tightening the rule:

> `SurfaceDispatchResolver` must locate a precomputed/effectively composed **route entry**. It must not assemble inherited arms or solve argument specificity on the hot resolution path.

This gives:

```text
receiver/static specialization
        ↓
SurfaceDispatchResolver
        ↓
ResolvedRouteEntry
        ↓
RouteApplication
        ↓
arm selection
```

rather than:

```text
receiver lookup
    mixed with
inheritance composition
    mixed with
argument specificity
```

This is both cleaner and faster.

---

# 18. `SemanticSnapshot` should gain route authority, but through existing snapshot conventions

The current `SemanticSnapshot` is already the immutable shared authority for:

- `TypeStore`;
- surfaces;
- dispatch;
- callable signatures;
- callable definitions;
- hierarchy;
- trait/conformance products;
- data/enum products;
- source-free artifact state;
- module function tables.

So the architectural decision to place semantic route authority there is correct.

But the specification should add route products in repository-native form:

```rust
pub struct SemanticSnapshot {
    ...

    pub route_binders: Arc<RouteBinderTable>,
    pub route_arms: Arc<RouteArmTable>,
    pub declared_route_sets: Arc<DeclaredRouteSetTable>,

    // Possibly templates + instantiations rather than one monolithic table.
    pub effective_route_templates:
        Arc<EffectiveRouteTemplateTable>,

    pub inheritance_policies:
        Arc<InheritancePolicyTable>,

    pub sealed_hierarchies:
        Arc<SealedHierarchyTable>,
}
```

The snapshot's **source-free completeness test** must also be updated. It currently explicitly checks whether all canonical source-free products required by artifact-loaded compilation are available.

Typed dispatch must become part of that contract:

```text
source-free snapshot is incomplete if it cannot
reconstruct route arm contracts,
route surfaces,
hierarchy closure,
route applications required by compilation,
or route reflection metadata
```

This belongs in the normative artifact architecture.

---

# 19. Route relation integration is one of the specifications' strongest existing decisions

The source confirms that `types::relation` already provides exactly the right execution discipline:

```rust
check_subtype_bounded(
    store,
    hierarchy,
    sub,
    sup,
    &mut QueryBudget,
    &CancellationToken,
)
```

[`types/relation.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-semantic/src/types/relation.rs#L338-L352)

The engine preserves:

```text
Proven
Refuted
Blocked
DynamicBoundary
Cancelled
BudgetExceeded
InternalFailure
```

rather than flattening unresolved states into false.

That directly supports the architecture's:

```text
Unknown != Disjoint
```

rule. typed-dispatch-architecture

### Required specification refinement

`route_relation.rs` should be described as an **adapter/composition layer over the canonical relation engine**, not another relation implementation.

For example:

```rust
check_route_pack_subtype_bounded(...)
    // decomposes pack semantics
    // delegates every type relation to check_subtype_bounded

check_route_pack_overlap_bounded(...)
    // derives overlap only from canonical relation facts

compute_route_pack_meet_bounded(...)
    // canonical type construction + canonical relation verification
```

No route-specific shortcut may convert `Blocked` or an open-world absence into disjointness.

---

# 20. Route relations should adopt the existing observability/budget architecture

The current relation engine already records performance counters such as subtype checks and relation steps.

Typed-route operations should add corresponding observability rather than inventing a separate diagnostics mechanism:

```text
RouteRelationPairs
RouteOverlapChecks
RouteMeetComputations
RouteCoherencePairs
RouteCoverageRegions
RoutePlanNodes
```

This matters because the research report explicitly leaves pairwise-coherence scalability and planner representation crossovers as empirical questions. research-report-typed-route-set…

The architecture should require observability from the beginning.

---

# 21. Trait/conformance dispatch is the largest missing semantic integration

This is the most important semantic omission I found.

The current compiler has a sophisticated trait-dispatch subsystem. It does **not** simply convert every conformance member into an ordinary method surface.

Current `TraitDispatchSelection` contains:

```rust
pub struct TraitDispatchSelection {
    ...
    pub requirement: TraitRequirementId,
    pub callable: Option<CallableId>,
    pub signature: CallableSemanticSignature,
    pub evidence_fingerprint: ProductFingerprint,
    pub evidence: GenericConformanceEvidence,
    pub selection: RequirementSelectionTemplate,
    ...
}
```

[`trait_dispatch.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-semantic/src/trait_dispatch.rs#L396-L412)

And convergence identity includes:

```rust
ConformanceCallable(CallableId)
TraitDefault { callable: CallableId, ... }
Inherent(CallableId)
ConditionalInherent { callable: CallableId, ... }
```

[`trait_dispatch.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-semantic/src/trait_dispatch.rs#L377-L394)

Once a single selector can represent several arms, this is no longer always sufficient.

---

# 22. Trait requirement satisfaction must be specified in terms of route subtyping

The architecture already defines route-set subtyping abstractly. typed-dispatch-architecture

The implementation design now needs to connect that directly to traits.

Suppose a trait requires:

```telos
trait Parser {
    parse(_ value: Value) -> Result
}
```

and an implementation provides a route family that collectively covers `Value`.

The conformance checker must answer:

```text
Does implementation route set P
subtype / satisfy requirement route contract Q?
```

not:

```text
Which single CallableId has selector parse(_)?
```

Therefore the spec should define:

```rust
enum RequirementSelectionTemplate {
    ...

    ConformanceRoute {
        entry: DispatchEntryId,
        route: DeclaredOrEffectiveRouteRef,
    },

    TraitDefaultRoute {
        entry: DispatchEntryId,
        route: ...,
    },
}
```

where appropriate.

A trait requirement can still resolve to an exact arm if its contract proves one arm sufficient, but that should be a derived optimization.

---

# 23. Trait dispatch convergence must use route-semantic identity

Current convergence deduplicates candidates partly by `CallableId`.

Under typed routes, convergence should use something like:

```rust
pub enum TraitDispatchConvergenceKey {
    ExactArm(RouteArmId),

    RouteEntry {
        entry: DispatchEntryId,
        contract: RouteContractFingerprint,
    },

    ConditionalRoute {
        entry: DispatchEntryId,
        applicability: ProductFingerprint,
        contract: RouteContractFingerprint,
    },

    DataComponent(DataComponentId),
}
```

Otherwise two independently reached trait requirements that converge on the same route set can appear spuriously different—or two different arms under one selector can appear spuriously identical depending on how `CallableId` is changed.

This should be explicitly added to `typed-dispatch-architecture.md`.

---

# 24. Trait surfaces themselves may need route-aware requirement entries

Current trait surface artifacts name:

```text
requirement
callable
signature
```

If Telos permits repeated typed declarations under a trait selector, then the trait surface must itself become:

```text
selector entry
    → requirement route contract
```

rather than one requirement callable.

Even if the first implementation cut intentionally disallows multi-arm trait declarations, the architecture must say so explicitly.

At present there is an ambiguity between:

```text
ordinary method route sets
```

and:

```text
trait requirement route sets
```

The source architecture makes that ambiguity consequential.

This deserves a dedicated specification subsection before implementation.

---

# 25. The query architecture in the artifact specification is currently out of sync with `next`

This is another major spec correction.

The attached artifact architecture recommends persistence categories resembling:

```text
ValueAndEvidence
EvidenceOnly
SessionOnly
```

and proposes a list of route query keys. artifacts-and-incrementality

The actual current compiler uses a different model.

`CanonicalQueryPersistence` is:

```rust
pub enum CanonicalQueryPersistence {
    EligibleStructural,
    OpenWorld,
    Unsupported,
}
```

and product location is **independently** classified through `QueryProfileSupport`.

There is also an independent canonical root requirement.

See [`telos-semantic/src/artifact/query_policy.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-semantic/src/artifact/query_policy.rs#L10-L24).

This distinction is architecturally important:

```text
Where is a product represented?
        ≠
Can a query result be reused?
        ≠
Must it survive as a compiler-image root?
```

The typed-route artifact spec should adopt this model.

---

# 26. Every new route query needs **three classifications**

For each new query kind, the specification should require:

```text
1. product location
   QueryProfileSupport

2. reuse semantics
   CanonicalQueryPersistence

3. compiler-image root requirement
   CanonicalQueryRootRequirement
```

For example, a reasonable initial classification is:

| Route query/product | Product location | Persistence | Root status |
|---|---|---|---|
| `RouteArmContract` | Semantic world | `EligibleStructural` | required/optional depending ownership |
| `DeclaredRouteSet` | Semantic world | `EligibleStructural` | likely required for exported/current source entries |
| `EffectiveRouteSet` | Semantic world or reconstruction | **OpenWorld** unless composition basis is closed and validated | generally not unconditional root |
| `RouteCoherence` | semantic evidence | depends on exact closed dependency basis | optional reusable evidence |
| `RouteCoverage` | query/executable dependency | site/world dependent | likely not universal root |
| `RouteSubtype` | query evidence | composition dependent | usually not root |
| `ReceiverDomain` | semantic hierarchy product | structural if final/sealed evidence is canonical | optional/required by exported assumptions |
| `DispatchPlan` | executable artifact | not semantic-query persistence | not semantic root |

The exact classifications should be ratified after implementing the wire model, but the specification must use the **current taxonomy**.

---

# 27. `ModuleBehaviorRoute` should probably remain an exact query, not become a persisted query root

Current query keys already include:

```text
ModuleBehaviorCatalog(ModuleId)
ModuleBehaviorRoute(ModuleId, Selector)
```

That is exactly the granularity typed module routes need.

But current policy explicitly classifies both as:

```text
Unsupported
```

for canonical query persistence.

The module-world/semantic-world artifacts carry the durable authority separately.

This is not necessarily a defect.

The revised artifacts spec should therefore say:

> Extend the value returned by `ModuleBehaviorRoute` from one callable route to a route-set entry, but do not assume the query itself becomes a reusable query-image root. Durable route semantics may live in the semantic-world record while the exact query is reconstructed against that authority.

That fits the current architecture much better.

---

# 28. The query enum is exhaustive and route additions are expensive by design

Current tests assert that **all 48 query kinds** have explicit persistence classifications.

Typed dispatch additions therefore require synchronized changes to:

```text
db/key.rs
db/product.rs
db/query.rs
db/fingerprint.rs
artifact/query_policy.rs
telos-compiler-artifact/src/query.rs
query-image schema/version
tests asserting exhaustive query classifications
```

This should be in the required code-product table.

Adding a query enum entry is not a local change.

---

# 29. The existing dependency precision is exactly what route queries should copy

The artifact specification's desire for exact selector dependencies is correct and matches the repository.

The route query graph should avoid:

```text
caller
    → whole module surface
```

and use:

```text
caller
    → exact effective entry
    → exact contributing route contracts
    → exact relation/hierarchy facts consumed
```

That preserves the intended body-edit behavior:

```text
body-only edit
    → body product red

route contract fingerprint unchanged
    → route set green
    → coherence green
    → caller coverage green
```

This remains one of the strongest parts of the proposed architecture. The current repository is already built to support it.

---

# 30. Diagnostic provenance and semantic fingerprints must remain separate

The current query products already often carry:

```text
semantic product
+
diagnostics
```

without making presentation diagnostics semantic authority.

Typed-route coherence should follow that pattern.

For example:

```rust
pub struct RouteCoherenceProduct {
    pub certificate: Arc<RouteCoherenceCertificate>,
    pub diagnostics: Arc<[SemanticDiagnostic]>,
}
```

with:

```text
certificate fingerprint
    excludes source presentation movement

diagnostics
    retain arm ranges/provenance
```

This is more repository-conformant than embedding source ranges in route certificate identity.

---

# 31. Inheritance policy is genuinely new and should remain separate from member finality

Current `HierarchyEdgeProduct` is effectively:

```rust
pub struct HierarchyEdgeProduct {
    pub class_decl: DeclarationId,
    pub super_decl: Option<DeclarationId>,
    pub diagnostics: Vec<SemanticDiagnostic>,
}
```

There is no current class-level `Final/Sealed/Open` semantic policy in that product.

Member finality exists elsewhere—the current callable semantic artifact added `is_final` in semantic-world V13—but that is not receiver hierarchy closure.

Therefore the proposed:

```rust
pub enum InheritancePolicy {
    Final,
    Sealed,
    Open,
}
```

is a real new semantic fact and should not be collapsed into current member finality.

The spec is right on this point.

---

# 32. But the hierarchy specification needs a migration rule for current source semantics

Until Telos has canonical source semantics for final/sealed class hierarchies:

```text
every ordinary class must conservatively produce Open
```

unless a kernel/intrinsic declaration is explicitly known closed by another ratified semantic authority.

The compiler must not infer:

```text
no current subclass
    ⇒ Final
```

or:

```text
whole current package visible
    ⇒ Sealed
```

This is exactly the negative/open-world distinction emphasized by the comparative research. research-report-typed-route-set…

---

# 33. Lowering integration should use the existing `ModuleLoweringSemantics` pattern

The proposed specification says to add route invocation maps to `ModuleLoweringSemantics`.

That is correct, but it can now be much more concrete.

Current lowering already has:

```rust
pub struct ModuleLoweringSemantics {
    ...
    pub bilateral_plans:
        BTreeMap<SourceRange, Arc<BilateralDispatchPlan>>,

    pub conditional_invocations:
        BTreeMap<LoweringSite, ConditionalInvocationSpec>,

    pub trait_invocations:
        BTreeMap<LoweringSite, TraitInvocationSpec>,

    pub detached_methods:
        BTreeMap<CallableId, DetachedMethodSpec>,

    pub resolved_invocations:
        BTreeMap<LoweringSite, ResolvedInvocationSpec>,
}
```

[`semantic_lowering.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-core/src/modules/semantic_lowering.rs#L781-L848)

And the bilateral-plan comment already states the exact desired philosophy:

> Lowering executes the plan; it does not rediscover candidate viability, preference, or result rules.

[`semantic_lowering.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-core/src/modules/semantic_lowering.rs#L801-L806)

Typed routes should copy this architecture.

---

# 34. Add a route-specific lowering site instead of overloading `ResolvedInvoke`

Today `ResolvedInvoke` assumes an exact executable target:

```rust
pub struct ResolvedInvocationSpec {
    pub target: ExecutableInvocationTarget,
    pub arity: u8,
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
}
```

[`semantic_lowering.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-core/src/modules/semantic_lowering.rs#L762-L769)

And module-function projection currently starts from:

```rust
expression.callable
```

which assumes one statically selected callable.

That cannot represent a selecting route send.

I recommend making the distinction explicit:

```rust
enum LoweringSiteKind {
    ...
    ResolvedInvoke,  // exact callable/arm
    RouteInvoke,     // route application
}
```

with:

```rust
pub struct RouteInvocationLoweringSpec {
    pub application: Arc<RouteApplication>,
    pub strategy: SendDispatchStrategy,
    pub call_environment: RouteCallEnvironmentRecipe,
}
```

When semantic checking proves an exact arm:

```text
RouteInvoke
    → planner returns Direct
    → may lower through existing exact resolved invocation path
```

But semantic analysis should not have to lie and populate `expression.callable` for a genuinely selecting call.

---

# 35. `RouteApplication` belongs on expression analysis, not just in lowering

The existing checker expression analysis already carries semantic facts such as:

```text
callable
conditional_dispatch
trait dispatch
bilateral_dispatch
knowledge/result
```

A multi-arm send needs:

```rust
pub route_application:
    Option<Arc<RouteApplication>>
```

or equivalent canonical attachment.

Then lowering becomes a projection:

```text
ExpressionAnalysis.route_application
        ↓
ModuleLoweringSemantics.route_invocations
        ↓
DispatchPlanner
```

This is more consistent than reconstructing a route application during lowering.

---

# 36. The current `ExecutableSemanticPool` is the correct storage seam for plans

The VM already has a typed executable-semantic pool containing:

- enum/data specs;
- call-environment recipes;
- conditional invocations;
- associated targets;
- family descriptors;
- trait invocation products;
- caches indexed separately from the instruction stream.

That is exactly where relocated route plans should go.

A likely extension is:

```rust
pub struct ExecutableSemanticPool {
    ...

    pub route_plans: Vec<ExecutableDispatchPlan>,
    pub route_heads: Vec<ExecutableRouteHeadSpec>,
    pub route_invocations: Vec<ExecutableRouteInvocation>,
    pub route_caches: Vec<RouteSelectionCache>,
}
```

Then bytecode can carry a compact index.

This is preferable to hanging rich route graphs directly off bytecode instructions.

---

# 37. A single route opcode is compatible with the current bytecode architecture

The current bytecode already has specialized semantic invocation forms:

```text
Invoke
InvokeSpecialized
InvokeTraitSelected
InvokeConditional
InvokeResolvedAssociated
TryInvokeExact
...
```

The typed-route architecture should avoid multiplying those further.

A good target is conceptually:

```rust
InvokeRoute {
    arity: u8,
    invocation: u32,
}
```

where:

```text
invocation
    → ExecutableSemanticPool
    → Direct / Selecting / VirtualSelecting / Dynamic plan
```

Or the compiler may reuse an existing resolved-invocation mechanism if that can encode the strategy cleanly.

The specification should prescribe **one compact planned-dispatch boundary**, not a large opcode family.

---

# 38. The runtime cache spec needs to respect a current memory-design principle

Current `Chunk` deliberately maintains separate:

```rust
caches:  Vec<Cell<Option<InlineCache>>>
gcaches: Vec<Cell<Option<GlobalCache>>>
```

and comments explicitly explain why: merging them into one wider union would make every site pay for the wider representation.

That principle should be carried into typed routes.

Do **not** widen:

```rust
InlineCache
```

into a universal:

```rust
enum EverythingDispatchCache {
    Method(...),
    Route(...),
    Dynamic(...),
    Conditional(...),
    ...
}
```

at every bytecode slot.

Instead:

```text
ordinary Invoke
    → existing tiny monomorphic InlineCache

InvokeRoute
    → route invocation index
    → route-specific cache table
```

This preserves the single-arm hot path and avoids memory inflation for ordinary instructions.

---

# 39. Current inline-cache invalidation shows exactly why immutable worlds are useful

Current `InlineCache` is:

```rust
pub struct InlineCache {
    pub class: ClassId,
    pub method: ObjRef,
    pub version: u64,
}
```

[`chunk.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-core/src/chunk.rs#L425-L435)

The VM has one global:

```rust
world_version: u64
```

which increments whenever **any** method is installed.

[`vm/mod.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-core/src/vm/mod.rs#L374-L380)

A cache hit requires:

```rust
slot.class == receiver_class
&&
slot.version == self.world_version
```

[`vm/dispatch.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-core/src/vm/dispatch.rs#L1680-L1690)

This means one unrelated method mutation globally invalidates every method IC.

The proposed immutable `DispatchWorld` architecture is therefore not speculative overengineering. It addresses an actual scalability limitation in the current VM.

---

# 40. But the specification must distinguish the current `world_version` from future `DispatchWorldId`

The current counter is:

```text
global mutation epoch
```

The proposed world identity is:

```text
identity of one immutable behavior snapshot
```

They are related but semantically different.

Add an explicit rule:

> `VM.world_version` is a legacy cache-invalidation epoch and must not be treated as the semantic identity of a dispatch world. Migration may initially map each published immutable world to a monotonically increasing runtime ID, but no ordering/arithmetic over that ID has semantic meaning.

This prevents implementation shortcuts from accidentally making:

```text
world 18 > world 17
```

mean semantic extension/subtyping.

---

# 41. The immutable-world architecture is a **major VM authority migration**

Current live method authority is still:

```rust
ClassObject.methods
ClassObject.rest_methods
ClassObject.base_names
```

and methods are installed through mutation.

`install_method_binding` literally does:

```rust
self.heap.class_mut(target_class).add_method(...);
...
self.world_version += 1;
```

[`vm/dispatch.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-core/src/vm/dispatch.rs#L655-L666)

Therefore the runtime spec should stop presenting immutable worlds as though they are mainly an additional table.

The migration is:

```text
CURRENT

ClassObject.methods
    = live behavior authority

world_version
    = global invalidation epoch


TARGET

DispatchWorld.class_tables
    = live behavior authority

ClassObject methods
    = bootstrap builder / compatibility mirror only

world publication
    = behavior update authority
```

That should be described as an explicit architectural transition.

---

# 42. Every dispatch path must migrate together

The audit found direct method-table/hierarchy lookup in several paths beyond ordinary sends.

The immutable-world architecture must cover all of them.

At minimum:

```text
ordinary Invoke
rest-family fallback
doesNotUnderstand
super sends
dynamic packed sends
trait witness dynamic override
exact executable-callable resolution
method/family reflection capture
conditional sends
bilateral direct/reflected candidate resolution
proxy/interception forwarding
```

For example, `super` currently calls `lookup_method_in_hierarchy` directly, and trait witness override does likewise.

If ordinary sends use the captured world but `super` or trait dispatch consult mutable class dictionaries, `WORLD-ONE-SEND` is violated.

This needs to become a runtime-spec conformance checklist.

---

# 43. Exact arm invocation requires a new executable authority

This is a particularly important implementation requirement.

Current code can often resolve an executable `CallableId` by:

```text
owner class
+
selector
→ lookup_method_in_hierarchy
```

That works only because one selector means one method.

Once the dictionary contains:

```text
parse(_)
    → RouteHead
```

the selector no longer identifies an exact body.

Therefore an exact `RouteArmId` must map directly to executable code.

I recommend making this explicit in `DispatchWorld`:

```rust
pub struct DispatchWorld {
    ...

    pub route_heads:
        Box<[RuntimeRouteHead]>,

    pub arm_bindings:
        FrozenMap<RouteArmRuntimeId, ExecutableArmBinding>,
}
```

or make each route head contain all arm bindings and provide a separate exact-arm index.

### Normative rule

> No exact-arm invocation path may recover an arm executable by performing selector lookup.

This affects:

- reflected exact `Method`;
- trait selected arms;
- direct-bind lowering;
- `super`-independent arm reflection;
- frozen method families;
- proxy exact-arm hooks.

This should be a new explicit invariant.

---

# 44. Multiple method objects with one selector are fine—only one is dictionary-visible

The VM can still allocate ordinary `MethodObject`s for each source arm.

For:

```text
parse(Int)
parse(Text)
```

the heap may contain:

```text
MethodObject arm A
MethodObject arm B
```

both carrying the same source selector.

But the class behavior table contains only:

```text
parse(_) → RouteHead #7
```

and the head owns/references:

```text
arm 0 → MethodObject A
arm 1 → MethodObject B
```

This is a natural migration from the existing runtime.

It also preserves the specification's rule that route heads are not reflective methods.

---

# 45. Current `ClassObject::add_method` mutation discipline is already fragile

The current code contains comments/tests noting that `ClassObject::add_method` itself does **not** increment `world_version`; callers are responsible for an adjacent increment.

That is already a hazard.

The immutable-world spec should prohibit any analogous two-step publication protocol.

Candidate publication should be one API:

```rust
publish_dispatch_world(candidate)
```

not:

```text
mutate table
then
remember to increment epoch
```

This is another concrete reason to make `DispatchWorld` the authority rather than layering route metadata on mutable class dictionaries.

---

# 46. World capture should not normatively require `Rc::clone()` per send

The attached runtime design sketches a lease with a cloned world reference. That is semantically convenient.

Given the current VM architecture—single VM ownership, `Copy` call frames, cooperative fibers—it would be unwise to make reference-count operations on every send a semantic requirement.

The spec should say:

```text
one send pins one dispatch world
```

but leave representation open:

```text
WorldId in call frame
VM-managed epoch
arena index
non-owning pointer under active-world retention
Rc/Arc where appropriate
```

The earlier architecture should therefore be amended with a **representation-free world lease invariant**.

---

# 47. World capture timing relative to argument evaluation needs explicit closure

This is one area where I would not finalize implementation yet.

Current ordinary call bytecode runs after argument expressions have already been evaluated and placed on the stack.

The future semantic rule says one send captures one world, while nested sends during argument evaluation may capture other worlds.

The exact answer to:

```text
capture before argument evaluation?
or
capture after argument evaluation, immediately before target dispatch?
```

must be normatively specified.

It affects observable REPL/live-publication behavior.

The runtime architecture currently leaves this slightly open. This should be settled before immutable-world implementation because it determines whether the compiler needs an earlier world-capture operation or whether `InvokeRoute` can capture at execution time.

---

# 48. Module-function lowering currently exposes another identity collision

The current source-free module-function lowering discovers source functions and creates `DetachedMethodSpec`s keyed by `CallableId`.

It currently assumes:

```text
one selector
→ one module function callable
```

and verifies that against `module_function_tables`.

With typed module functions, multiple source bodies under one selector require:

```text
SourceCallableId A
SourceCallableId B
```

and one semantic:

```text
DispatchEntryId
```

Therefore:

```rust
detached_methods:
    BTreeMap<SourceCallableId, DetachedMethodSpec>
```

remains a good architecture once source callable identity is split.

A `RouteArm` then maps to the corresponding detached source callable executable.

---

# 49. One-arm lowering can and should remain exactly on the existing path

This repository evidence makes the zero-overhead single-arm requirement even stronger.

Current `ResolvedInvocationSpec` and ordinary `Invoke` path are already simple and optimized.

An unconditional one-arm route should ultimately compile back into:

```text
existing resolved/direct method path
```

rather than:

```text
RouteHead
→ one-node plan
→ arm lookup
→ method
```

The route semantic model can be uniform without making runtime representation uniform.

This should remain a hard acceptance invariant. The research report likewise identifies single-arm bypass as a hard requirement. research-report-typed-route-set…

---

# 50. The planner should reuse existing compiled type-test semantics

The current lowering layer already receives certified type-test operations:

```rust
type_tests:
    BTreeMap<SourceRange, TypeTestLoweringSpec>
```

with a strong comment that the compiler does not re-derive membership.

That is highly relevant to route planning.

The planner should consume the same runtime membership compiler/representation used by ordinary `is`/type tests.

The spec's:

```text
PLAN-NO-SECOND-RELATION
```

should be strengthened to say:

> Route runtime predicates reuse the canonical type-test lowering/runtime authority already used by certified type tests. Route planning may specialize a test representation but must not define another membership semantics.

---

# 51. Current artifact allocation budgeting should be incorporated explicitly

The repository now consistently decodes artifacts through cumulative `AllocationBudget`s.

Both module-world V8 and semantic-world V15 use budgeted decoding.

That means route artifact design needs explicit limits for at least:

```text
route-arm records
route sets
pair evidence
sealed hierarchy descendants
coverage region nodes if persisted
dispatch plan nodes
predicate records
portable assumptions
```

These should feed existing validation limits and allocation budgets.

The route spec's concern for compact evidence should therefore become an artifact requirement, not just a performance recommendation.

---

# 52. Semantic-world route records should be packed/indexed, but not at the expense of current validation conventions

My previous analysis recommended indexed/lazy metadata. That remains good advice.

The repository audit refines it:

- wire records should remain versioned and strongly validated;
- stable references should be dictionary/index-coded where the current artifact format supports it;
- decode must charge every allocation;
- frozen semantic imports should use `BudgetedSortedMap` / `OrderedMap` / `ParentMap`;
- no source-free product should require the source AST.

The important change is **integration with the existing artifact discipline**, not introducing a new general metadata store.

---

# 53. `DeclarationSurfaceRecordV1` must become route-aware

Current semantic-world declaration surfaces contain:

```rust
pub struct DeclarationSurfaceRecordV1 {
    pub declaration: StableDeclarationRef,
    pub instance_callables: Vec<DispatchCallableFactV1>,
    pub class_callables: Vec<DispatchCallableFactV1>,
    ...
}
```

[`semantic/world.rs`](https://github.com/telos-lang/telos/blob/670be33f2866eb512e8804f2260a2a579b901377/telos-compiler-artifact/src/semantic/world.rs#L1813-L1821)

This is the exact artifact row that cannot survive multi-arm selectors unchanged.

V16 should instead encode something equivalent to:

```rust
pub struct DispatchRouteEntryV1 {
    pub entry: StableDispatchEntryRef,
    pub route_set: StableRouteSetRef,
    pub visibility: ...,
    pub finality: ...,
    pub route_type: StableTypeRef,
}

pub struct DeclarationSurfaceRecordV2 {
    pub declaration: StableDeclarationRef,
    pub instance_routes: Vec<DispatchRouteEntryV1>,
    pub class_routes: Vec<DispatchRouteEntryV1>,
    ...
}
```

One-arm legacy rows can be lifted into one-arm route records when reading old schema versions.

---

# 54. Do not serialize effective runtime worlds into semantic artifacts

The current source architecture reinforces the existing specification here.

`.telosc` should carry:

```text
semantic route contracts
owned contributions
stable type/hierarchy facts
portable executable plans/assumptions where applicable
```

not:

```text
ClassId
ObjRef
route head heap index
world_version
InlineCache
PIC contents
```

The artifact/runtime boundary in the proposed architecture is correct and should remain.

---

# 55. Reclassify effective route sets carefully: they are not all equally persistent

One place where the current artifact spec should become more conservative is `EffectiveRouteSet`.

An effective set may depend on:

- imported/open conformance contributions;
- inherited members;
- receiver specialization;
- conditional impl evidence;
- world/link composition.

That resembles the repository's existing `OpenWorld` query family more than a universally reusable structural record.

Therefore the spec should distinguish:

```text
DeclaredRouteSet
    owned structural contribution
    highly portable

EffectiveRouteTemplate
    may be portable only with complete composition/dependency basis

InstantiatedEffectiveRoute
    receiver/world-relative derived product
    often reconstructed

RouteCoherenceEvidence
    reusable only when all dependency fingerprints validate
```

This is safer than declaring all effective sets `ValueAndEvidence`.

---

# 56. A revised route query graph

I recommend changing the query architecture to something like:

```text
SourceCallableSignature(SourceCallableId)
        ↓
RouteArmContract(SourceCallableId)
        ↓
DeclaredRouteSet(DispatchEntryId)
        │
        ├── hierarchy contribution
        ├── explicit/inherent contributions
        ├── trait/conformance contribution products
        └── conditional applicability contracts
        ↓
EffectiveRouteTemplate(ReceiverOwner, Entry)
        ↓
RouteCoherence(TemplateFingerprint)
        │
        ├── RouteSubtype(...)
        │
        └── RouteInstantiation(receiver specialization)
                    ↓
              RouteCoverage(A, G)
                    ↓
              RouteApplication
                    ↓
              lowering semantic input
                    ↓
              DispatchPlan
```

The distinction between:

```text
template
instantiation
application
```

would materially reduce duplication for generic receivers.

---

# 57. This template/instantiation split is even more justified by current runtime generic specialization

The current VM and semantic lowering already distinguish closed recipes from generic template recipes in places such as data/variant descriptor caching.

For generic templates, the VM deliberately avoids caching one specialization globally because successive invocations may have different applied types.

That same pattern should inform routes:

```text
route template
    shared

exact receiver generic specialization
    instantiated/cacheable separately
```

This is a repository-native precedent for the architectural change.

---

# 58. Public route contract and executable body should remain independent products

The attached artifacts spec is strong on body/contract fingerprint separation. artifacts-and-incrementality

The audit reinforces it.

Current compiler architecture already distinguishes:

```text
CallableSignature
CallableBody
CheckedStaticBody
Effective definitions
Lowering
```

Typed route contracts should therefore be built entirely from:

```text
signature
entry metadata
generic binder
applicability
visibility/finality
```

unless a truly body-derived result type is part of semantic authority.

Body edits must not poison route-set fingerprints by convenience.

---

# 59. Planner representation should not be placed in `SemanticSnapshot`

This remains correct.

The repository already draws the relevant boundary:

```text
SemanticSnapshot
    canonical semantic authority

ModuleLoweringSemantics
    semantic-to-executable projection

ExecutableSemanticPool
    VM-facing typed side tables
```

A `DispatchPlan` belongs on the latter two sides, not the snapshot.

The architecture should explicitly map onto these existing types instead of describing only abstract “lowering products.”

---

# 60. The direct-binding assumptions should integrate with current executable artifact validation

Current `telos-core/src/artifact/validate.rs` and the executable artifact subsystem have recently grown considerably.

Portable direct-binding assumptions should therefore be treated as **executable semantic validation records**, not part of general semantic-world route identity.

Conceptually:

```rust
PortableDispatchAssumption {
    route_contract,
    sealed_hierarchy,
    final_entry,
    selected_arm_basis,
}
```

belongs beside the executable module that depends on it.

Candidate world publication then validates loaded assumptions against the candidate semantic world.

This remains a good part of the attached architecture. artifacts-and-incrementality

---

# 61. Loaded-code assumptions should be reverse-indexed

The repository audit makes one scalability requirement more concrete.

If candidate world publication must ask:

```text
Does this changed route invalidate any loaded code?
```

then it cannot linearly scan every loaded assumption forever.

The runtime architecture should require an inverse index:

```text
StableDispatchEntryRef
    → loaded assumptions that depend on it

Hierarchy root
    → loaded sealed-domain assumptions

Route contract
    → direct bindings / static result assumptions
```

Candidate validation then processes only the delta closure.

This should be added to `runtime-and-worlds.md`.

---

# 62. Reflection/family capture must migrate from live class dictionaries

Current runtime family capture walks the live method dictionaries.

Under immutable worlds, the source of truth must become:

```text
captured DispatchWorld
    → route entry
    → route arm list
```

not:

```text
current ClassObject.methods
```

This is particularly important because a frozen `MethodFamily` is supposed to remain a snapshot across later publication.

The spec already says that semantically; the implementation audit identifies the concrete code path that must change.

---

# 63. Frozen family snapshots should avoid pinning unrelated world state

My previous memory-efficiency recommendation still applies.

Once immutable worlds exist, a frozen method family need not necessarily retain the entire world if it can retain:

```text
exact frozen arm bindings
route contract
reflection metadata
```

That avoids retaining all class tables and methods from an obsolete world just because one small reflective object survives.

This is an implementation optimization, not a semantic spec requirement, but the runtime spec should explicitly permit it.

---

# 64. Specificity and coherence representation should be written as abstract products, not `Box`-heavy prescriptions

The current architecture sketches:

```rust
RouteSpecificityGraph {
    canonical_arms: Box<[RouteArmId]>,
    edges: Box<[(u16, u16)]>,
}
```

and proof arrays.

Given the existing repository's allocation budgeting and frozen-map infrastructure, the normative document should avoid implying that these exact heap structures are required.

The semantic requirement is:

```text
canonical arm order
immediate specificity relation
pairwise coherence evidence
monotonicity evidence
runtime-testability evidence
```

Implementation may use:

```text
route-local arm indices
packed edges
bit matrices
sparse side evidence
interned relation products
```

This leaves room for the memory improvements identified in the previous analysis.

---

# 65. One especially useful optimization: route-local arm indices

Once an effective route has canonical arm order:

```text
0, 1, 2, ... n-1
```

its internal products should use local indices.

Then:

```text
specificity edge
    (u16, u16)

runtime selected arm
    RouteArmIndex(u16)

dense table cell
    u8/u16

plan leaf
    route-local arm index
```

while stable `RouteArmId` is only needed at semantic/artifact boundaries.

This aligns well with the current `ExecutableSemanticPool`, which already prefers compact u16/u32 indices.

I would make this a strong implementation recommendation, not a language invariant.

---

# 66. Proposed revised source-level architecture

After this audit, the compiler-side dataflow should be written more precisely as:

```text
AST source callable
    ↓
SourceCallableId
    ↓
CallableSignatureTable
    ↓
RouteArmContract
    ↓
RouteArmId

all arms sharing DispatchEntryId
    ↓
DeclaredRouteSet

primary/inherited/inherent/trait/conditional composition
    ↓
EffectiveRouteTemplate
    ↓
RouteCoherenceCertificate

exact receiver specialization / evidence
    ↓
RouteInstantiation

caller A + fixed G
    ↓
RouteCoverage
    ↓
RouteApplication

semantic lowering
    ↓
DispatchStrategy
    ↓
ExecutableSemanticPool
    ↓
packed plan / exact arm binding
```

That is more compatible with the compiler that exists than the current `DeclaredRouteSet → EffectiveRouteSet(receiver) → RouteApplication` formulation.

---

# 67. Proposed revised runtime architecture

The actual VM transition should be described as:

```text
                    CURRENT
                       │
                       │
          ClassObject mutable dictionaries
                       │
                world_version
                       │
              monomorphic IC
                       │
                       ▼

                TRANSITION STATE

bootstrap/candidate builders
        │
        ├── mutable temporary dictionaries
        │
        ▼
candidate DispatchWorld
        │
        ├── ClassDispatchTable
        ├── RuntimeRouteHead
        ├── exact arm bindings
        ├── conditional route authority
        └── route plan/predicate storage
        │
validate
        │
atomic publish
        ▼

                    TARGET

live send captures WorldId/lease
        │
receiver entry resolution
        │
        ├── Method ───────────────→ ordinary method path
        │
        └── RouteHead
                 │
          route instantiation
                 │
          route plan / cache
                 │
          RouteArmIndex
                 │
          exact arm binding
                 │
          ordinary method activation
```

The target is architecturally sound. The important new requirement is that the specification acknowledge the size of the transition from today's VM.

---

# 68. Files that must now be added to the architectural code-product map

The original architecture's source-file table should be expanded substantially.

| Repository seam | Required typed-route change |
|---|---|
| `telos-type-meta/src/identity.rs` | stable entry/source-callable/route-arm identities |
| `telos-modules/src/interface.rs` | stop treating function/function exact-selector duplicates as namespace collisions; expose grouped callable candidates |
| `telos-modules/src/linker.rs` | preserve one selector-entry route while source semantics carry multiple arms |
| `telos-compiler-artifact/src/module_world_v7.rs` / `v8.rs` | likely **no semantic format change for arm multiplicity**; validation/lifting tests may need adaptation |
| `telos-semantic/src/identity.rs` | split entry/source callable/arm identities |
| `telos-semantic/src/signature.rs` | signature table keyed by source callable identity |
| `telos-semantic/src/surface.rs` | `routes_by_selector`; remove single-callable authority |
| `telos-semantic/src/module_functions.rs` | accumulate same-selector function declarations into a route set |
| `telos-semantic/src/impls.rs` | arm-aware effective aggregation while preserving definitions/native/conditional/property products |
| new `telos-semantic/src/routes.rs` | route semantic products |
| new `telos-semantic/src/route_relation.rs` | adapters over canonical bounded relation engine |
| new `telos-semantic/src/hierarchy_domain.rs` | final/sealed/open receiver-domain products |
| `telos-semantic/src/dispatch.rs` | receiver/entry resolver instead of one-callable resolver |
| `telos-semantic/src/trait_dispatch.rs` | route-aware requirement selection/convergence |
| trait-surface/conformance files | route-set requirement satisfaction/subtyping |
| `telos-semantic/src/snapshot.rs` | route tables + source-free completeness |
| `telos-semantic/src/db/key.rs` | route query keys |
| `telos-semantic/src/db/product.rs` | route query products |
| `telos-semantic/src/db/fingerprint.rs` | contract/coherence/application fingerprints |
| `telos-semantic/src/artifact/query_policy.rs` | explicit location/reuse/root classification |
| `telos-semantic/src/artifact/export.rs` / import | route semantic records |
| `telos-semantic/src/artifact/identity.rs` | stable route/source identity relocation |
| `telos-compiler-artifact/src/semantic/world.rs` | semantic-world V16+ route schema |
| `telos-compiler-artifact/src/query.rs` | portable query kinds if route queries are query-image-supported |
| `telos-core/src/modules/semantic_lowering.rs` | route applications/strategies as lowering attachments |
| `telos-core/src/chunk.rs` | executable route plan/head pools and route-specific cache state |
| `telos-core/src/bytecode.rs` | compact planned route invocation form if needed |
| `telos-core/src/artifact/*` | portable executable plans/assumptions, validation |
| `telos-core/src/heap/class.rs` | demote mutable dictionaries from live authority |
| `telos-core/src/vm/dispatch.rs` | world capture, route execution, exact arm binding, all lookup paths |
| method/family/reflection runtime code | consume captured world route metadata |
| GC root traversal | world/head/arm executable roots |

That is the realistic implementation surface.

---

# 69. Specific amendments I would make to `typed-dispatch-architecture.md`

I would add or replace the following normative concepts.

## `TD-IDENT-SOURCE`

```text
A source callable has a distinct identity from both its selector entry and its
semantic route arm.

Source-callable identity may contain a deterministic local disambiguator and
may churn when source contributions are reordered. It is permitted to have a
portable artifact representation when body/query/type-parameter ownership
requires one.

Source-callable disambiguation is never part of route semantic equality.
```

## `TD-STABLE-IDENT-SPLIT`

```text
Portable metadata distinguishes StableSourceCallableRef,
StableDispatchEntryRef, and StableRouteArmRef.

StableCallableRef as owner+side+selector is insufficient for route-aware
artifacts.
```

## `TD-SOURCE-CLASSIFY`

```text
Source/interface classification must preserve repeated callable contributions
under one exact selector. Only callable/non-callable and non-callable namespace
collisions are rejected before signature analysis.
```

## `TD-MODULE-LINK-ENTRY`

```text
Module-world linking continues to expose one exact selector route for a module
behavior entry. Arm multiplicity is semantic-world authority and does not
multiply module namespace/link rows.
```

## `TD-TRAIT-ROUTE`

```text
Trait/conformance requirement satisfaction is checked through route-contract
subtyping/coverage when the implementation target is a route set. Trait
dispatch selection and convergence must name route-semantic targets rather
than assuming one CallableId per selector.
```

## `TD-ARM-EXECUTABLE`

```text
Every admitted executable route arm has an exact arm-to-executable binding.
Exact arm invocation never recovers an implementation by selector lookup.
```

## `TD-STORAGE-REUSE`

```text
Route surfaces and semantic route tables integrate with the repository's
SurfaceMap, ParentMap, OrderedMap and allocation-budgeted frozen-map
infrastructure. The route architecture does not introduce an independent
persistence/map model.
```

---

# 70. Specific amendments to `artifacts-and-incrementality.md`

The largest change should be to the persistence model.

Replace the generic persistence-policy section with one based on current repository authority:

```text
For every route query family specify:

1. QueryProfileSupport
   - represented by module world
   - represented by semantic world
   - unsupported

2. CanonicalQueryPersistence
   - EligibleStructural
   - OpenWorld
   - Unsupported

3. CanonicalQueryRootRequirement
   - Required
   - Optional
   - NotReusable
```

Then explicitly state:

```text
query-image persistence
    !=
semantic-world serialization
```

A route product may be serialized in the semantic world while its live query result remains `OpenWorld` or `Unsupported` for unconditional query reuse.

That distinction already exists in the compiler and should become part of the spec.

---

# 71. Semantic artifact version amendment

I would state:

```text
Current audited semantic-world writer: V15.

Typed route identity/surface records require a new semantic-world version
(V16 if no intervening schema revision lands).

Current module-world writer: V8.

One-entry/many-arms does not by itself require a new module-world version,
because V7/V8 already represent one exact selector as one function route.
```

This is much more precise than the current generic schema language.

---

# 72. Fingerprint amendment

Retain the existing taxonomy, but distinguish semantic value from evidence where useful:

```text
RouteArmContractFingerprint
RouteContractFingerprint
RouteCoherenceValueFingerprint
RouteCoherenceEvidenceFingerprint
RouteApplicationValueFingerprint
RouteApplicationEvidenceFingerprint
DispatchPlanFingerprint
CallableBodyFingerprint
```

Why separate value and evidence?

Because:

```text
relation/proof implementation changes
        ↓
certificate representation changes
        ↓
same semantic answer
```

should not necessarily invalidate downstream semantic consumers.

That is fully aligned with red-green compilation.

---

# 73. Specific amendments to `dispatch-planning.md`

The planner spec should explicitly adopt current lowering architecture:

```text
RouteApplication
    ↓
ModuleLoweringSemantics[LoweringSite::RouteInvoke]
    ↓
DispatchPlanner
    ↓
ExecutableSemanticPool
    ↓
compact bytecode plan index
```

It should also add:

## `PLAN-POOL`

```text
Relocated dispatch plans and route-head execution descriptors live in the
typed executable-semantic pool or an equivalent indexed executable section.
Bytecode carries compact indices rather than rich plan objects.
```

## `PLAN-CACHE-SEPARATE`

```text
Route-selection cache storage is separate from the ordinary monomorphic
Invoke cache. Ordinary instructions do not pay the memory width of route
cache state.
```

## `PLAN-ARM-BINDING`

```text
A Select node yields a route-local arm index which resolves through an exact
arm binding table. It does not perform selector lookup.
```

## `PLAN-TEST-AUTHORITY`

```text
Runtime route predicates reuse the canonical certified type-test lowering and
runtime membership authority.
```

---

# 74. Specific amendments to `runtime-and-worlds.md`

This document needs the largest repository-specific rewrite.

It should begin with the current-state migration explicitly:

```text
CURRENT:
  mutable ClassObject method dictionaries + global world_version

TARGET:
  immutable DispatchWorld behavior tables + atomic publication
```

Then add the following invariants.

## `WORLD-LEGACY-EPOCH`

```text
The current VM world_version is a mutation/cache epoch, not semantic
DispatchWorld identity. It is retired or reduced to compatibility use during
world migration.
```

## `WORLD-ALL-LOOKUP`

```text
Every behavior-sensitive lookup path consumes the send's captured world:
ordinary lookup, rest fallback, dNU, super, trait override, route selection,
family capture, conditional resolution and bilateral candidates.
```

## `WORLD-EXACT-ARM`

```text
The world provides exact arm executable bindings independently of selector
dictionary entries.
```

## `WORLD-NO-DOUBLE-PUBLISH`

```text
Published behavior changes through one candidate-world publication
transaction. There is no independent "mutate method map then increment epoch"
protocol.
```

## `WORLD-LEASE-ABSTRACT`

```text
A send must pin one immutable world, but the language/runtime architecture
does not mandate Rc/Arc reference counting per send.
```

## `WORLD-ASSUMPTION-INDEX`

```text
Loaded direct-binding and static-contract assumptions are reverse-indexed by
the semantic facts whose changes can invalidate them. Candidate publication
checks the affected dependency closure rather than scanning all loaded code.
```

---

# 75. What should **not** be changed after this audit

Several original decisions came out of the repository audit stronger, not weaker.

### Keep one selector entry

The current module linker and surface architecture already naturally favor:

```text
one selector → one behavior entry
```

Typed arms should remain inside it.

### Keep runtime ambiguity impossible

The current compiler is already heavily proof-oriented. Introducing runtime ambiguity resolution would cut against its architecture.

### Keep one `G` before arm selection

Current runtime call-environment recipes already make exact generic environments explicit. Arm-specific backtracking would be an architectural regression.

### Keep semantic plans crossing the lowering boundary

Bilateral dispatch already proves that this works.

### Keep one-arm runtime behavior unchanged

The VM has a real optimized method path worth preserving.

### Keep source-free reconstruction

The artifact subsystem is far too developed to accept a feature that requires source AST at reload.

### Keep allocation budgets

Every new semantic/artifact structure must participate.

---

# 76. Revised implementation dependency order

The source audit changes the optimal implementation ordering slightly.

The critical path should be:

```text
1. Identity foundation
   ├─ DispatchEntryId
   ├─ SourceCallableId
   ├─ RouteDomainId
   ├─ RouteArmId
   └─ stable equivalents

2. Source contribution preservation
   ├─ telos-modules callable grouping
   └─ module interface still emits one route entry

3. Signature/surface migration
   ├─ CallableSignatureTable supports duplicate-selector bodies
   ├─ route-aware MemberSurface
   └─ module behavior route sets

4. Route semantic model
   ├─ declared route sets
   ├─ relation adapters
   ├─ specificity
   └─ coherence

5. Trait/conformance integration
   ├─ route-aware witness satisfaction
   ├─ convergence
   └─ trait-dispatch selections

6. Effective route composition
   ├─ inheritance
   ├─ inherent
   ├─ conditional
   └─ receiver templates/instantiations

7. Coverage + RouteApplication
   └─ checker attaches route applications

8. Semantic artifact V16+
   ├─ stable route IDs
   ├─ route surfaces/contracts
   ├─ hierarchy policy
   └─ source-free reconstruction

9. Query/incremental products
   ├─ explicit policy classification
   └─ edit-invalidation gates

10. Reference execution
    └─ exact semantic selector

11. Lowering integration
    ├─ RouteInvoke
    ├─ planner
    └─ ExecutableSemanticPool

12. Route VM execution
    ├─ route head
    ├─ exact arm bindings
    └─ route-specific cache

13. Immutable DispatchWorld migration
    ├─ class-table authority
    ├─ all lookup paths
    ├─ atomic publication
    └─ loaded assumption validation

14. Specialized optimizations
    ├─ direct binding
    ├─ specialized DAG roots
    ├─ PIC
    └─ dense sealed tables
```

The key difference from the earlier plan is that **source contribution preservation and stable source-callable identity must land before the route semantic layer can be correct**.

---

# 77. Highest-risk implementation areas

After inspecting the actual repository, I would rank the risks as follows.

| Risk | Severity | Why |
|---|---:|---|
| Portable source-callable identity | **Critical** | Current stable callable identity is embedded throughout semantic/artifact/runtime metadata |
| Trait/conformance integration | **Critical** | Existing dispatch selection and convergence fundamentally assume one callable identity |
| Mutable method world → immutable DispatchWorld | **Critical** | Changes the live VM authority used by many dispatch paths |
| Module source collision classifier | **Critical** | Typed module routes are rejected before semantic analysis today |
| Semantic-world schema V16 | **High** | Wide stable-identity and surface format migration |
| Exact arm executable binding | **High** | Selector lookup ceases to identify exact bodies |
| Conditional route instantiation | **High** | Existing machinery chooses one callable, not an active route subset |
| Query persistence classification | **High** | Current spec taxonomy does not match repository policy |
| World capture semantics | **High** | Must be consistent across nested sends, argument evaluation and publication |
| Route generic inference | **High** | Still under-specified independently of repository implementation |
| Source-free route reconstruction | **High** | Strong existing artifact guarantees must not regress |
| Single-arm performance | **High** | Existing hot path must remain unchanged |
| Planner/route cache memory | Medium | Existing chunk architecture strongly favors separate compact pools |
| Coherence proof scaling | Medium initially | Pairwise baseline likely fine, but instrumentation required |

---

# 78. Areas that now require deeper investigation before the specs are rewritten as final

The previous research identified several empirical questions; the source audit adds more repository-specific ones.

## 78.1 Stable source-callable identity

This is now the **first question to settle**.

Determine whether Telos should:

```text
A. extend StableCallableRef with a local source disambiguator
```

or introduce:

```text
B. StableSourceCallableRef separately,
   leaving StableCallableRef as a compatibility/entry type
```

I prefer **B** because the semantic distinction becomes explicit and old artifact lifting is easier to reason about.

But every use of `StableCallableRef` should be inventoried first.

---

## 78.2 Type-parameter owner identity

Generic callable parameters currently use stable callable ownership.

Once source callable and route arm diverge, determine whether a type parameter belongs semantically to:

```text
source callable binder
```

or:

```text
canonical route binder
```

The likely answer is:

```text
source signature type parameter
    → StableSourceCallableRef

alpha-normalized route binder
    → RouteBinderId
```

but this should be made explicit.

---

## 78.3 Multi-arm trait requirements

The language semantics need a hard decision:

```text
May a trait itself declare several typed arms under one selector?
```

If yes, trait surfaces become route-set surfaces immediately.

If no, implementation route sets can still satisfy a one-arm requirement by route subtyping, but the restriction needs to be explicit.

This is currently under-specified.

---

## 78.4 Conformance route ownership

Clarify whether several same-selector members in one `impl Trait for Type` are:

```text
one conformance-owned route set
```

and how that interacts with:

```text
one trait requirement
multiple trait requirements under same selector
inherent shadowing
trait defaults
```

The current conformance machinery has substantial exact proof evidence, so this should not be left to incidental implementation.

---

## 78.5 Module interface candidate grouping

Prototype the change in `telos-modules` before semantic implementation.

The important invariant is:

```text
semantic layer receives every callable candidate
while
module linker continues to see exactly one behavior route per selector
```

This needs tests for:

```text
function + function
function + getter
function + setter
function + imported selector
function + re-export
exported vs private repeated functions
```

---

## 78.6 Semantic-world V16 shape

Before coding, design a wire record that supports:

```text
stable source callables
route entries
route arms
route surfaces
route contracts
hierarchy policy
```

without duplicating module-world selector authority.

The importer/exporter is now sufficiently complex that ad hoc schema evolution would be risky.

---

## 78.7 Route query persistence

For each proposed route query, decide:

```text
wire location
reuse classification
root classification
negative-evidence policy
```

before implementing the query key.

This will prevent route semantics from becoming an exception to the compiler's existing incremental model.

---

## 78.8 Immutable-world migration strategy

This requires a dedicated architectural investigation of all current method-dictionary mutation and lookup sites.

The immediate questions are:

```text
How is the initial world built?
Which bootstrap phases still require mutable builders?
When exactly is a class first published?
How do primitive/native method registrations stage updates?
How are old worlds retained?
How do fibers pin worlds?
How does GC enumerate world-owned ObjRefs?
How are family/reflection snapshots detached?
```

The target model is sound, but the migration deserves its own technical design.

---

## 78.9 Argument-evaluation/world-capture ordering

This must be formally settled before VM work.

It is observable under live publication and nested sends.

---

## 78.10 Route-wide generic inference

This remains the largest language-algorithm issue from the earlier analysis.

The rule:

```text
fix G once before arm selection
```

is necessary but not sufficient.

The spec still needs to define how one family-wide `G` is inferred without effectively trying each arm's constraints separately.

---

# 79. Revised architectural judgment

After auditing `next`, I would **not** change the fundamental semantics proposed by the four-part specification.

The key design remains correct:

```text
source callables
    ↓
canonical route semantics
    ↓
static certification
    ↓
RouteApplication
    ↓
derived dispatch plan
    ↓
immutable-world execution
```

The required changes are instead about making the specification correspond precisely to the compiler that now exists.

The most important revisions are:

```text
THREE IDENTITIES
        ↓
FOUR IDENTITIES
(entry / source callable / semantic arm / executable binding boundary)

SEMANTIC-ONLY ROUTE RECOGNITION
        ↓
SOURCE CLASSIFIER PRESERVES CALLABLE GROUPS FIRST

GENERIC NEW MAP TABLES
        ↓
SurfaceMap / ParentMap / OrderedMap / budgeted frozen authority

GENERIC PERSISTENCE MODEL
        ↓
QueryProfileSupport
+ CanonicalQueryPersistence
+ RootRequirement

MODULE-WORLD ROUTE REDESIGN
        ↓
preserve V7/V8 entry-level module routes

SEMANTIC-WORLD "future revision"
        ↓
explicit V16+ route-aware semantic schema

CALLABLE TRAIT TARGETS
        ↓
route-aware requirement selection/subtyping/convergence

NEW LOWERING SYSTEM
        ↓
extend existing LoweringSite / ModuleLoweringSemantics /
ExecutableSemanticPool architecture

WORLD TABLE AS ADDITION
        ↓
explicit migration away from mutable ClassObject behavior authority

SELECTOR → EXACT METHOD
        ↓
selector → entry/head
RouteArmId → exact executable binding
```

The **single most important correction** is the source-callable identity issue. The architecture currently says the new local callable identity is session-only, but the actual compiler relies on portable callable identity throughout its semantic artifacts and executable environment machinery. That needs to be solved before the rest of typed routes is implemented.

The **second most important correction** is that module-function route recognition must be changed in `telos-modules`, not merely in `telos-semantic`: the current shared source classifier and `InterfaceBuilder` reject precisely the repeated callable declarations that the route architecture intends to legalize.

The **third** is trait/conformance integration. The existing compiler has considerably richer trait dispatch than the architecture document accounts for; route subtyping must become part of witness satisfaction and trait dispatch convergence rather than being bolted on afterward.

And the **fourth** is the runtime migration: immutable dispatch worlds are still the right target, but on the audited branch they replace a real, pervasive mutable authority (`ClassObject.methods` + global `world_version`). The runtime specification should be rewritten as a migration architecture, with exact arm bindings and complete lookup-path coverage, rather than describing `DispatchWorld` as if it were a mostly additive optimization.