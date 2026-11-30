# ATTR001.C1.P7 — Luna Patch-Grade Implementation Plan

**Program:** ATTR001 — Attributes  
**Cycle:** C1  
**Plan:** P7  
**Title:** Attribute Reflection, Artifact Persistence, Incremental Equivalence, Determinism, and Certification Closure  
**Status:** PROPOSED / NOT EXECUTABLE  
**Prepared against branch:** `feat-attributes`  
**Prepared against revision:** `bd3a8250c04a1add674a6403e83ce35147cf211c`  
**Execution dependency:** P3 and P5 must be completed, focused-tested, and handed off before this plan may enter implementation.  
**Primary outcome:** Close ATTR001 across reflection, semantic artifacts, executable artifacts, incremental compilation, determinism, compatibility, and final certification without reopening already-settled source/runtime semantics.

---

## 0. Executive summary

P7 is the durability and certification phase of ATTR001. It must not redesign attribute semantics that belong to P3, P4, P4.2, or P5. Its job is to take the already-correct source/runtime attribute model and make that model equally true across:

1. ordinary reflection;
2. semantic snapshot persistence and source-free semantic import;
3. executable artifact capture and relocation;
4. incremental query reuse and invalidation;
5. deterministic artifact encoding;
6. backward/forward compatibility boundaries;
7. final ATTR001 release certification.

The implementation must preserve one semantic ontology:

```text
source attribute application
    ↓
compiler-certified declaration transaction
    ↓
FrozenAttributePlan / normalized publication
    ↓
canonical AttributePublication product
    ├── reflection projection
    ├── incremental product + fingerprint
    ├── semantic artifact projection
    └── executable artifact recipes
            ↓
        validate + relocate
            ↓
        existing runtime installers
```

P7 must persist **semantic publication and pending runtime recipes**, never live runtime consequences. In particular:

- do not persist `RuntimeAttributeChain::Ready`;
- do not persist `StorageCell`, runtime representation IDs, activation tokens, invocation frames, or live heap handles;
- do not trust serialized physical offsets;
- do not replay privileged attribute hooks on artifact import;
- do not reconstruct semantic provenance by inspecting runtime objects;
- do not contaminate route/type/callable structural identity with behavior-only attribute configuration.

The preferred persistence architecture is a new independently versioned `.telosc` section:

```text
SectionKind::Attributes
TAG_ATTRIBUTES = 9
ATTRIBUTE_SECTION_SCHEMA_V1 = 1
```

Attribute-bearing artifacts must mark this section `REQUIRED`, so older readers fail closed instead of silently ignoring semantics. A dedicated capability bit should be added to permit new readers to require the section when attribute authority is present.

The executable image may therefore remain executable schema 14 and portable bytecode ABI 7 **if** the new section fully carries P7 authority without changing the executable-image wire layout. The semantic artifact ABI decision remains VERIFY-FIRST: retain V3 only if independently versioned required extension sections are already within that ABI contract; otherwise introduce V4 explicitly.

---

# 1. Repository baseline and execution gate

## 1.1 Baseline

```text
repository: telos-lang/telos
branch: feat-attributes
prepared revision: bd3a8250c04a1add674a6403e83ce35147cf211c
```

At plan authoring time:

| Plan | Status | Completion | Verification |
|---|---|---:|---|
| `ATTR001.C1.P3` | IN_PROGRESS | PARTIAL | UNVERIFIED |
| `ATTR001.C1.P5` | PROPOSED | NOT STARTED | UNVERIFIED |
| `ATTR001.C1.P7` | PROPOSED | NOT STARTED | UNVERIFIED |

P7 is therefore **plan-ready but implementation-blocked**.

## 1.2 Hard execution preconditions

Implementation must not begin until all of the following are true:

```text
[ ] P3 = IMPLEMENTED / FOCUSED_TESTED
[ ] P3 walkthrough exists
[ ] P3 handoff exists
[ ] P3 executable chain recipe is frozen
[ ] P3 class-wide publication-closure semantics are frozen
[ ] P3 generic/rest/open-Pack mediation rules are frozen

[ ] P5 = IMPLEMENTED / FOCUSED_TESTED
[ ] P5 walkthrough exists
[ ] P5 handoff exists
[ ] P5 pending representation recipe is frozen
[ ] P5 exact Physical=P specialization rules are frozen
[ ] P5 logical-reflection boundary is frozen

[ ] P4.2 registration publication lifecycle is frozen
[ ] feat-attributes HEAD is re-pinned at implementation start
[ ] this plan is rebased against any intervening architecture changes
```

If any dependency changes the durable identity or pending-runtime recipe shape after P7 begins, stop and reconcile before adding artifact compatibility code.

---

# 2. Scope

## 2.1 In scope

P7 owns:

- final public attribute reflection/provenance integration;
- declaration-scoped canonical `AttributePublication` semantic product;
- incremental query ownership for attribute publication;
- publication input/product fingerprints and dependency edges;
- portable attribute application/target/storage identities;
- semantic artifact persistence sufficient for source-free downstream compilation;
- executable persistence for:
  - hidden attribute slot schema;
  - P3 implementation/dynamic chains;
  - P5 storage representation recipes;
  - P4.2 registration recipes;
- artifact validation, allocation accounting, relocation, and materialization;
- compatibility treatment for attribute-bearing artifacts;
- four-path equivalence:
  - clean source;
  - incremental;
  - semantic artifact;
  - executable artifact;
- deterministic serialization and digest stability;
- no-scan/hot-path proof;
- final ATTR001 certification bookkeeping;
- final P7 walkthrough and handoff.

## 2.2 Out of scope

P7 must not redesign:

- declaration transaction semantics;
- attribute applicability rules;
- static reduction semantics;
- layout hook semantics;
- P3 mediation/proceed/forward rules;
- P3 generic call-environment construction;
- P4 hidden slot runtime access semantics;
- P4.2 registration policy semantics;
- P5 physical/logical storage semantics;
- P5 `StorageCell<P>` behavior;
- unrelated callable-reflection architecture beyond the minimum seam needed to expose normative attribute descriptors;
- unrelated artifact modernization;
- unrelated workspace failures.

---

# 3. Normative semantic owners

P7 must treat the following as architectural owners rather than infer behavior from implementation accidents.

## 3.1 Attribute reflection

Normative owner:

```text
docs/spec/next/attributes/reflection.md
```

Required rules:

- one reflection ontology;
- canonical existing method/type/declaration identities;
- `MethodDescriptor` is observation, not executable authority;
- attribute provenance augments existing descriptors;
- structural surface/route/callable identities exclude attribute effects;
- hidden and represented physical details remain private;
- reflected logical type remains logical `T`;
- snapshots/world authority remain immutable and viewer-safe.

## 3.2 Callable reflection

Normative accepted owner:

```text
docs/spec/lang/dispatch/callable-reflection.md
```

Important accepted conceptual surface:

```telos
intrinsic data MethodDescriptor internal(
  route: DispatchRoute,
  selector: Option<Selector>,
  holder: TypeDescriptor,
  signature: CallableSignature,
  kind: ImplementationKind,
  isConditional: Bool,
  isFinal: Bool,
  isConst: Bool,
  attributes: PositionalPack<Any>,
)
```

Current Universe executable APIs such as `Method.attributes<T>()` and `DynamicMethod.attributes<T>()` are implementation facts, not automatic architectural authority.

## 3.3 Attribute publication and incremental identity

Normative owners:

```text
docs/spec/next/attributes/composition-and-materialization.md
docs/spec/next/attributes/lifecycle.md
```

Required properties:

```text
source expression
→ StaticValue
→ canonical materialization descriptor
→ runtime immutable payload
```

and:

```text
cold
==
incremental
==
artifact-loaded
```

for equivalent semantic inputs.

## 3.4 Completion architecture

Cross-cutting audit owner:

```text
docs/implementation-spec/architecture-history/attributes/telos-attributes-completion-requirements.md
```

P7 closes the known artifact/reflection/incremental gaps described there.

---

# 4. Current implementation gaps P7 must close

## 4.1 Semantic artifact import drops attribute authority

Current imported snapshots reconstruct attribute semantic maps as empty.

P7 must ensure an attribute-bearing imported semantic snapshot retains sufficient authority for downstream compilation without source access and without hook replay.

The implementation may either reconstruct the current internal maps exactly or make downstream consumers use a new canonical publication product. What is non-negotiable is source-free semantic equivalence.

## 4.2 Executable capture rejects hidden attribute layout

Current executable capture rejects classes containing hidden attribute slots.

P7 must replace that barrier with durable identity-based hidden-layout recipes.

Offsets must be recomputed on load.

## 4.3 Executable capture rejects executable attribute chains

Current executable capture records passive method attributes but rejects methods whose executable attribute chain is present.

P7 must persist P3 chain recipes and restore `Pending` chain state.

## 4.4 Executable materialization assumes hidden attribute map is empty

Current artifact materialization explicitly reconstructs `hidden_attribute_slots` as empty because capture rejects them.

P7 must remove that assumption only after portable validation is complete.

## 4.5 Artifact materialization reconstructs only partial module lowering

The executable materializer currently reconstructs selected lowering products such as static constants and route arms.

P7 must extend that same module-lowering seam to restore:

- attribute chains;
- P5 representation recipes;
- registration recipes;
- any attribute-owned runtime initialization products.

Do not create an artifact-only runtime side channel.

## 4.6 Reflection implementation is behind normative spec

Current Universe runtime reflection exposes executable-method typed attribute queries, while the accepted callable-reflection specification defines `MethodDescriptor` as the canonical observational descriptor.

P7 must reconcile this seam before finalizing public provenance implementation.

---

# 5. Architectural decision: canonical declaration-scoped publication product

## 5.1 Required semantic owner

Create one normalized semantic product conceptually equivalent to:

```rust
AttributePublicationProduct {
    owner: DeclarationId,

    applications: Arc<[AttributeApplicationPublication]>,

    hidden_slots: Arc<[HiddenSlotPublication]>,
    representations: Arc<[RepresentationPublication]>,
    chains: Arc<[ChainPublication]>,
    registrations: Arc<[RegistrationPublication]>,

    pending_providers: Arc<[PendingProviderPublication]>,
    provenance: AttributePublicationProvenance,
}
```

Exact fields and names may differ. The required ownership does not.

## 5.2 Granularity

The product is declaration-scoped.

Rationale:

- `DeclarationTransaction` is declaration-scoped;
- `FrozenAttributePlan` is declaration-scoped;
- publication conflict validation is declaration-scoped;
- ordering across multiple applications in one declaration is semantically observable;
- atomic publication belongs to the entire declaration transaction.

Preferred incremental key:

```rust
QueryKey::AttributePublication(DeclarationId)
```

Preferred semantic product variant:

```rust
SemanticProduct::AttributePublication(Arc<AttributePublicationProduct>)
```

## 5.3 Child identity

`AttributeApplicationId` remains the canonical child identity.

It already contains span-independent identity:

```rust
owner
declaration
name
occurrence
```

Do not replace it with a source offset or AST node identity.

## 5.4 Composition order is separate

`ApplicationRef.ordinal` remains the composition-order fact.

Artifact/fingerprint models must preserve the distinction:

```text
stable application identity
!=
composition ordinal
```

---

# 6. Reflection architecture

## 6.1 Canonical public ontology

P7 should implement the normative descriptive ontology from `reflection.md`, including the equivalent of:

```telos
DeclarationMetadata
StorageMemberDescriptor
DataComponentDescriptor
DataVariantDescriptor
AttributeApplicationDescriptor
AttributeTargetDescriptor
AttributeEffectDescriptor
AttributeStage
```

For methods, provenance augments the canonical existing method descriptor identity.

## 6.2 Safe effect categories

Ordinary runtime reflection may expose effect categories such as:

```text
HiddenState
StorageRepresentation
ImplementationTransform
ImplementationProvider
Registration
RuntimeMediation
```

It must not expose:

```text
hidden slot logical implementation type
physical P
physical slot representation
raw offsets
VM slot indexes
StorageCell
LayoutSlot
runtime representation ID
continuation cursor
Invocation internals
compiler context capability
live runtime policy state
```

## 6.3 Logical type rule

P5 representations never replace reflected logical `T` with physical `P`.

Example:

```text
storage member:
    logicalType = Timestamp

attribute application:
    effects = [StorageRepresentation]
```

not:

```text
storage member:
    logicalType = Int64
```

## 6.4 Viewer/access rules

Attribute metadata must obey the same viewer/world/access authority as adjacent reflection.

Attribute provenance must not become a private-member side channel.

## 6.5 Snapshot rules

Captured descriptor metadata belongs to the same frozen world/snapshot as its owner.

Later publication must not mutate previously captured descriptors.

## 6.6 Reflection migration boundary

If implementing the normative attribute descriptors requires completing a broad unrelated migration from current executable `DynamicMethod` tables to accepted `MethodDescriptor` tables, stop and classify that dependency.

P7 may add the minimum adapter/projection needed for normative attribute reflection, but may not silently absorb the entire reflection program.

---

# 7. Preferred artifact envelope

## 7.1 New section

Preferred design:

```rust
SectionKind::Attributes
```

with:

```rust
TAG_ATTRIBUTES: u32 = 9;
ATTRIBUTE_SECTION_SCHEMA_V1: u32 = 1;
```

## 7.2 New capability

Add an explicit capability bit conceptually equivalent to:

```rust
TeloscCapabilities::ATTRIBUTE_PUBLICATION
```

## 7.3 Required-section behavior

For an artifact whose semantics depend on attribute publication:

```text
ATTRIBUTE_PUBLICATION capability = true
ATTRIBUTES section = present
ATTRIBUTES section flags include REQUIRED
```

This provides:

```text
old reader + unknown required section
→ reject
```

instead of silently dropping semantics.

## 7.4 Missing-section rules

New reader behavior:

```text
capability absent + section absent
→ normalize to empty attribute publication

capability present + section absent
→ reject

section present + unsupported required schema
→ reject

section present + capability inconsistent
→ reject unless compatibility policy explicitly permits it
```

## 7.5 Executable schema

Preferred outcome:

```text
EXECUTABLE_SCHEMA_V14 remains unchanged
PORTABLE_BYTECODE_ABI_V7 remains unchanged
```

because P7 adds no bytecode instruction and does not mutate the executable-image wire shape.

If implementation discovers the dedicated section cannot safely carry required executable attribute authority, STOP before modifying schema 14 in place.

## 7.6 Semantic artifact ABI

VERIFY-FIRST decision:

```text
Option A:
    semantic_artifact_abi remains V3
    because independently versioned required extension sections are within V3 policy

Option B:
    introduce SEMANTIC_ARTIFACT_ABI_V4
    because authoritative compiler semantic capability has changed
```

Do not guess. Resolve against artifact compatibility policy in T3.

---

# 8. Attribute section conceptual schema

A concrete portable shape may be:

```rust
AttributeArtifactSectionV1 {
    modules: Vec<PortableModuleAttributePublicationV1>,
}
```

Each module row may contain:

```rust
PortableModuleAttributePublicationV1 {
    module: StableModuleRef,

    publications: Vec<PortableDeclarationAttributePublicationV1>,

    // module-owned executable publication records that do not naturally
    // belong to one declaration row may live here if required.
}
```

Declaration publication:

```rust
PortableDeclarationAttributePublicationV1 {
    owner: StableDeclarationRef,

    applications: Vec<PortableAttributeApplicationV1>,
    hidden_slots: Vec<PortableHiddenSlotV1>,
    chains: Vec<PortableAttributeChainV1>,
    representations: Vec<PortableRepresentationV1>,
    registrations: Vec<PortableRegistrationV1>,
    pending_providers: Vec<PortablePendingProviderV1>,
}
```

