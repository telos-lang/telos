# Typed Dispatch Artifacts and Incrementality

**Status:** replacement implementation architecture specification  
**Suite:** Telos Typed Dispatch Architecture  
**Semantic authority:** normative architecture; repository-integration notes are explicitly non-normative  
**Repository integration baseline:** `next` at `670be33f2866eb512e8804f2260a2a579b901377` (2026-11-11 audit)  
**Consumes:** `typed-dispatch-model.md`, `route-composition-and-application.md`  
**Supersedes:** `artifacts-and-incrementality.md`  
**Companion specifications:** `typed-dispatch-lowering-and-planning.md`, `dispatch-worlds-and-runtime.md`

This document defines the portable identities, semantic-world representation, source-free reconstruction, query/incremental products, dependency edges, fingerprints, persistence classification, edit invalidation, schema evolution, and executable-artifact boundary for typed dispatch.

The central requirement is simple:

> Fresh source compilation, source-free artifact reconstruction, warm incremental compilation, package/link composition, and runtime-world construction must consume the same typed-route semantic model.

Artifacts are representations of semantic authority. They are not a second semantics.

---

## 1. Governing artifact axioms

### TD-ART-A1 — One semantic model across source and artifacts

A route reconstructed from `.telosc` must be semantically equivalent to the route produced from source: same logical identities, contracts, composition inputs, coherence requirements, generic semantics, and application behavior.

### TD-ART-A2 — Semantic world remains the portable semantic database

Typed dispatch extends the existing semantic-world section. It MUST NOT introduce an independent route cache/database format that can disagree with semantic-world authority.

### TD-ART-A3 — Query image is reuse metadata, not semantic ownership

Persisted query roots/dependency evidence accelerate reconstruction and incremental reuse. A query image does not replace the semantic-world records needed for source-free correctness.

### TD-ART-A4 — Logical identity and semantic version are separate

Stable references answer “which semantic entity?” Fingerprints answer “which semantic version/contract/evidence?” A changing fingerprint does not require inventing a new logical identity unless the entity's defining identity changed.

### TD-ART-A5 — Body, route contract, proof evidence, executable plan, and runtime cache identities are separate

A body-only change must not force a route-domain identity change. A planner implementation change must not alter route semantic fingerprints. Runtime cache state is never persisted as semantic authority.

### TD-ART-A6 — Open-world products are not falsely structural

If a query result depends on an extensible candidate/conformance/route universe, its persistence classification remains `OpenWorld` even when its wire representation is compact.

### TD-ART-A7 — Decode/validation is allocation-budgeted

All new route records, collections, certificates, and stable identities participate in the repository's cumulative artifact allocation/validation budgets. Untrusted/corrupt artifacts may not allocate unbounded route state before validation.

---

## 2. Artifact authority layers

Typed dispatch separates four classes of persisted/runtime state:

```text
PORTABLE SEMANTIC AUTHORITY
    SemanticWorld records
        route/source identities
        signatures/contracts
        declared route sets
        route-aware surfaces
        hierarchy policy/closures
        conformance/trait route facts
        optional validated semantic certificates

PERSISTED QUERY / DEPENDENCY STATE
    Query image + incremental graph
        stable query keys
        product fingerprints
        dependency fingerprints
        reusable roots according to policy

LOWERING / EXECUTABLE PRODUCTS
    module executable products / executable artifact
        route invocation lowering records
        packed dispatch plans
        executable arm relocation
        planner version/fingerprint

RUNTIME PERFORMANCE STATE
    in-process only
        route PICs
        entry caches
        arm-selection caches
        generic-inference caches
        world-local negative caches
```

No lower layer may be used to reconstruct missing higher-layer semantics by reverse engineering.

---

## 3. Package-local and composed authority

### TD-ART-PACKAGE — Package artifacts own contributions, not imaginary global closure

A package semantic artifact owns portable facts it defines, including:

- source callable signatures/bodies/contracts;
- route arms it defines;
- declared route sets for owned entries;
- trait/protocol requirement route contracts it defines;
- conformance/inherent/conditional contribution metadata it owns;
- hierarchy policy it defines;
- stable references to dependency-owned types/declarations/traits/routes;
- any coherence evidence whose dependency basis is package-local and valid.

A package MUST NOT claim a globally final effective route if other packages may legally contribute arms or conformance facts later.

### TD-ART-COMPOSED — Linked semantic generation owns final composed route facts

After dependency artifacts and current-package source are composed, the semantic generation owns:

- receiver-relative `EffectiveRouteTemplate` products;
- cross-package route coherence;
- exact linked contribution universe;
- complete sealed hierarchy closures valid for that generation;
- cross-package route subtyping/requirement satisfaction;
- call-site `RouteApplication` products;
- loaded-code compatibility evidence exported to runtime construction.

Persisted package evidence may be reused only when all recorded inputs/dependencies still validate.

---

## 4. Portable identity hierarchy

### TD-ART-ENTRY-REF — Stable dispatch-entry identity

The current `StableCallableRef` structurally represents owner + side + selector, which is entry identity. Route-aware schemas SHOULD introduce an explicit name:

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd,
         Deserialize, Serialize, BudgetDecode)]
pub struct StableDispatchEntryRef {
    pub owner: StableCallableOwnerRef,
    pub side: StableDispatchSide,
    pub selector: Box<str>,
}
```

The canonical encoded selector uses the existing stable selector encoding.

Legacy `StableCallableRef` may decode/lift into `StableDispatchEntryRef` for one-arm schemas.

### TD-ART-SOURCE-REF — Stable source-callable identity

Source/artifact products need a portable declaration/body identity distinct from entry and arm:

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd,
         Deserialize, Serialize, BudgetDecode)]
pub struct StableSourceCallableRef {
    pub entry: StableDispatchEntryRef,
    pub local: StableSourceCallableDisambiguator,
}
```

`local` is a deterministic source-generation disambiguator. It may change under source reordering. It is used for:

- callable signature/body/effect/control products;
- source generic parameter ownership;
- source definition provenance;
- detached method/executable body records;
- source-level diagnostics/attachments.

It MUST NOT define route-arm semantic equality.

### TD-ART-DOMAIN-FP — Stable route-domain fingerprint

A stable arm requires a portable key independent of process-local `TypeId`, source ranges, or source callable ordinals.

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd,
         Deserialize, Serialize, BudgetDecode)]