This is conceptual. The implementer must follow existing codec conventions and avoid redundant rows.

---

# 9. Portable identity requirements

Use stable portable identity types wherever already available.

## 9.1 Existing stable identity coverage

Relevant existing identities include:

```text
StableModuleRef
StableDeclarationRef
StableCallableRef
StableFieldRef
StableDataComponentRef
```

## 9.2 Portable attribute application identity

Conceptually:

```rust
PortableAttributeApplicationIdV1 {
    owner: PortableAttributeOwnerV1,
    declaration: StableDeclarationRef,
    name: Box<str>,
    occurrence: u32,
}
```

Owner variants should project from:

```text
Module
Declaration
Callable
Field
StoredProperty
DataComponent
```

using stable identities.

## 9.3 Storage identity

Portable `AttributeStorageId` must map exactly to:

```text
StableFieldRef
StableDataComponentRef
```

No selector-text-only fallback.

## 9.4 Forbidden durable identities

Never serialize as semantic authority:

```text
TypeId
Callable arena indexes
ObjRef
heap addresses
RuntimeTypeEnvironmentId
RepresentationRuntimeId
HashMap iteration position
AST address
filesystem path
debug-formatted identity
```

---

# 10. Semantic artifact authority

## 10.1 Import requirement

An attribute-bearing semantic artifact must be source-free complete for downstream attribute-aware compilation.

## 10.2 No hook replay

Artifact import must never invoke privileged hooks to rediscover accepted plans.

Forbidden:

```text
deserialize @Foo
→ invoke Foo.layout(...)
→ invoke Foo.implementation(...)
→ reconstruct plan
```

Required:

```text
decode accepted normalized publication
→ validate identities
→ reconstruct semantic authority
```

## 10.3 Internal table reconstruction decision

T5 must perform a focused consumer census for:

```text
attribute_analyses
privileged_attributes
pending_attribute_providers
```

For each consumer determine whether it requires:

1. exact current map reconstruction; or
2. the new normalized publication product.

Avoid persisting redundant compiler internals if downstream compilation can consume the normalized canonical product.

## 10.4 Passive metadata

Applications with no privileged effect are still semantic publication:

```text
effects = []
```

They must survive semantic artifact import and reflection.

---

# 11. Hidden-slot artifact persistence

Persist identity/schema, not offsets.

Required portable information:

```text
owner declaration
AttributeApplicationId
application-local key
logical type recipe
reservation/composition order
```

Load behavior:

```text
validate owner/application/key
→ reconstruct declaration-local hidden schema
→ combine with inherited layout rules
→ allocate/recompute physical slots
→ validate final mapping
```

Forbidden:

```text
serialized physical offset is trusted as authority
```

---

# 12. P3 chain artifact persistence

P7 consumes the final P3 chain recipe.

Portable shape must retain enough to reconstruct `Pending` state:

```text
exact stable CallableId

ordered mediators:
    application
    mediation tier
    composition ordinal
    wrapper frame
    canonical static runtime descriptor
    protocol/call evidence recipe

effective body:
    Declared
or
    Provided {
        application
        frame
        static provider descriptor
        evidence recipe
    }
```

Restore:

```text
portable chain recipe
→ validate/relocate
→ MethodAttributeChain::Pending
→ existing P3 ready-materialization path
```

Do not serialize:

```text
RuntimeAttributeChain::Ready
materialized wrapper Values
live method ObjRefs
active invocation state
```

---

# 13. P3 class-wide publication closure

P7 must consume the final P3 class-wide closure semantics.

The durable form must preserve the frozen publication result, including whichever final P3 identity is selected for:

```text
class owner
application
effective callable closure
per-callable mediation order
descendant publication boundaries
rest/open callable publication
```

Artifact loading must not recompute class-wide targets from a mutable runtime hierarchy.

If P3 lands a parametric deterministic closure recipe instead of an explicit callable list, P7 may persist that recipe only if it provably reconstructs the exact same publication world without source/hook replay.

---

# 14. P5 representation artifact persistence

P7 must consume the final P5 pending representation recipe.

Portable representation rows require at least:

```text
AttributeApplicationId
AttributeStorageId
static representation descriptor
logical type recipe
Physical=P type recipe/evidence
initialize witness recipe
read witness recipe
write witness recipe
```

For generic represented data:

```text
exact logical specialization T
→ exact Rep::Physical P
→ ProductSlotRepr(P)
→ exact physical ProductLayout
```

must be derivable after artifact load.

Do not serialize one declaration-global physical layout if P5 permits specialization-dependent `P`.

---

# 15. Registration artifact persistence

Persist registration publication inputs:

```text
application
exact stable target CallableId
static key recipe
static metadata recipe
checked specialization/evidence
```

Restore them into:

```text
ModuleLoweringSemantics.attribute_registrations
```

before initializer execution.

Then reuse the existing source-runtime path:

```text
module initializer succeeds
→ publish_module_attribute_registrations(...)
→ ModuleState::Initialized
```

Initializer or publication failure must leave no partial registration catalog.

Do not deserialize directly into the public runtime registration catalog.

---

# 16. Runtime materialization order

Required artifact load/materialization order:

```text
decode .telosc
    ↓
validate container compatibility
    ↓
decode + validate ATTRIBUTES section
    ↓
import canonical semantic attribute publication
    ↓
validate stable application/target/storage identities
    ↓
relocate static values / types / witness recipes
    ↓
reconstruct hidden-layout schemas
    ↓
materialize class/data physical layouts
    ↓
restore P3 MethodAttributeChain::Pending
    ↓
restore P5 representation pending recipes / registry inputs
    ↓
restore module registration lowering specs
    ↓
install module initializer
    ↓
run initializer
    ↓ success
publish registrations through existing source path
    ↓
ModuleState::Initialized
```

No registration becomes visible before initializer success.

---

# 17. Incremental architecture

## 17.1 First-class query

Add a declaration-scoped semantic query:

```rust
QueryKey::AttributePublication(DeclarationId)
```

and product:

```rust
SemanticProduct::AttributePublication(...)
```

if repository conventions support this cleanly.

If an equivalent existing product owner already exists by implementation time, use it instead of adding a duplicate.

## 17.2 Dependencies

The publication query should record dependencies on existing semantic queries where possible:

```text
AttributeArgument
StaticConstant
DeclarationSurface
CallableSignature
FieldSignature
HierarchyEdge
privileged conformance/dispatch products
provider availability
generic witness/evidence products
derivation products
class-wide publication closure inputs
```

## 17.3 Query-image persistence

Because attribute publication becomes a first-class incremental product, T8 must close its query-image/canonical semantic persistence story.

Audit:

```text
telos-semantic/src/db/key.rs
telos-semantic/src/db/product.rs
telos-semantic/src/db/query.rs
telos-semantic/src/db/fingerprint.rs
telos-compiler-artifact/src/query/**
semantic artifact query reconstruction
```

Do not leave attribute publication as an incremental-only in-memory product that disappears across semantic artifact import.

---

# 18. Fingerprint model

## 18.1 Product fingerprint

Hash normalized semantic publication, including as applicable:

```text
owner declaration
stable application identities
composition ordinals
canonical static attribute value identity
canonical target view
selected privileged protocol
normalized effect sequence

hidden slots:
    application
    key
    logical type

chains:
    exact callable
    mediator tier/order
    provider identity
    evidence/witness semantic identity

representations:
    exact storage identity
    representation descriptor
    logical/physical type semantic identity
    witness semantic identity

registrations:
    exact target
    normalized key
    normalized metadata

safe public provenance
```

## 18.2 Input fingerprint / dependency graph

Changes that force recomputation include:

```text
attribute constructor definition
imported constant used in configuration
numeric suffix binding
privileged protocol conformance
selected hook body
target signature
storage/member shape
superclass/publication closure
other application in same declaration transaction
provider availability
generic/conformance witness plan
logical component set
derivation dependencies
registration key/metadata
reflection publication inputs where separately cached
```

## 18.3 Important separation

Do not blindly hash every dependency fingerprint into product identity.

Correct behavior:

```text
dependency changes
→ recompute publication

normalized publication unchanged
→ product fingerprint may remain unchanged
→ downstream consumers may reuse
```

This preserves the existing `InputFingerprint` vs `ProductFingerprint` architecture.

## 18.4 Source ranges

Source ranges belong to input/diagnostic/presentation identity unless they are directly observable semantics.

A range-only edit must not change runtime publication product identity.

A composition-order edit must.

---

# 19. Deterministic ordering

Attribute rows must be encoded canonically.

Preferred ordering:

```text
module stable identity
→ owner stable declaration
→ application stable occurrence
→ effect category
→ target stable identity
→ effect-local canonical key/order
```

Never depend on:

```text
HashMap iteration order
heap allocation order
arena index order
process-local IDs
checkout path
debug formatting
```

Container section ordering remains canonical by `SectionKind`.

---

# 20. Validation requirements

The attribute section must fail closed before granting semantic/runtime authority.

## 20.1 Application validation

Validate:

```text
owner exists
attribute declaration exists
owner/declaration relationship is legal
application occurrence uniqueness
composition ordinal uniqueness/order where required
```

## 20.2 Hidden slot validation

Validate:

```text
owner declaration exists
application belongs to owner publication
key uniqueness
logical type recipe resolves
reservation order is canonical
```

## 20.3 Chain validation

Validate:

```text
callable exists
callable belongs to owning declaration/publication
application belongs to publication
tier/order agrees with normalized publication
provider target is exact
witness/call-environment recipes resolve
```

## 20.4 Representation validation

Validate:

```text
storage exists
storage belongs to owning declaration
logical type agrees with canonical declaration
P5 representation recipe is coherent
Physical=P evidence resolves
read/write/init witnesses resolve
```

## 20.5 Registration validation

Validate:

```text
target exists
application owns registration effect
key/metadata static recipes resolve
checked specialization/evidence resolves
```

## 20.6 Cross-section consistency

Attribute authority must agree with canonical semantic identity and executable ownership.

Do not accept a self-consistent attribute section that references semantic entities not admitted by the loaded semantic world.

---

# 21. Allocation-budget requirements

Add explicit bounded counts for:

```text
attribute modules
declaration publications
applications
effects per application
hidden slots
chains
mediators per chain
representations
registrations
pending providers
portable type recipes/references
portable static value references
witness/evidence references
provenance rows
```

Decoding pattern:

```text
child allocation transaction
→ decode
→ structural validate
→ referential validate
→ commit allocation ledger on success
```

Failure must not partially charge or publish authority.

---

# 22. Performance requirements

P7 metadata must remain off ordinary hot paths.

## 22.1 Undecorated send

Must remain:

```text
dispatch
→ selected method
→ body
```

No:

```text
scan Method.attributes
scan provenance
lookup publication table
discover no middleware
```

## 22.2 Decorated send

Must use the P3 frozen chain entry directly.

## 22.3 Unrepresented storage

Ordinary field/data access must not query representation provenance when no P5 representation applies.

## 22.4 Reflection query cost

Where publication-owned immutable Packs/views exist, do not clone whole metadata vectors on every reflection query.

---

# 23. Global invariants

| ID | Rule |
|---|---|
| **INV-01 ONE-ONTOLOGY** | Attribute metadata enriches canonical existing identities. |
| **INV-02 DESCRIPTOR-NOT-AUTHORITY** | Reflection descriptors grant no execution or compiler-elaboration authority. |
| **INV-03 LOGICAL-REFLECTION** | P5 physical `P` never replaces logical `T` in ordinary reflection. |
| **INV-04 SAFE-PROVENANCE** | Ordinary reflection exposes effect categories, not hidden/physical runtime implementation details. |
| **INV-05 DECLARATION-TRANSACTION** | One normalized publication product corresponds to one declaration transaction. |
| **INV-06 APPLICATION-STABLE** | `AttributeApplicationId` remains span-independent durable application identity. |
| **INV-07 ORDER-SEPARATE** | Stable application identity and composition ordinal are separate facts. |
| **INV-08 PUBLICATION-CANONICAL** | Reflection, artifacts and fingerprints consume one normalized publication product. |
| **INV-09 NO-RUNTIME-RECONSTRUCTION** | Runtime objects are not the source of semantic provenance. |
| **INV-10 NO-HOOK-REPLAY** | Artifact import never reruns privileged hooks. |
| **INV-11 PORTABLE-IDENTITY** | No process-local semantic/heap IDs become durable authority. |
| **INV-12 RECIPE-NOT-LIVE** | Artifacts persist compiler/Pending recipes, not live Ready runtime state. |
| **INV-13 OFFSET-REBUILT** | Hidden/physical offsets are reconstructed from semantic identity/order. |
| **INV-14 REQUIRED-ATTRIBUTE-AUTHORITY** | Attribute-dependent artifacts cannot be accepted without their authoritative attribute section. |
| **INV-15 OLD-READER-FAIL-CLOSED** | Unsupported readers reject authoritative attribute-bearing artifacts. |
| **INV-16 EXECUTABLE-ABI-STABLE** | No new bytecode instruction is introduced merely for persistence. |
| **INV-17 P3-PENDING-RESTORE** | Artifact chains re-enter the normal P3 Pending→Ready path. |
| **INV-18 P5-PENDING-RESTORE** | Artifact representations re-enter the normal P5 installation path. |
| **INV-19 REGISTRATION-ATOMIC** | Registrations publish only through the normal post-initializer source path. |
| **INV-20 PRODUCT-FINGERPRINT** | Normalized publication meaning has a dedicated semantic product fingerprint. |
| **INV-21 DEPENDENCY-PRECISE** | Dependency changes cause recomputation without gratuitously changing equal semantic products. |
| **INV-22 STRUCTURAL-IDENTITY-SEPARATE** | Behavior attributes do not contaminate type/route/callable structural identity. |
| **INV-23 SOURCE-PROVENANCE-SEPARATE** | Source ranges/presentation facts are not runtime publication identity. |
| **INV-24 DETERMINISTIC** | Portable rows serialize independent of process/path/allocation order. |
| **INV-25 VALIDATE-FAIL-CLOSED** | Stale/corrupt attribute identities or witnesses are rejected before authority is granted. |
| **INV-26 BUDGETED** | Attribute artifact decoding participates in transactional allocation budgets. |
| **INV-27 FOUR-PATH-EQUIVALENT** | Cold, incremental, semantic-artifact and executable-artifact semantics agree. |
| **INV-28 PASSIVE-COMPATIBLE** | Existing passive attribute values survive without duplication or semantic drift. |
| **INV-29 HOTPATH-NO-SCAN** | Ordinary execution does not rediscover policy by scanning attribute metadata. |
| **INV-30 SNAPSHOT** | Reflected provenance follows owning descriptor publication-world semantics. |

---

# 24. Work packages

---

## T0 — Dependency takeover and live-state reconciliation

### Purpose

Pin final upstream attribute semantics before P7 writes durable formats.

### Preconditions

P3 and P5 satisfy the hard execution gate.

### Required actions

1. Record live `feat-attributes` SHA.
2. Read:
   - P3 walkthrough;
   - P3 handoff;
   - P5 walkthrough;
   - P5 handoff;
   - current `CHECKPOINT.md`.
3. Diff current symbols against this plan.
4. Confirm final owners for:
   - P3 pending chain;
   - P3 class-wide closure;
   - P5 pending representation recipe;
   - P5 representation registry;
   - registration lowering/publication.