pub struct StableRouteDomainFingerprint(pub Fingerprint128);
```

The fingerprint is computed from canonical portable encoding of:

```text
alpha-normalized route generic binder
+
complete route parameter-pack type graph
```

The full domain remains available through the referenced source signature/type graph. The fingerprint is an identity/index accelerator, not a collision-trusting substitute for validation.

### TD-ART-ARM-REF — Stable route-arm identity

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd,
         Deserialize, Serialize, BudgetDecode)]
pub struct StableRouteArmRef {
    pub entry: StableDispatchEntryRef,
    pub domain: StableRouteDomainFingerprint,
}
```

This identity is stable across:

- body-only edits;
- source-range movement;
- parameter local-name changes;
- generic binder renaming;
- source declaration reordering when the route contract is unchanged.

It changes when the semantic arm domain changes.

### TD-ART-ARM-VALIDATE — Stable arm fingerprints are recomputed/validated

Import MUST validate that the decoded source signature/full canonical route domain recomputes to the recorded domain fingerprint and matches the entry.

A mismatch is artifact corruption or producer inconsistency.

### TD-ART-ROUTE-REF — Route logical identity excludes contract fingerprint

A declared route set's logical identity is its entry:

```rust
pub struct StableRouteSetRef {
    pub entry: StableDispatchEntryRef,
}
```

Its semantic version is a `RouteContractFingerprint`, stored/depended on separately.

### TD-ART-EFFECTIVE-REF — Effective route identity uses stable behavior coordinates

Receiver effective routes require stable receiver + side + selector coordinates, not one source owner:

```rust
pub enum StableEffectiveRouteRef {
    Receiver {
        receiver: StableDeclarationRef,
        side: StableDispatchSide,
        selector: Box<str>,
    },
    Module {
        module: StableModuleRef,
        selector: Box<str>,
    },
}
```

A semantic version/fingerprint remains separate.

---

## 5. Canonical route-domain encoding

### TD-ART-DOMAIN-CANONICAL — One portable encoder defines route-domain identity

The canonical domain encoder MUST:

1. alpha-normalize method generic parameters to binder positions;
2. encode equivalent bounds/constraints in canonical order;
3. encode the complete parameter-pack shape and fixed/rest/setter lanes;
4. encode referenced nominal/trait/type-member identities through stable references;
5. encode unions/intersections/products according to the canonical type-store ordering;
6. encode applied type arguments with declared variance semantics as represented in the type graph;
7. exclude result type;
8. exclude implementation/body;
9. exclude source names that do not affect type identity;
10. exclude source ranges/documentation;
11. exclude process-local type IDs/pointers.

The encoder SHOULD reuse the artifact type graph's canonical stable representation rather than inventing a route-only type serializer.

### TD-ART-DOMAIN-COLLISION — Fingerprint collision cannot silently alias arms

When two stable arm references have equal domain fingerprints but decoded full domains are not semantically/canonically equivalent, artifact validation fails. Internal hash maps may use fingerprints for indexing only with full-domain collision validation at authority boundaries.

---

## 6. Source-callable wire migration

### TD-ART-CALLABLE-V2 — Route-aware schemas distinguish source callable from entry

Current callable signature/body records use entry-shaped `StableCallableRef`. Typed routes require route-aware schemas to identify multiple same-selector source callables.

The writer SHOULD introduce versioned records such as `CallableSignatureRecordV2` or equivalent V16-gated fields keyed by `StableSourceCallableRef`.

Illustrative:

```rust
pub struct CallableSignatureRecordV2 {
    pub callable: StableSourceCallableRef,
    pub owner: StableDeclarationRef,
    pub side: u8,
    pub selector: Box<str>,
    pub generics: Option<GenericSignatureV1>,
    pub parameters: Vec<CallableParameterV2>,
    pub declared_return: DeclaredTypeFactV1,
    // existing semantic fields ...
}

pub struct CallableParameterV2 {
    pub callable: StableSourceCallableRef,
    pub index: u32,
    // existing fields ...
}
```

Exact field reuse should minimize wire churn; identity semantics are the required change.

### TD-ART-CALLABLE-LEGACY — Legacy one-arm callables lift deterministically

When importing pre-route semantic worlds, one legacy `StableCallableRef` can lift to:

```text
StableDispatchEntryRef = same owner/side/selector
StableSourceCallableRef = entry + canonical legacy local 0
```

because older schemas cannot contain multiple same-selector callable records under the same owner/side.

The importer then computes the one arm's stable route domain from its complete signature.

---

## 7. Semantic-world route records

Assuming no intervening semantic-world schema lands first, typed routes require **SemanticWorld V16**. If another schema version lands before implementation, all references to V16 below mean “the next route-aware semantic-world schema after V15.”

### TD-ART-SCHEMA-V16 — Route-aware semantic world is a schema boundary

The route-aware writer MUST bump semantic-world schema because existing V15 callable/surface rows encode one callable per selector.

### TD-ART-ARM-RECORD — Route arm records reference source-callable authority

Recommended compact record:

```rust
pub struct RouteArmRecordV1 {
    pub arm: StableRouteArmRef,
    pub source_callable: StableSourceCallableRef,
    pub result: ArtifactTypeId,
    pub applicability: RouteApplicabilityRecordV1,
    pub visibility: VisibilityV1,
    pub finality: RouteArmFinalityV1,
    pub contract_fingerprint: Fingerprint128,
    pub source: Option<SpanV1>,
}
```

The full parameter domain MAY be reconstructed from the source-callable signature rather than duplicated here, but import must verify the stable arm domain fingerprint.

### TD-ART-DECLARED-SET-RECORD — Declared route set records store canonical arm references

```rust
pub struct DeclaredRouteSetRecordV1 {
    pub entry: StableDispatchEntryRef,
    pub arms: Vec<StableRouteArmRef>,
    pub route_type: ArtifactTypeId,
    pub visibility: VisibilityV1,
    pub finality: RouteSetFinalityV1,
    pub contract_fingerprint: Fingerprint128,
}
```

Arms MUST be encoded in canonical semantic order, not source order.

### TD-ART-SURFACE-RECORD — Declaration surfaces become route-entry-aware

The V15 `DeclarationSurfaceRecordV1` contains `Vec<DispatchCallableFactV1>` whose callable is one `StableCallableRef`. Route-aware schemas require a selector row that references one stable route entry/contract rather than one callable.

Illustrative:

```rust
pub struct DispatchRouteFactV1 {
    pub entry: StableDispatchEntryRef,
    pub route_type: TypeKnowledgeV1,
    pub visibility: VisibilityV1,
    pub finality: RouteSetFinalityV1,
}

pub struct DeclarationSurfaceRecordV2 {
    pub declaration: StableDeclarationRef,
    pub instance_routes: Vec<DispatchRouteFactV1>,
    pub class_routes: Vec<DispatchRouteFactV1>,
    pub fields: Vec<FieldSignatureV1>,
    pub stored_properties: Vec<StoredPropertyFactV1>,
}
```

Stored-property accessor identities migrate to `StableSourceCallableRef` or stable exact arm refs as appropriate; they must not become ambiguous selector-only references if accessors ever participate in a route-capable category.

### TD-ART-BINDER-REUSE — Do not invent a binder wire table if existing generic signatures suffice

If `GenericSignatureV1` plus canonical type graph can fully reconstruct the alpha-normalized route binder, route arm records SHOULD reuse it through source-callable signatures. Add a dedicated route-binder wire table only if current generic records preserve source-local identity in a way that prevents canonical route comparison.

---

## 8. Hierarchy/domain semantic-world records

### TD-ART-HIER-POLICY — Persist explicit hierarchy policy

Route optimization/subtyping cannot reconstruct final/sealed/open semantics from observed descendants.

Add an owned hierarchy policy record or extend the route-aware hierarchy row:

```rust
pub struct InheritancePolicyRecordV1 {
    pub declaration: StableDeclarationRef,
    pub policy: InheritancePolicyV1,
}
```

### TD-ART-SEALED — Persist complete sealed closure when the artifact owns/exports it

A sealed closure record may include:

```rust
pub struct SealedHierarchyRecordV1 {
    pub root: StableDeclarationRef,
    pub descendants: Vec<StableDeclarationRef>,
    pub inhabitable_regions: Vec<StableDeclarationRef>,
    pub hierarchy_fingerprint: Fingerprint128,
}
```

Cross-package completeness is validated at composition/link time. A package-local record must not claim descendants outside its closure authority are impossible unless the language's sealing rules make that guarantee portable.

---

## 9. Effective route and coherence records

### TD-ART-EFFECTIVE-DERIVABLE — Effective routes are derivable from portable contributions

Source-free correctness MUST NOT require an opaque executable route head or planner graph. The semantic world contains enough route arms, declared sets, hierarchy, impl/conformance/conditional metadata, and type facts to reconstruct the effective route.

### TD-ART-EFFECTIVE-OPTIONAL — Effective templates may be persisted as validated acceleration products

Because composition/coherence can be expensive, a route-aware semantic world MAY also encode `EffectiveRouteTemplateRecordV1` and compact coherence evidence.

Such records are reusable only if their exact dependency basis validates. Import must be able to discard/recompute them from primary contributions.

### TD-ART-COHERENCE-RECORD — Coherence wire evidence is compact and dependency-versioned

Recommended contents:

```rust
pub struct RouteCoherenceRecordV1 {
    pub route: StableEffectiveRouteRef,
    pub contract_fingerprint: Fingerprint128,
    pub value_fingerprint: Fingerprint128,
    pub evidence_fingerprint: Fingerprint128,
    pub relation_policy_version: u32,
    pub pair_summary: PackedRoutePairEvidenceV1,
    pub monotonicity_summary: PackedRouteMonotonicityV1,
    pub testability_summary: PackedRouteTestabilityV1,
    pub dependency_fingerprint: Fingerprint128,
}
```

Full proof traces are not required.

### TD-ART-COHERENCE-OPEN — Effective coherence remains open-world when the contribution universe is extensible

The presence of a serialized certificate does not make an open-world query structurally reusable. Validation must account for candidate-universe/conformance/hierarchy dependencies.

---

## 10. Module-world boundary

### TD-ART-MODULE-V8 — Arm multiplicity does not require module-world schema multiplication

The audited module-world V7/V8 representation already models:

```text
module + public selector -> one route target
```

with local/linked function targets named by module + selector. Typed route arms live inside semantic-world route authority.

Therefore typed arms alone do **not** require ModuleWorld V9.

A future module-world change may still be justified by unrelated metadata or if the module linker itself needs a new portable entry field, but no route-arm-per-record design is permitted.

### TD-ART-MODULE-ENTRY — Imported/re-exported module routes remain selector entries

Imports/re-exports relocate the entry. They do not enumerate or merge arms from different module owners.

---

## 11. Source-free reconstruction

### TD-ART-SOURCE-FREE — Reconstructed snapshots are complete without source parsing

A consumer with valid semantic/module artifacts must reconstruct the typed-route semantic snapshot needed for checking dependent code, lowering/re-lowering allowed products, reflection metadata, and runtime-world construction without source text from dependencies.

### TD-ART-RECON-PHASE — Reconstruct in dependency-safe phases

A robust reconstruction order is:

1. project/module/declaration stable identities;
2. canonical type graph and generic/type-parameter identities;
3. source-callable identities/signatures;
4. route-domain verification and arm identities;
5. declared route sets and route-aware surfaces;
6. hierarchy policy/closure facts;
7. impl/conformance/trait/default/conditional contribution metadata;
8. optional effective route/coherence products after dependencies are relocated;
9. canonical semantic query roots/dependency graph;
10. lowering/executable relocation separately.

The exact staging API is implementation-specific, but a route arm must not be published before its stable types/source signature can validate.

### TD-ART-RECON-ATOMIC — Validate in staging before publishing semantic authority

Import should reconstruct into staging/frozen builders and publish the resulting semantic snapshot only after:

- stable references relocate;
- route domain fingerprints validate;
- canonical route set order/dedup validate;
- type/hierarchy dependencies validate;
- collection/allocation limits pass;
- required source-free roots are complete.

### TD-ART-RECON-NO-EXEC — Never reconstruct route semantics from bytecode/head plans

Executable route heads, method dictionaries, decision DAGs, or inline caches may be absent or produced by a different planner version. They are not valid sources for semantic route reconstruction.

---

## 12. Allocation and validation budgets

### TD-ART-BUDGET — Route decoding extends cumulative artifact budgets