5. Update this plan's exact symbol map if names moved.
6. Mark P7 active in checkpoint metadata.

### Acceptance

No durable P7 type is authored against a guessed P3/P5 interface.

### STOP

Stop if P3/P5 semantics materially conflict with any invariant above.

---

## T1 — Reconcile reflection authority and freeze the public attribute descriptor API

### Purpose

Resolve normative `MethodDescriptor`/declaration metadata architecture against the current Universe implementation before reflection or artifact schemas are frozen.

### Read first

```text
docs/spec/lang/dispatch/callable-reflection.md
docs/spec/next/attributes/reflection.md
packages/universe/src/callable/method.telos
packages/universe/src/reflect/dynamic_route.telos
packages/universe/src/reflect/routes.telos
```

### Required decisions

Ratify:

- canonical descriptive method identity;
- passive attribute value owner;
- `attributeApplications` or equivalent provenance accessor;
- declaration metadata owner;
- storage-member metadata owner;
- data component/variant metadata owner;
- viewer/access/world behavior;
- safe effect categories.

### Required implementation boundary

P7 may add adapters/projections needed to expose normative descriptors.

P7 must not silently complete unrelated broad callable-reflection migration.

### Tests

Focused reflection type/API tests only.

### Acceptance

One implementable reflection model exists with no second decorated identity hierarchy.

---

## T2 — Publish canonical declaration-scoped AttributePublication semantic product

### Purpose

Create one normalized semantic source for reflection, artifacts, and fingerprints.

### Inputs

```text
attribute applications/analyses
privileged staging
pending providers
FrozenAttributePlan
P3 class-wide closure
P5 representations
```

### Required product

Add a declaration-scoped product equivalent to:

```rust
AttributePublicationProduct
```

and, preferably:

```rust
QueryKey::AttributePublication(DeclarationId)
SemanticProduct::AttributePublication(...)
```

### Required content

For every application:

```text
stable AttributeApplicationId
composition/source ordinal
retained passive value/static materialization reference
target view
stage
selected privileged protocol heads
safe normalized effect categories
```

For privileged effects include canonical compiler-owned semantic facts required by downstream artifact projection.

### Required dependency integration

Publication query must record existing semantic dependencies rather than manually re-hashing source.

### Tests

- multiple applications;
- passive-only application;
- transaction conflict;
- source-order composition;
- class-wide P3 result;
- P5 representation result;
- registration result.

### Acceptance

Reflection/artifact/fingerprint code no longer needs to reopen compiler transactions or inspect runtime objects.

---

## T3 — Add attribute artifact envelope, compatibility policy, codec skeleton, and allocation limits

### Purpose

Establish the durable persistence envelope before semantic/executable rows are added.

### Preferred implementation

Add:

```rust
SectionKind::Attributes
TAG_ATTRIBUTES = 9
ATTRIBUTE_SECTION_SCHEMA_V1 = 1
TeloscCapabilities::ATTRIBUTE_PUBLICATION
```

### Required behavior

- canonical section ordering;
- required-section old-reader rejection;
- capability/section consistency validation;
- schema validation;
- allocation budget;
- section digest participation;
- artifact digest participation.

### VERIFY-FIRST

Determine whether:

```text
SEMANTIC_ARTIFACT_ABI_V3
```

remains valid or must become V4.

### Compatibility rule

Do not mutate the executable schema-14 wire shape while continuing to call it schema 14.

### Tests

- unknown required section rejection;
- new capability with missing section rejection;
- old artifact without section accepted as empty publication;
- unsupported attribute schema rejection;
- allocation-limit failure;
- deterministic empty/minimal section roundtrip.

### Acceptance

A safe, independently versioned attribute authority envelope exists.

---

## T4 — Implement public viewer-safe attribute reflection

### Purpose

Expose T2 publication metadata through the normative reflection ontology.

### Required API families

Equivalent to:

```text
MethodDescriptor.attributeApplications
TypeConstructor.declarationMetadata(...)
Behavior.declarationMetadata
StorageMemberDescriptor
DataComponentDescriptor
DataVariantDescriptor
AttributeApplicationDescriptor
AttributeTargetDescriptor
AttributeEffectDescriptor
AttributeStage
```

Exact names follow final spec reconciliation.

### Required rules

- immutable observational data;
- no executable capability;
- no hidden/physical implementation details;
- logical type remains `T`;
- source order preserved where specified;
- private members filtered by existing viewer authority;
- snapshot immutability preserved.

### Runtime representation

Prefer publication-owned immutable Packs/views.

Avoid repeated large vector cloning.

### Tests

Coverage CV-01..08 plus passive-only application reflection.

### Acceptance

Reflection is descriptive, safe, ordered, viewer-correct, and independent of runtime installation topology.

---

## T5 — Implement semantic attribute artifact projection/import

### Purpose

Make source-free semantic snapshots preserve attribute compilation authority.

### Required work

1. Encode T2 canonical publication products in the attribute section.
2. Encode any additional semantic authority genuinely required by downstream lowering.
3. Perform a focused consumer census for:
   - `attribute_analyses`;
   - `privileged_attributes`;
   - `pending_attribute_providers`.
4. On import:
   - validate stable identities;
   - relocate static/type/evidence recipes;
   - reconstruct required semantic maps/products;
   - do not replay hooks.
5. Integrate with canonical semantic world/query-image ownership as required.

### Validation

Reject:

- missing owner/declaration;
- duplicate occurrence;
- invalid target category;
- stale protocol/witness references;
- inconsistent pending-provider identity;
- non-canonical ordering.

### Tests

- source-free downstream compile using imported attribute publication;
- passive-only application;
- privileged chain publication;
- registration publication;
- corrupted semantic rows;
- no-hook-replay instrumentation.

### Acceptance

Imported semantic state is attribute-complete for downstream compilation.

---

## T6 — Persist hidden layout and P3 executable chains

### Purpose

Remove the two current executable capture barriers.

### Hidden layout

Persist:

```text
owner
application
key
logical type recipe
reservation order
```

Never raw offset.

### P3 chains

Persist exact final P3 Pending recipe.

### Capture

Replace current explicit unsupported failures only after validation/materialization support exists.

### Validation

Cross-check hidden-slot/application ownership and exact callable identities.

### Materialization

Rebuild hidden slot layout and attach `MethodAttributeChain::Pending`.

### Tests

- hidden slot roundtrip;
- inherited hidden layout;
- generic hidden logical type if supported by P3/P4;
- implementation transform;
- provider;
- dynamic mediator;
- multiple same-tier wrappers;
- P3 class-wide closure;
- corrupted target/witness/application cases.

### Acceptance

Source and executable-artifact hidden state and mediation behavior match.

---

## T7 — Persist P5 representation and registration recipes

### Purpose

Close the remaining executable attribute publication products.

### P5 representation

Persist the final P5 pending recipe, including exact logical/physical specialization inputs and witnesses.

Restore through the normal P5 installation path.

### Registration

Persist registration lowering inputs.

Restore into:

```text
ModuleLoweringSemantics.attribute_registrations
```

before initialization.

Reuse:

```text
publish_module_attribute_registrations(...)
```

after successful initializer execution.

### Tests

- represented class field;
- represented data component;
- generic represented data with specialization-specific `P`;
- logical reflection remains `T`;
- initializer success publishes registrations;
- initializer failure publishes none;
- malformed representation/witness/storage rows rejected.

### Acceptance

P5 and P4.2 observable behavior survives executable artifact loading without a second runtime kernel.

---

## T8 — Complete attribute publication fingerprints, dependency edges, and query-image persistence

### Purpose

Make incremental attribute compilation precise.

### Required additions

Implement:

```text
attribute publication input fingerprint
attribute publication product fingerprint
dependency recording
query-image persistence/reconstruction
```

### Product fingerprint rules

Hash normalized semantic output.

Do not hash incidental source location or process-local identity.