Validation limits must cover at least:

- stable source callable records;
- route arms;
- arms per declared/effective route;
- route-set records;
- conditional applicability entries;
- coherence pair evidence;
- monotonicity/testability summaries;
- sealed descendants/inhabitable regions;
- route query/dependency keys;
- portable dispatch plan nodes/predicates when executable artifacts encode them.

### TD-ART-BUDGET-PAIR — Pair evidence has explicit size bounds

An artifact may not claim an enormous arm count and allocate `O(n²)` pair storage before validating configured limits. Decode should validate arm count and encoded pair cardinality before allocation/materialization.

### TD-ART-BUDGET-STRING — Stable selectors/source metadata use existing string/allocation accounting

Route schema changes do not bypass existing allocation-budgeted decoding for boxed strings, vectors, stable identity components, or type graphs.

---

## 13. Query architecture: three independent axes

The old `ValueAndEvidence / EvidenceOnly / SessionOnly` taxonomy is not the current repository policy and is superseded.

Every canonical query family is classified on **three independent axes**.

### TD-QUERY-LOCATION — Product/profile location

Use the existing `QueryProfileSupport` axis:

```text
OmittedSourceDependent
AggregateDependencyEvidenceOnly
RepresentedByModuleWorld
RepresentedBySemanticWorld
OmittedAdvisoryOnly
Unsupported
```

This answers where durable product/evidence representation lives.

### TD-QUERY-PERSISTENCE — Reuse policy

Use the existing `CanonicalQueryPersistence` axis:

```text
EligibleStructural
OpenWorld
Unsupported
```

This answers whether a validated query product can be reused in a receiving workspace.

### TD-QUERY-ROOT — Compiler-image root requirement

Use the existing `CanonicalQueryRootRequirement` axis:

```text
Required
Optional
NotReusable
```

This answers whether the query family is expected to survive as a reusable compiler-image root.

### TD-QUERY-INDEPENDENT — Do not infer one axis from another

A product may be representable in semantic world but open-world for reuse. A product may be structural but not a required compiler root. A query may be unsupported while its underlying semantic facts remain reconstructible through another authority.

Each new query kind must explicitly define all three classifications and update exhaustive tests.

---

## 14. Query-kind introduction discipline

### TD-QUERY-NO-ENUM-SPRAWL — Not every route struct needs a standalone QueryKind

Introduce a canonical query kind only when the compiler benefits from an independently addressable, memoized dependency/product boundary.

A semantic fact may instead be:

- a field/nested attachment of an existing canonical query product;
- a semantic-world table reconstructed as part of snapshot publication;
- a lowering attachment owned by `CallableBody`/module lowering semantics;
- a derived ephemeral view.

This avoids expanding the exhaustive query enum for representation-only subdivisions.

### TD-QUERY-MINIMUM — Minimum independently useful route query families

The initial implementation SHOULD expose independently keyed queries for at least:

```text
RouteArmContract(Stable/session RouteArmId)
DeclaredRouteSet(DispatchEntryId)
EffectiveRouteTemplate(EffectiveRouteKey)
RouteCoherence(EffectiveRouteKey or contract key)
SealedHierarchy(DeclarationId)
```

`RouteSubtype`, `RouteInstantiation`, `RouteGenericInference`, `RouteCoverage`, and `RouteApplication` MAY remain derived/nested products initially if stable independently addressable keys are not already available. Their semantic dependency fingerprints still exist. If a future implementation promotes one of them to a `QueryKind`, all three classification axes must be assigned exhaustively in the same change.

### TD-QUERY-CALLABLE-MIGRATE — Existing callable-keyed query kinds migrate to source-callable identity

Query kinds that semantically analyze one authored callable/body must key `SourceCallableId`, including as applicable:

```text
CallableDefinition
CallableSignature
CallableBody
CallableEffects
CallableControl
CallableTermination
CallableContracts
VerificationConditions
SourceFormalAttachment
AdvisoryCallable
```

A route entry query must not reuse the same identity type merely for compatibility.

---

## 15. Recommended initial query classifications

The following table is normative as the initial architecture unless implementation discovers a concrete repository constraint requiring an explicit reviewed amendment.

| Query family | `QueryProfileSupport` | Persistence | Root | Reason |
|---|---|---|---|---|
| `RouteArmContract` | `RepresentedBySemanticWorld` | `EligibleStructural` | `Required` | primary portable arm contract needed source-free |
| `DeclaredRouteSet` | `RepresentedBySemanticWorld` | `EligibleStructural` | `Required` | primary selector-entry route contract |
| `EffectiveRouteTemplate` | `RepresentedBySemanticWorld` | `OpenWorld` | `NotReusable` | semantic-world record is portable, but the candidate universe is extensible |
| `RouteCoherence` for effective route | `RepresentedBySemanticWorld` | `OpenWorld` | `NotReusable` | certificate is serialized but candidate/type-relation dependencies are open-world |
| `SealedHierarchy` | `RepresentedBySemanticWorld` | `EligibleStructural` | `Optional` | explicit portable finite closure when valid |
| `RouteSubtype` | **no standalone query kind initially** | n/a | n/a | derived relation; add a classified kind only if independent memoization/persistence proves useful |
| `RouteInstantiation` | **no standalone query kind initially** | n/a | n/a | nested/derived exact receiver applicability product |
| `RouteGenericInference` | **no standalone query kind initially** | n/a | n/a | nested in callable analysis/application |
| `RouteCoverage` / `RouteApplication` | **no standalone query kind initially** | n/a | n/a | persisted as checked callable/lowering semantic attachments rather than separate roots |
| dispatch plan | executable product, not semantic query persistence | n/a | n/a | planner output |
| runtime route/PIC caches | unsupported | unsupported | not reusable | process/world-local performance state |

If an effective route becomes provably closed through a future stronger world/module closure model, the query *instance* may be safe to reuse through validated enclosing products, but the current per-kind `CanonicalQueryPersistence` should remain conservative unless the query taxonomy itself is refined.

---

## 16. Stable query keys

### TD-QUERY-STABLE — Persisted route query keys contain no process-local identity

Portable query keys must use stable forms:

```text
StableDispatchEntryRef
StableSourceCallableRef
StableRouteArmRef
StableEffectiveRouteRef
StableDeclarationRef
stable type graph IDs/fingerprints
stable generic argument representations
stable impl/conformance refs
```

They MUST NOT serialize raw:

```text
TypeId
RouteBinderId
SourceCallableId local process handle
ClassId
ObjRef
DispatchWorldId
pointer address
```

### TD-QUERY-SOURCE — Source-callable query keys use `StableSourceCallableRef`

This is the critical migration that prevents two same-selector source callables from aliasing the same persisted callable-body/signature key.

### TD-QUERY-ARM — Arm queries use stable semantic arm identity

A `RouteArmContract` query key uses `StableRouteArmRef`, not `StableSourceCallableRef`. Body edits/reordering therefore do not redefine the arm query's logical identity.

---

## 17. Negative facts

### TD-QUERY-NEGATIVE — Exact negative route facts are first-class dependencies where absence is semantically meaningful

The current `ModuleBehaviorRouteFact::{Absent, Present}` is a useful precedent.

Typed route queries should preserve exact negative facts such as:

```text
no declared route for this exact entry
no effective entry for this exact receiver/selector specialization
no applicable conditional contribution under this exact specialization
no sealed descendant in a closed region (when closure proves it)
```

Negative facts must be keyed narrowly enough that an unrelated new selector/arm does not invalidate every absence in a module.

### TD-QUERY-NEGATIVE-OPEN — Open-world absence is not permanent closure

A negative fact that depends on an extensible candidate universe remains open-world and must depend on the universe/version facts that make it valid for that semantic generation.

---

## 18. Fingerprint taxonomy

Typed dispatch MUST NOT collapse contract, body, proof, planner, or runtime identity into one hash.

Recommended semantic types:

```rust
pub struct HierarchyFingerprint(pub Fingerprint128);
pub struct RouteDomainFingerprint(pub Fingerprint128);
pub struct RouteArmContractFingerprint(pub Fingerprint128);
pub struct DeclaredRouteContractFingerprint(pub Fingerprint128);
pub struct EffectiveRouteContractFingerprint(pub Fingerprint128);
pub struct RouteCoherenceValueFingerprint(pub Fingerprint128);
pub struct RouteCoherenceEvidenceFingerprint(pub Fingerprint128);
pub struct RouteApplicationValueFingerprint(pub Fingerprint128);
pub struct RouteApplicationEvidenceFingerprint(pub Fingerprint128);
pub struct CallableBodyFingerprint(pub Fingerprint128);
pub struct DispatchPlanFingerprint(pub Fingerprint128);
```

Exact Rust names may differ; the separations are normative.

### TD-FP-DOMAIN — Route-domain fingerprint

Includes:

- alpha-normalized generic binder contract;
- complete parameter-pack type graph.

Excludes result/body/source metadata.

### TD-FP-ARM — Arm contract fingerprint

Includes:

- stable route arm logical identity/domain;
- result type;
- applicability semantics;
- visibility/finality facts that affect route semantics;
- per-arm static/const/effect facts only when they affect the semantic contract consumed by callers;
- implementation kind only if it changes static semantics.

Excludes:

- body bytecode/source bytes;
- source range;
- documentation;
- local variable names;
- runtime method handles;
- planner representation.

### TD-FP-DECLARED — Declared route contract fingerprint

Includes:

- stable dispatch entry;
- canonical ordered arm-contract fingerprints;
- entry visibility/finality;
- canonical route type;
- route-wide generic binder contract.

Excludes source arm order and body fingerprints.

### TD-FP-EFFECTIVE — Effective route contract fingerprint

Includes:

- stable effective route coordinate;
- canonical surviving/contributing arm contract fingerprints;
- conditional applicability contracts;
- receiver-composition facts that change route semantics;
- relevant inheritance/conformance contribution fingerprints.

It excludes runtime world ID and planner encoding.

### TD-FP-COHERENCE-VALUE — Coherence semantic value fingerprint

Captures the semantic fact that a particular effective route contract is coherent under a relation-policy semantic version and relevant type/hierarchy facts.

### TD-FP-COHERENCE-EVIDENCE — Coherence proof encoding fingerprint

Captures the certificate representation, pair-summary encoding, producer/version, and exact evidence dependencies.

Changing proof compression without changing semantic coherence may change evidence fingerprint while leaving value fingerprint stable.

### TD-FP-APPLICATION — Route application fingerprints separate result from proof encoding

The application value fingerprint includes:

- effective route contract;
- receiver domain;
- exact receiver instantiation/applicability basis;
- fixed `G`;
- caller argument region;
- caller-visible result;
- semantic residual classification.

The application evidence fingerprint additionally covers coverage decomposition/certificate encoding and relation evidence.

### TD-FP-BODY — Body fingerprint is source-callable-owned

Callable body/effects/control fingerprints key `StableSourceCallableRef` and body semantic content. They do not feed into route-domain identity.

### TD-FP-PLAN — Dispatch plan fingerprint is executable-only

Includes:

- semantic application/effective-route input fingerprint;
- planner producer/version;
- plan encoding version;
- executable relocation inputs/assumptions.

It never feeds back into route semantic fingerprints.

---

## 19. Dependency graph

The canonical dependency graph should be precise and explainable:

```text
SourceCallable signature
        |
        v
RouteArmContract
        |
        v
DeclaredRouteSet(entry)
        |
        +--- superclass exact selector route
        +--- relevant inherent contributions
        +--- relevant conformance/default contributions
        +--- conditional applicability contracts
        +--- hierarchy policy/closure used
        v
EffectiveRouteTemplate(receiver/module, selector)
        |
        v
RouteCoherence
        |
        +--- exact relation/type/hierarchy/conformance evidence read
        |
        v
RouteInstantiation(exact receiver/evidence)
        |
        +--- route generic inference inputs
        +--- caller argument region
        v
RouteCoverage / RouteApplication
        |
        v
lowering semantic attachment
        |
        v
DispatchPlan / executable module product
```

### TD-DEP-ACTUAL — Queries record actual semantic reads

A route query MUST NOT depend on an entire module behavior catalog merely because implementation code iterated that catalog to find one exact selector. Narrow exact-entry dependencies are required where available.

### TD-DEP-SELECTOR — Callers depend on exact route entries

A call to selector `#f(_)` should depend on the exact effective/declared route facts required for `#f(_)`, not unrelated `#g(_)` routes on the same module/class.