### Dependency rules

Record changes in:

```text
attribute constructor
constants
suffix binding
conformance
hook body
target signature
storage shape
hierarchy/publication closure
other declaration-local application
provider availability
witness plan
logical derivation inputs
registration key/metadata
```

### Required invalidation behavior

```text
dependency changed + publication unchanged
→ recompute
→ same product fingerprint
→ downstream reuse allowed
```

### Tests

- argument change invalidates;
- witness change invalidates;
- provider availability invalidates;
- class hierarchy closure invalidates;
- same semantic value from different spelling stays semantically equal;
- range-only movement does not change product fingerprint;
- same-tier order change does change product fingerprint.

### Acceptance

Incremental reuse is precise and does not contaminate structural identity.

---

## T9 — Build four-path differential equivalence and hostile artifact matrix

### Purpose

Use source semantics as the oracle for all persistence paths.

### Four paths

For every reference program:

```text
A. clean source
B. incremental second build
C. semantic-artifact dependency reconstruction
D. executable-artifact load
```

### Reference cases

At minimum:

```text
passive metadata
hidden state
implementation transform
implementation provider
dynamic mediation
multiple wrapper composition
class-wide P3 mediation
P5 field representation
P5 data representation
P5 generic specialization
registration
generic evidence/call environment
```

### Normalize observables

Compare:

```text
program result/output
safe reflection descriptors
registration catalog
canonical stable declaration identities
logical represented values
```

Do not compare:

```text
ObjRef
heap addresses
runtime environment IDs
physical offsets
debug text
```

### Hostile artifact mutations

Mutate and reject:

```text
stale application
wrong owner
wrong callable
wrong storage
wrong witness
wrong provider
duplicate hidden key
bad order
missing capability section
invalid schema
allocation overflow
non-canonical row order
```

### Acceptance

All reference families agree A=B=C=D; corrupted artifacts fail closed.

---

## T10 — Determinism, compatibility, and runtime no-scan proof

### Purpose

Certify durable bytes and protect runtime architecture.

### Determinism

Run fresh-process and checkout-path tests for attribute-bearing artifacts.

Assert stable:

```text
attribute section bytes/digest
semantic digest as required
artifact digest
normalized publication fingerprints
```

### Compatibility

Verify:

```text
old artifact without attributes → accepted as empty publication
new required attribute artifact → old reader fails closed
unsupported attribute section schema → rejected
executable schema 14 compatibility preserved if T3 selected that path
portable bytecode ABI 7 preserved
semantic artifact ABI policy matches T3 decision
```

### Runtime no-scan proof

Prove:

```text
undecorated method send:
    no attribute vector scan
    no provenance scan
    no publication lookup

unrepresented storage access:
    no representation provenance lookup
```

Use existing instrumentation/path counters if available. Do not create a large benchmark framework solely for P7.

### Acceptance

Attribute durability is deterministic and ordinary hot paths remain unchanged in architecture.

---

## T11 — Final ATTR001 certification and promotion bookkeeping

### Purpose

Run bounded broad gates and state final status truthfully.

### Preconditions

T1–T10 focused gates pass.

### Required work

1. Run affected-crate suites.
2. Run required Universe/attribute integration suites.
3. Run bounded workspace/release gates prescribed by repository workflow.
4. Classify every failure:
   - ATTR001-owned regression;
   - adjacent architecture issue;
   - pre-existing baseline;
   - infrastructure/flaky.
5. Fix ATTR001-owned failures.
6. Do not absorb unrelated baseline cleanup into P7.
7. Update:
   - `CHECKPOINT.md`;
   - P7 walkthrough;
   - P7 handoff;
   - stale attribute completion docs if necessary.

### Completion status rules

Only claim:

```text
RELEASE_COMPLETE
```

if required broad gates pass with no unclassified blockers.

Otherwise use an explicit status such as:

```text
ATTR001_IMPLEMENTATION_COMPLETE / BASELINE_BLOCKED
```

with named external blockers.

---

# 25. Coverage matrix

The plan must preserve or create concrete tests covering all IDs below.

| ID | Coverage |
|---|---|
| CV-01 | Method-level attribute applications reflect in source order. |
| CV-02 | Passive attribute values remain observable through canonical reflection. |
| CV-03 | Implementation transform provenance is descriptive only. |
| CV-04 | Provider provenance is descriptive only. |
| CV-05 | Runtime mediation provenance is descriptive only. |
| CV-06 | Storage representation provenance does not expose physical `P` or offsets. |
| CV-07 | Viewer filtering hides inaccessible storage/component metadata. |
| CV-08 | Captured descriptor provenance obeys publication-world snapshot semantics. |
| CV-09 | Semantic artifact roundtrip preserves normalized attribute publication. |
| CV-10 | Hidden-slot executable artifact roundtrip succeeds. |
| CV-11 | P3 executable chain artifact roundtrip succeeds. |
| CV-12 | P5 represented field artifact roundtrip succeeds. |
| CV-13 | P5 represented data component artifact roundtrip succeeds. |
| CV-14 | Registration artifact roundtrip succeeds. |
| CV-15 | Stale exact callable identity is rejected. |
| CV-16 | Stale/invalid storage identity is rejected. |
| CV-17 | Invalid P3 witness/evidence recipe is rejected. |
| CV-18 | Invalid P5 representation witness/evidence recipe is rejected. |
| CV-19 | Hidden-slot application/key ownership mismatch is rejected. |
| CV-20 | Attribute configuration change invalidates publication product. |
| CV-21 | Imported constant dependency change invalidates publication. |
| CV-22 | Privileged conformance/witness change invalidates publication. |
| CV-23 | Target declaration/storage shape change invalidates publication. |
| CV-24 | Unrelated source movement does not perturb semantic publication identity. |
| CV-25 | Clean source and incremental second build are observably equivalent. |
| CV-26 | Clean source and semantic-artifact downstream compile are equivalent. |
| CV-27 | Clean source and executable-artifact runtime are equivalent. |
| CV-28 | All four paths produce equivalent safe reflection and registration observables. |
| CV-29 | Attribute-bearing artifact bytes/digests are deterministic. |
| CV-30 | Undecorated send performs no attribute/provenance discovery scan. |
| CV-31 | Unrepresented storage access performs no representation discovery scan. |
| CV-32 | Old supported artifacts without attribute section still load under policy. |
| CV-33 | Executable/semantic compatibility versions remain truthful. |
| CV-34 | `AttributePublication` is declaration-transaction scoped. |
| CV-35 | Range-only source movement preserves publication product fingerprint. |
| CV-36 | Same-tier application reorder changes publication fingerprint and runtime order. |
| CV-37 | Semantic artifact import restores authority without invoking privileged hooks. |
| CV-38 | Imported snapshots no longer blindly empty required attribute semantic authority. |
| CV-39 | Hidden-slot load recomputes offsets from identity/order. |
| CV-40 | Old reader rejects unknown required ATTRIBUTES section. |
| CV-41 | New reader accepts old artifact with no attribute capability/section as empty publication. |
| CV-42 | Attribute capability with missing section is rejected. |
| CV-43 | Unsupported attribute section schema is rejected. |
| CV-44 | Attribute section allocation-limit violation fails transactionally. |
| CV-45 | Passive application with zero privileged effects survives artifact roundtrip. |
| CV-46 | Passive value and provenance refer to the same logical application/target after load. |
| CV-47 | Witness/conformance change invalidates publication with unchanged source arguments. |
| CV-48 | P3 class-wide frozen publication closure survives semantic artifact load. |
| CV-49 | P3 class-wide executable mediation survives executable artifact load. |
| CV-50 | P5 generic representation load re-derives specialization-specific physical layout from exact `P`. |
| CV-51 | Artifact-loaded registrations publish only after initializer success. |
| CV-52 | Initializer failure leaves artifact-loaded registration catalog unchanged. |
| CV-53 | Attribute section is fresh-process and checkout-path deterministic. |
| CV-54 | Ordinary un-decorated/unrepresented runtime paths do not consult publication metadata. |