### TD-DEP-ARM — Pairwise relation queries depend on exact arm/type facts

Coherence evidence records the route-arm contract/type/hierarchy/conformance inputs actually used. A body-only change should not invalidate pair relations.

### TD-DEP-HIER — Hierarchy closure dependencies are precise

An exact/final receiver call should not depend on unrelated descendants. A sealed receiver application depends on the sealed closure/fingerprint. An open receiver application records the open-world basis required for safe static conclusions.

---

## 20. Edit invalidation contract

The following matrix is a required incremental target.

| Edit | Source body | Arm identity | Arm contract | Declared set | Effective/coherence | Caller application | Executable |
|---|---:|---:|---:|---:|---:|---:|---:|
| body-only implementation edit | red | green | green | green | green | green | red |
| source formatting/range only | presentation red | green | green | green | green | green | debug/presentation may red |
| reorder arms without contract change | source-callable refs may red | green | green | green | green | green | body mapping/rebuild as needed |
| parameter type/domain edit | maybe | red/new arm | red | red | affected red | affected callers red | red |
| method generic bound edit | maybe | red/new domain | red | red | affected red | affected callers red | red |
| result type only | body maybe green | green | red | red | monotonicity/subtype affected | affected callers red | affected |
| `const`/effect semantic contract edit | relevant product red | usually green | red if caller-visible | route contract as required | affected | affected contexts | affected |
| add/remove arm | new/removed | new/removed | red | red | affected selector red | exact affected callers red | red |
| unrelated selector edit | local | unrelated green | unrelated green | unrelated green | unrelated green | unrelated callers green | local |
| hierarchy edge/policy edit | green | green | green | green | only dependent routes red | dependent callers red | affected |
| conformance addition affecting selector | relevant | maybe new arm | red | owner contribution red | affected route red | affected callers red | affected |
| planner-only algorithm/version change | green | green | green | green | green | semantic application green | plan/executable red |

### TD-EDIT-BODY — Body-only edit preserves route semantics

This is the principal benefit of source-callable/arm identity separation. The compiler must not fingerprint body bytes into route-domain or route-set contract identity.

### TD-EDIT-REORDER — Source reordering may churn source identities without semantic route churn

If `StableSourceCallableRef.local` is ordinal-based, reordering may change source-callable artifact rows/body keys. Canonical `StableRouteArmRef` and route contract fingerprints MUST remain unchanged when domains/results/semantic metadata are identical.

### TD-EDIT-RESULT — Result edit keeps arm identity but changes contract

Because result is excluded from `RouteArmId`, changing only result type keeps stable arm logical identity but changes arm contract fingerprint and all dependent monotonicity/subtyping/result products.

---

## 21. Trait/conformance incremental dependencies

### TD-DEP-TRAIT-ENTRY — Requirement satisfaction depends on exact requirement route and selected implementation route

A conformance witness should depend on:

```text
required trait selector entry contract
implementation/witness effective route contract
route-subtyping evidence
associated/generic conformance facts actually consumed
```

not the entire trait declaration if unrelated requirements are unchanged.

### TD-DEP-TRAIT-DEFAULT — Default contribution invalidation is per route arm/entry

Editing a trait default body without changing its route contract should invalidate executable/default-body products but not requirement route identity. Editing its signature/domain invalidates affected receiver effective routes.

### TD-DEP-TRAIT-OPEN — New conformances may invalidate open-world route relations

Disjointness/coherence/subtyping queries that depended on an open trait/conformance candidate universe must be classified/dependent accordingly. A new conformance cannot leave a previously inferred “disjoint because none known” product green, because that inference is forbidden in the first place.

---

## 22. Link/load recertification

### TD-LINK-RECHECK — Merged route sets are revalidated before executable publication

Independent packages may each be internally coherent yet conflict when linked. The composed semantic generation/world builder rechecks affected effective routes under the same semantic relation rules and deterministic admission budgets.

### TD-LINK-SELECTIVE — Recheck affected routes, not all routes unconditionally

The linker/world builder SHOULD compute the changed contribution keys and revalidate only effective routes whose dependency basis intersects those keys, plus downstream route-subtyping/static-compatibility assumptions.

### TD-LINK-FAIL — Failure leaves old/published authority unchanged

A route coherence, monotonicity, finality, requirement-satisfaction, or budget failure prevents publication of the candidate linked/runtime world. Runtime publication semantics are defined in `dispatch-worlds-and-runtime.md`.

---

## 23. Module route incrementality

### TD-MODULE-QUERY — Exact module route query remains a useful dependency key

The existing `ModuleBehaviorRoute(ModuleId, Selector)` pattern demonstrates exact selector dependency tracking even though its current query persistence/profile support is `Unsupported`.

Typed module route semantics should preserve exact-selector invalidation:

```text
module route #f(_)
    depends on module #f(_) source candidate group/declared route
not on every route in the module
```

### TD-MODULE-QUERY-PERSIST — Query-image support need not change merely to support typed arms

Module behavior catalog/route query-image support may remain `Unsupported` initially. Durable semantic route contracts live in semantic-world records; exact process-local query products can reconstruct from those records.

This prevents typed routes from forcing unrelated query-image policy changes.

---

## 24. Query image integration

### TD-QIMG-ENUM — Adding route QueryKinds touches every exhaustive query mapping

If new independently keyed route queries are added, implementation must update at least the equivalent of:

- semantic `QueryKey` / `QueryKind`;
- strongly typed `SemanticProduct` variants;
- query fingerprint/input/product hashing;
- portable `PortableQueryKindV1` numbering/schema;
- `QueryProfileSupport` mapping;
- `CanonicalQueryPersistence` mapping;
- `CanonicalQueryRootRequirement` mapping;
- stable query key encoding/relocation;
- query-image schema/version if wire enumeration changes;
- exhaustive classification tests.

### TD-QIMG-NUMBER — Portable query kind numbering is append/version controlled

Existing portable query kind tags MUST NOT be renumbered. New route query kinds append new stable tags under the next query-image schema as required by current artifact conventions.

### TD-QIMG-SOURCE — Callable query stable keys migrate atomically

A schema that supports multiple same-selector source callables must migrate portable callable query keys to `StableSourceCallableRef` consistently. Mixing old entry-shaped keys for body/signature queries with new source-callable records would cause collisions and is not allowed.

---

## 25. Semantic-world schema evolution

### TD-SCHEMA-CURRENT — Audited current semantic writer is V15

At the pinned baseline, semantic-world decoding/writing contains schema through V15 and declaration/callable records still use `StableCallableRef` one-callable semantics.

### TD-SCHEMA-NEXT — Route-aware writer is V16+ and reads old schemas

The route implementation writes the next route-aware schema and retains backward decoding/lifting for supported older schemas.

### TD-SCHEMA-LIFT — V15 one-callable surface rows lift to one-arm routes

For each legacy callable surface fact/signature:

1. create stable entry identity from legacy `StableCallableRef`;
2. create legacy source callable ref with deterministic local `0`;
3. reconstruct canonical route domain from signature;
4. create stable route arm ref;
5. create one-arm declared route set;
6. project legacy surface row into one route surface entry.

No semantic ambiguity exists because legacy schema could not represent multiple same-owner same-selector callable rows.

### TD-SCHEMA-WRITE-ONE — New writer emits only the route-aware canonical form

Do not dual-write independent legacy callable surface rows and route rows as two authorities. Compatibility projections are generated from route authority where needed.

---

## 26. Determinism and byte-equivalence

### TD-DETERMINISM — Canonical route artifacts ignore incidental source/process order

Given semantically identical inputs and producer/version configuration, route semantic sections should serialize deterministically.

Canonical ordering excludes:

- `HashMap` iteration;
- source order for arm semantic ordering;
- process-local `TypeId` allocation order where a stable portable type graph order exists;
- pointer/class/object IDs;
- dependency discovery order.

### TD-DETERMINISM-SOURCE — Source-callable provenance may legitimately differ

Reordering declarations may change `StableSourceCallableRef` and source/provenance rows, so entire artifact byte identity is not required across source reordering. The **route semantic contract fingerprints and canonical route-arm identities** must remain stable when semantic contracts are unchanged.

### TD-DETERMINISM-TEST — Determinism tests compare appropriate layers

Tests should separately assert:

- stable route semantic identities/fingerprints across source reorder;
- deterministic bytes for identical source/input ordering;
- deterministic canonical arm ordering;
- no dependency on hash iteration/randomization.

---

## 27. Public/exported interface contracts

### TD-PUBLIC-ROUTE — Public route contracts export whole entries

A public selector entry exports its route contract as a whole. Access filtering does not export a subset of route arms because access is entry-uniform.

### TD-PUBLIC-DEPEND — Dependents read exported route contracts, not bodies

A dependent package type-checking a public route needs:

- route entry identity;
- arm domains/results/binder;
- finality/access;
- required hierarchy/conformance/type facts;
- applicable route-subtyping/coherence evidence or ability to recompute it.

It does not require source bodies unless executable/link policy separately needs them.

### TD-PUBLIC-BODY — Executable body relocation remains separate

Executable artifacts map stable semantic arms/source callables to executable bodies. Public semantic contract export must not include runtime `ObjRef`/method handles.

---

## 28. Executable plan boundary

### TD-EXEC-NOT-SEMANTIC — Dispatch plans are not semantic-world authority

A decision DAG/table/direct-binding strategy is a lowering/executable representation of already-certified route semantics.

Semantic-world fingerprints do not include planner encoding/version.

### TD-EXEC-PORTABLE-REF — Executable plans refer to portable semantic arms compactly

A portable executable plan may use:

```text
route contract fingerprint
canonical route-local arm index
stable arm table for relocation
portable runtime predicate recipes
explicit assumptions
```

rather than repeating full `StableRouteArmRef` in every node.

### TD-EXEC-REBUILD — Planner version mismatch relowers/replans, not retypes

If semantic route/application products remain valid but executable planner version/encoding changes, the compiler should invalidate/rebuild executable plans without invalidating route semantic queries.

---

## 29. Runtime caches excluded from artifacts

### TD-RUNTIME-CACHE-NO-PERSIST — Runtime cache state is never persisted as semantic/query authority

Do not serialize as reusable semantics:

- receiver entry IC contents;
- world-local route-head caches;
- arm-selection PICs;
- runtime generic-inference caches;
- conditional applicability memo tables;
- negative behavior lookup caches.

These are rebuilt per process/world.

A portable executable artifact may define empty cache slots/layout metadata, but not stale cache contents.

---

## 30. Source-free completeness gate

Before route-aware artifact work is considered complete, a source-free dependency compile/runtime build must succeed using only artifacts and current-package source.

The gate should cover at least:

1. one-arm public method dependency;
2. multi-arm public method dependency;
3. multi-arm module function dependency;
4. generic multi-arm route with fixed/inferred `G` metadata;
5. inherited route set;
6. conditional route contribution;
7. multi-arm trait requirement and conformance witness;
8. trait default route contribution;
9. sealed hierarchy route optimization evidence;
10. exact reflected `Method` arm identity;
11. method-family/route reflection metadata;
12. lowering/replanning from imported semantic contracts without dependency source;
13. old V15 one-arm artifact lifting where compatibility remains supported.

### TD-SOURCEFREE-PARITY — Source and source-free semantics must match

Differential tests compare route entry/arm identities, route contract fingerprints, coherence outcomes, route-subtyping results, call coverage/results, and executable behavior between fresh-source and source-free paths.

---

## 31. Current repository integration map

**Status:** non-normative mapping to the pinned `next` baseline.

| Current location | Audited fact | Route-aware change |
|---|---|---|
| `telos-type-meta/src/identity.rs::StableCallableRef` | owner + side + selector | explicit stable dispatch-entry + stable source-callable + stable arm types |
| `semantic/world.rs::CallableSignatureRecordV1` | callable uses `StableCallableRef` | route-aware callable V2/V16 record uses `StableSourceCallableRef` |
| `DeclarationSurfaceRecordV1` | vectors of `DispatchCallableFactV1` | V16+ route-entry surface facts |
| semantic world | schema through V15 | next route-aware schema V16+ unless intervening version |
| module world V7 | `ModuleRouteV1 { module, public_selector, target }` | preserve one-entry shape |
| module world V8 | `LinkedRouteTargetV1::Function { module, selector }` | preserve one-entry shape |
| `QueryKind` | 48 current kinds; callable kinds keyed by `CallableId` | source-callable key migration; add only independently useful route query kinds |
| `PortableQueryKindV1` | tags 1..48, module behavior kinds 47/48 | append/version new route kinds; never renumber |
| `QueryProfileSupport` | current location taxonomy | use directly |
| `CanonicalQueryPersistence` | `EligibleStructural/OpenWorld/Unsupported` | use directly |
| `CanonicalQueryRootRequirement` | `Required/Optional/NotReusable` | use directly |
| module behavior route queries | `Unsupported` profile/persistence | may remain unsupported; semantic-world route records are separate |