---

# 26. Verification gates

## G0 — Dependency gate

Pass only when P3/P5 final handoffs are pinned and incorporated.

## G1 — Reflection authority

Required:

```text
CV-01..08
CV-45
CV-46
```

## G2 — Canonical publication product

Required:

```text
CV-34
CV-35
CV-36
CV-47
```

plus declaration transaction semantic unit tests.

## G3 — Artifact envelope and compatibility

Required:

```text
CV-40
CV-41
CV-42
CV-43
CV-44
```

## G4 — Semantic artifact closure

Required:

```text
CV-09
CV-26
CV-37
CV-38
CV-45
CV-48
```

## G5 — Hidden layout + P3 chains

Required:

```text
CV-10
CV-11
CV-15
CV-17
CV-19
CV-39
CV-49
```

## G6 — P5 representation + registration

Required:

```text
CV-12
CV-13
CV-14
CV-16
CV-18
CV-50
CV-51
CV-52
```

## G7 — Incremental precision

Required:

```text
CV-20..24
CV-35
CV-36
CV-47
```

## G8 — Four-path differential oracle

Required:

```text
CV-25..28
```

plus every reference family listed in T9.

## G9 — Determinism / compatibility / runtime path

Required:

```text
CV-29
CV-30
CV-31
CV-32
CV-33
CV-53
CV-54
```

## G10 — Final certification

Run bounded affected-crate and repository-required broad gates.

No unclassified ATTR001-owned failure may remain.

---

# 27. Exact repository impact map

The implementation agent must revalidate exact symbols at T0, but the expected impact map is:

## 27.1 Specs / implementation bookkeeping

```text
docs/spec/next/attributes/reflection.md
docs/spec/next/attributes/composition-and-materialization.md
docs/spec/next/attributes/lifecycle.md
docs/spec/lang/dispatch/callable-reflection.md            # normative authority; edit only if reconciliation requires
docs/implementation/ATTR001-attributes/CHECKPOINT.md
```

## 27.2 Universe reflection

```text
packages/universe/src/callable/method.telos
packages/universe/src/reflect/dynamic_route.telos
packages/universe/src/reflect/routes.telos
packages/universe/src/reflect/.telos
packages/universe/src/.telos
```

Potential new attribute reflection module:

```text
packages/universe/src/reflect/attribute.telos
```

if consistent with package organization.

## 27.3 Semantic identity/publication

```text
telos-semantic/src/attribute_analysis.rs
telos-semantic/src/attribute_staging.rs
telos-semantic/src/snapshot.rs
telos-core/src/compiler/attribute_plan.rs
telos-core/src/compiler/attribute_elaboration.rs
```

## 27.4 Semantic DB / incremental

```text
telos-semantic/src/db/key.rs
telos-semantic/src/db/product.rs
telos-semantic/src/db/query.rs
telos-semantic/src/db/fingerprint.rs
telos-semantic/src/db/dependency.rs
```

## 27.5 Artifact container

```text
telos-compiler-artifact/src/section.rs
telos-compiler-artifact/src/header.rs
telos-compiler-artifact/src/container.rs
telos-compiler-artifact/src/lib.rs
telos-compiler-artifact/src/payload.rs
```

Likely new:

```text
telos-compiler-artifact/src/attribute.rs
```

or equivalent module hierarchy.

## 27.6 Artifact build/staging

```text
telos-core/src/modules/canonical_artifact.rs
telos-core/src/modules/telosc_staging.rs
```

## 27.7 Semantic artifact projection/import

```text
telos-semantic/src/artifact/import.rs
telos-core/src/artifact/semantic.rs
telos-core/src/artifact/semantic_materialize.rs
```

plus the actual semantic projection owner discovered at T0.

## 27.8 Executable capture/validation/materialization

```text
telos-core/src/artifact/capture.rs
telos-core/src/artifact/validate.rs
telos-core/src/artifact/materialize.rs
telos-core/src/artifact/canonicalize.rs
```

## 27.9 Runtime lowering/install

```text
telos-core/src/modules/semantic_lowering.rs
telos-core/src/modules/initialize.rs
telos-core/src/vm/attribute.rs
```

plus final P5 runtime owners.

## 27.10 Query-image persistence

```text
telos-compiler-artifact/src/query/**
```

and semantic canonical-image import/export owners discovered at T8.

---

# 28. Focused test impact map

Likely test extension points:

```text
telos-compiler-artifact/tests/container_test.rs
telos-compiler-artifact/tests/hostile_matrix_test.rs
telos-compiler-artifact/tests/round_trip_test.rs
telos-compiler-artifact/tests/executable_image_codec_test.rs
telos-compiler-artifact/tests/query_portable_fingerprint_test.rs

telos-semantic/tests/semantic/artifact_allocation.rs
telos-semantic/tests/semantic/incremental/*

telos-core/tests/core/modules/canonical_artifact.rs
telos-core/tests/core/modules/package_artifact.rs
telos-core/tests/core/execution/artifact_side_tables.rs
telos-core/tests/incremental.rs

attribute-focused telos-core language/integration fixtures
```

Use existing source-free/fresh-process/determinism harnesses rather than building parallel infrastructure.

---

# 29. STOP / CONSULT triggers

Stop and consult rather than improvising if implementation appears to require any of the following:

1. using runtime VM objects as the source of attribute provenance;
2. replaying privileged attribute hooks during artifact import;
3. serializing `RuntimeAttributeChain::Ready`;
4. serializing P5 `StorageCell`, activation tokens, runtime representation IDs, or live heap values as authority;
5. trusting serialized hidden/physical offsets;
6. exposing physical `P` through ordinary runtime reflection;
7. treating executable `DynamicMethod` identity as the normative replacement for accepted `MethodDescriptor` without reconciliation;
8. completing the entire unrelated callable-reflection migration inside P7;
9. changing executable schema-14 wire records while still labeling them schema 14;
10. adding new bytecode solely for attribute persistence;
11. permitting old readers to silently ignore attribute semantics;
12. hashing raw `TypeId`, `ObjRef`, runtime environment IDs, filesystem paths, or debug strings;
13. folding behavior attributes into structural callable/route/type identity;
14. making source spans part of runtime publication semantic identity without a real observable requirement;
15. duplicating registration publication instead of using the existing source lifecycle;
16. introducing a second artifact-only chain execution kernel;
17. introducing a second artifact-only representation execution kernel;
18. accepting a stale target/witness because text names happen to match;
19. bypassing allocation accounting;
20. weakening determinism assertions;
21. weakening P3/P5 invariants to make serialization easier;
22. requiring a semantic artifact ABI bump without documenting old/new compatibility behavior;
23. requiring a new stable identity category that cannot be represented without changing global identity policy;
24. finding source/artifact behavioral divergence after one bounded corrective attempt where two fixes imply materially different semantics.

---

# 30. VERIFY-FIRST questions

These questions are intentionally deferred to implementation start because they depend on final P3/P5 and repository compatibility state.

## VF-01 — Semantic artifact ABI

Does authoritative required `ATTRIBUTES` section support remain within semantic artifact ABI V3, or require V4?

## VF-02 — Reflection migration seam

Can normative `MethodDescriptor` attribute provenance be implemented through an existing internal descriptor/materializer, or does the accepted reflection architecture remain too incomplete?

## VF-03 — Publication product storage

Preferred:

```text
DB product = incremental owner
snapshot index = immutable published projection
```

Confirm repository conventions before choosing exact storage.

## VF-04 — Legacy internal semantic maps

Which current maps must be exactly reconstructed after artifact import:

```text
attribute_analyses
privileged_attributes
pending_attribute_providers
```

versus which can become consumers of canonical publication?

## VF-05 — P3 class-wide portable shape