---

## 32. Artifact and incremental invariants

| ID | Statement |
|---|---|
| `TD-ART-A1` | source and source-free compilation share one route semantics |
| `TD-ART-A2` | semantic world remains portable semantic authority |
| `TD-ART-A3` | query image is reuse metadata, not a second semantic database |
| `TD-ART-A4` | logical stable identity is separate from semantic fingerprint/version |
| `TD-ART-SOURCE-REF` | source-callable artifacts use distinct portable source identity |
| `TD-ART-ARM-REF` | semantic arms use entry + canonical domain identity |
| `TD-ART-ARM-VALIDATE` | stable arm fingerprints are checked against full decoded domains |
| `TD-ART-CALLABLE-V2` | route-aware callable wire records distinguish source callable from entry |
| `TD-ART-SCHEMA-V16` | one-callable V15 rows require a route-aware semantic-world schema bump |
| `TD-ART-MODULE-V8` | typed arm multiplicity does not itself require module-world V9 |
| `TD-ART-EFFECTIVE-DERIVABLE` | source-free route semantics reconstruct from semantic contributions, never executable heads |
| `TD-ART-BUDGET` | route decoding participates in cumulative allocation/validation limits |
| `TD-QUERY-LOCATION` | query product location uses current `QueryProfileSupport` |
| `TD-QUERY-PERSISTENCE` | reuse uses current structural/open/unsupported taxonomy |
| `TD-QUERY-ROOT` | compiler root requirement is independent and explicit |
| `TD-QUERY-CALLABLE-MIGRATE` | source-callable query kinds no longer alias same-selector bodies |
| `TD-FP-BODY` | body fingerprints do not feed route-domain identity |
| `TD-FP-PLAN` | planner fingerprints do not feed semantic fingerprints |
| `TD-DEP-ACTUAL` | incremental dependencies record actual narrow semantic reads |
| `TD-EDIT-BODY` | body-only edit preserves arm/route contract identity |
| `TD-EDIT-RESULT` | result-only edit preserves arm logical identity but invalidates arm contract/dependents |
| `TD-LINK-RECHECK` | independently compiled merged routes are re-certified before publication |
| `TD-QIMG-NUMBER` | portable query tags are append/version controlled |
| `TD-SCHEMA-LIFT` | legacy one-callable rows lift deterministically to one-arm routes |
| `TD-EXEC-NOT-SEMANTIC` | dispatch plans are executable derivations, not semantic-world authority |
| `TD-RUNTIME-CACHE-NO-PERSIST` | runtime cache contents never persist as semantic/query truth |
| `TD-SOURCEFREE-PARITY` | source and artifact reconstruction are differentially equivalent |

---

## 33. Explicitly rejected artifact designs

### 33.1 Stable arm identity by source ordinal

Rejected. Source reorder would redefine route semantics.

### 33.2 Stable source callable and stable route arm as one identity

Rejected. Body/source reorder churn and semantic arm churn have different invalidation requirements.

### 33.3 Arm identity includes result type

Rejected. Equal parameter domains with different results are duplicate definitions; result never selects.

### 33.4 Persist only runtime route heads/decision DAGs

Rejected. Executable plans are planner-version-specific and cannot reconstruct semantic route authority.

### 33.5 Persist full runtime DispatchWorld tables as semantic world

Rejected. Runtime class IDs/object handles/world-local caches are process/runtime-generation state.

### 33.6 Whole-module route dependency keys

Rejected where exact entry/arm dependencies are available. They cause unnecessary invalidation and obscure dependency explanations.

### 33.7 Treat serialized coherence as `EligibleStructural` merely because it has bytes

Rejected. Effective route coherence remains open-world when candidate/conformance/hierarchy universes are extensible.

### 33.8 Reintroduce `ValueAndEvidence/EvidenceOnly/SessionOnly` as a parallel policy

Rejected. The repository already has independent product-location, persistence, and root-requirement axes; typed routes must integrate with them.

### 33.9 Trust route-domain fingerprint without full-domain validation

Rejected. Fingerprints accelerate identity/indexing but artifact validation must detect collision/inconsistent producer data.

---

## 34. Boundary to lowering/runtime

After successful reconstruction/incremental validation, later stages receive semantic authority such as:

```text
Stable/source RouteArm mappings
DeclaredRouteSet
EffectiveRouteTemplate (reused or reconstructed)
RouteCoherenceCertificate
RouteInstantiation/application attachments
receiver hierarchy policy/closure
trait/conformance route satisfaction evidence
```

`typed-dispatch-lowering-and-planning.md` determines how those semantic products become compact executable plans and route-local indices.

`dispatch-worlds-and-runtime.md` determines how relocated executable bindings and admitted route contracts become one immutable published behavior world.

Neither layer may reinterpret persistence metadata as route semantics.

---

## 35. Repository references

The persistence architecture was audited against the pinned `next` branch, particularly:

- `telos-type-meta/src/identity.rs`
- `telos-compiler-artifact/src/semantic/world.rs`
- `telos-compiler-artifact/src/module_world_v7.rs`
- `telos-compiler-artifact/src/module_world_v8.rs`
- `telos-compiler-artifact/src/query.rs`
- `telos-semantic/src/artifact/query_policy.rs`
- `telos-semantic/src/db/key.rs`
- `telos-semantic/src/db/product.rs`
- `telos-semantic/src/signature.rs`
- `telos-semantic/src/snapshot.rs`
- `telos-core/src/modules/semantic_lowering.rs`

At the audited baseline, portable query kinds extend through 48, module behavior catalog/route query profile support is `Unsupported`, canonical query persistence uses `EligibleStructural/OpenWorld/Unsupported`, root requirements use `Required/Optional/NotReusable`, module-world route records remain selector-entry-shaped, and semantic-world callable/surface records still encode one `StableCallableRef` per callable row.