Use final P3 handoff.

## VF-06 — P5 representation portable shape

Use final P5 handoff.

---

# 31. Commit slicing guidance

The implementation should use coherent large commits, each leaving the repository type-checkable and focused tests green.

Recommended slices:

```text
Commit A:
reflection authority reconciliation + canonical AttributePublication product

Commit B:
ATTRIBUTES section envelope + compatibility + codec + limits

Commit C:
public attribute reflection

Commit D:
semantic artifact projection/import + query-image closure

Commit E:
hidden-layout + P3 chain executable persistence

Commit F:
P5 representation + registration executable persistence

Commit G:
incremental fingerprints/dependencies

Commit H:
four-path equivalence + hostile validation

Commit I:
determinism/no-scan/certification docs
```

Do not combine unresolved artifact compatibility changes with runtime semantics changes in one patch.

---

# 32. Development verification discipline

During implementation:

1. run focused tests for the current task;
2. use `cargo check` or equivalent affected-crate compile checks between structural changes;
3. do not repeatedly run broad workspace suites during early development;
4. after each durable artifact format change, run:
   - codec roundtrip;
   - hostile validation;
   - allocation limit tests;
   - deterministic encoding test;
5. after each runtime materialization change, run the exact source/artifact differential case;
6. after fingerprint changes, run incremental recomputation metrics/case tests;
7. reserve broad certification for T11.

---

# 33. Checkpoint bookkeeping

## At P7 start

Record:

```text
P7 status = IN_PROGRESS
P3 completion revision
P5 completion revision
live feat-attributes revision
semantic artifact ABI
executable schema
portable bytecode ABI
attribute section schema
```

## During implementation

Update checkpoint after:

1. reflection authority freeze;
2. canonical publication product;
3. artifact envelope decision;
4. semantic artifact closure;
5. hidden/P3 executable barrier retirement;
6. P5/registration executable closure;
7. incremental fingerprint integration;
8. differential matrix;
9. determinism/compatibility certification.

## At completion

Record exact:

```text
Status
Completion
Verification
Commits
Focused gate evidence
Broad gate evidence
Baseline blockers
Remaining non-ATTR001 issues
Next action
```

---

# 34. Walkthrough deliverable

Create:

```text
docs/implementation/ATTR001-attributes/ATTR001.C1.P7-walkthrough.md
```

It must contain:

- final reflection authority ruling;
- final public descriptor API;
- canonical `AttributePublication` product diagram;
- declaration transaction → publication flow;
- attribute artifact section schema;
- compatibility capability/required-section behavior;
- semantic artifact import flow;
- hidden-slot reconstruction flow;
- P3 chain pending restoration flow;
- P5 representation pending restoration flow;
- registration post-init publication flow;
- fingerprint/input/product rules;
- query-image integration;
- hostile validation matrix;
- four-path differential matrix;
- determinism evidence;
- no-scan evidence;
- exact CV-01..54 results;
- broad verification classification.

---

# 35. Handoff deliverable

Create:

```text
docs/implementation/ATTR001-attributes/ATTR001.C1.P7-handoff.md
```

If ATTR001 is fully complete, this becomes a promotion/maintenance handoff.

If broad repository gates are blocked by unrelated baseline failures, the handoff must state:

```text
ATTR001 implementation status
focused verification status
named external baseline blockers
why those blockers are not attribute-owned
```

Do not use vague “mostly complete” language.

---

# 36. Completion truth table

```text
public descriptor structs exist
!=
reflection semantics verified

attribute section encodes/decodes
!=
semantic source-free authority restored

hidden slots serialize
!=
physical offsets correctly rebuilt

chains serialize
!=
P3 runtime behavior equivalent

representations serialize
!=
P5 exact-P specialization equivalent

registrations serialize
!=
initializer failure atomicity preserved

publication fingerprint exists
!=
dependency graph is precise

four-path focused matrix green
!=
artifact deterministic

artifact deterministic
!=
workspace certified

workspace blocked by unrelated baseline
!=
ATTR001 implementation failure
```

Use status metadata accordingly.

---

# 37. Definition of Done

P7 is complete only when all applicable statements are true:

```text
[ ] one normative reflection ontology is implemented or correctly bridged
[ ] declaration-scoped canonical AttributePublication product exists
[ ] attribute publication is a first-class incremental semantic product
[ ] authoritative attribute artifact envelope exists
[ ] old readers fail closed on new required attribute authority
[ ] semantic artifact import restores attribute compilation authority
[ ] privileged hooks are not replayed
[ ] hidden layout survives executable artifact loading
[ ] P3 chains survive executable artifact loading through Pending restoration
[ ] P5 representations survive executable artifact loading through Pending restoration
[ ] registration recipes restore into normal module lowering
[ ] registration publication remains post-initializer and atomic
[ ] logical reflection remains logical T
[ ] structural type/route/callable identity remains attribute-independent
[ ] publication fingerprints are semantic and deterministic
[ ] dependency invalidation is precise
[ ] query-image/source-free incremental state is complete
[ ] hostile artifacts fail closed
[ ] allocation limits cover new section
[ ] clean/incremental/semantic-artifact/executable-artifact behavior agrees
[ ] attribute artifact bytes/digests are process/path deterministic
[ ] undecorated/unrepresented hot paths remain scan-free
[ ] CV-01..54 are mapped to concrete tests/results
[ ] final broad gates are run and classified
[ ] checkpoint, walkthrough, and handoff are current
```

---

# 38. Plan self-review checklist

Before implementation begins, confirm this plan still satisfies:

```text
[ ] P3/P5 interfaces are final
[ ] no runtime object is treated as semantic provenance authority
[ ] no privileged hook replay is required
[ ] no raw offset is durable semantic truth
[ ] physical P stays private to implementation/artifact authority
[ ] reflection stays observational
[ ] structural identity remains independent
[ ] application identity remains span-independent
[ ] composition order remains separately preserved
[ ] artifact extension fails closed for old readers
[ ] executable schema 14 is not silently mutated
[ ] bytecode ABI is unchanged unless independently justified
[ ] semantic artifact ABI policy is explicit
[ ] incremental product/input fingerprints are separated
[ ] allocation accounting is transactional
[ ] deterministic ordering is explicit
[ ] common source/runtime installers are reused
[ ] four-path differential verification is the primary behavioral oracle
```

---

# 39. Final architectural summary

P7 must leave ATTR001 with one coherent end-to-end model:

```text
                         SOURCE SEMANTICS
                              │
                              ▼
                declaration attribute transaction
                              │
                              ▼
                     FrozenAttributePlan
                              │
                              ▼
                 AttributePublicationProduct
                     /        |         \
                    /         |          \
                   ▼          ▼           ▼
             Reflection   Incremental   Artifact
                              │           │
                              │           ▼
                              │    ATTRIBUTES section
                              │           │
                              │           ▼
                              │    validate + relocate
                              │           │
                              └──────┬────┘
                                     ▼
                          common runtime installers
                         /          |          \
                        ▼           ▼           ▼
                  hidden layout   P3 chain   P5 representation
                                               |
                                               ▼
                                     registration lowering
                                               |
                                               ▼
                                      module initializer
                                               |
                                               ▼
                                  atomic registration publish
```

The final governing rule is:

> **Persist frozen semantic publication and compiler-certified pending runtime recipes; never persist the mutable/runtime consequences of having installed them.**

That rule preserves the architecture established by the preceding ATTR001 phases:

- **P3:** mediation executes compiler-certified frozen evidence rather than rediscovering dispatch authority;
- **P5:** the semantic world remains logical `T`, while physical storage is actually `P`;
- **P7:** every persisted and incremental representation reconstructs those same semantics without source replay, runtime inference, identity drift, or compatibility ambiguity.

Once P7 passes its focused gates and bounded final certification, ATTR001 can truthfully move from an implementation program to a completed, artifact-closed language feature.
