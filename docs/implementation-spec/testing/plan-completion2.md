# Complete implementation and architectural requirements

The repository is now past the point where the main problem is “implement attributes.” The core ATTR001 architecture exists. The remaining program is a **closure and stabilization program** across semantic authority, artifact equivalence, test planning, package integration, and release verification.

The implementation should be driven by one rule:

> **Do not add new semantic authorities while completing the branch. Finish the existing ones, make source/incremental/artifact/runtime paths converge on them, and freeze selection/identity boundaries before execution.**

The current `feat-attributes` architecture is strongest where it separates identities and authorities explicitly; the remaining bugs mostly occur where a later layer still reconstructs, approximates, or defers an earlier semantic decision.

---

# 1. Target end-state architecture

The complete system should look like this:

```text
Telos source
    │
    ├── declarations / callables / modules
    │
    └── attribute applications
            │
            ▼
telos-semantic
    canonical declaration identity
    canonical callable identity
    canonical attribute application identity
    staged attribute protocol execution
    canonical testing-registration product
    exact semantic dependency graph
            │
            ▼
Frozen semantic/compiler products
    attribute publication product
    effective route sets
    physical-storage recipes
    testing registrations
    static callable programs
            │
            ▼
Artifact projection
    SEMANTIC_WORLD
    QUERY_IMAGE
    ATTRIBUTES
    TEST_CATALOG_V2
    TEST_ENTRIES
    PORTABLE_EXECUTABLE
            │
            ▼
Artifact import / source-free reconstruction
    same semantic authority
    no source-hook replay
    no identity reconstruction from display strings
            │
            ▼
VM/runtime
    compiler-certified mediation chains
    VM-issued attribute capabilities
    private test-entry adapters
    representation/storage callbacks
            │
            ▼
Archon
    PackageTestTopology
        ↓
    WorkspaceTestCatalog
        ↓
    WorkspaceTestPlan
        ↓
    execute frozen plan
        ↓
    authoritative event/result/state update
```

The critical architectural invariant is that **each arrow is a projection, not a second ontology**.

---

# 2. Identity model that must remain fixed

The branch already has the right conceptual separation. Completion work must preserve it.

| Domain | Canonical identity | Meaning |
|---|---|---|
| Package | package name/version/project identity | Logical package authority |
| Module | `ModuleId` / module project + path | Semantic module identity |
| Declaration | `DeclarationId` | Type/data/class/trait authority |
| Callable | `CallableId` | Canonical callable declaration |
| Attribute application | `AttributeApplicationId` / related semantic IDs | Exact applied attribute occurrence |
| Runtime test | `StableTestId` | Persistent logical test identity |
| Built artifact | `ArtifactIdentity` | Exact build generation |
| Executable test entry | `TestEntryId` | Artifact-local invocation authority |
| Test invocation | StableTestId + ordinal + run | Exact test instance |
| Runtime attribute slot | compiler/VM-issued capability identity | Runtime-only storage/mediation authority |

Never collapse:

```text
StableTestId == TestEntryId
```

or:

```text
package identity == artifact identity
```

or:

```text
module == test target
```

or:

```text
public catalog descriptor == callable capability
```

Those distinctions are foundational.

---

# 3. Testing architecture: complete the global planning boundary

This is the most important unfinished architectural slice outside semantic incremental correctness.

## Current state

`archon/src/cli.rs` now contains:

```rust
WorkspaceTestCatalog
WorkspaceTestPlan
CatalogedPackage
CatalogedRuntimeTarget
CatalogedV2Target
CatalogedV1Target
```

and the old “execute target immediately while traversing workspace” design has been partially replaced.

The explicit unknown-ID bug is now addressed: all requested IDs are collected and validated before V2 execution.

However, the current `WorkspaceTestPlan` is **not yet the canonical frozen execution plan**.

It presently stores mostly cataloged package/target state:

```rust
struct WorkspaceTestPlan {
    packages: Vec<CatalogedPackage>,
    source_shard_cursor: usize,
}
```

while significant selection still occurs elsewhere.

## Required final shape

The planning boundary should own explicit executable selections.

Conceptually:

```rust
pub struct WorkspaceTestPlan {
    pub run_identity: TestRunIdentity,
    pub root_seed: i64,

    pub runtime: Vec<PlannedRuntimeTarget>,
    pub source: Vec<PlannedSourceTest>,
    pub legacy: Vec<PlannedLegacyTarget>,
}
```

A modern runtime entry should contain at least:

```rust
pub struct PlannedRuntimeTest {
    pub stable_test_id: StableTestId,
    pub entry_id: TestEntryId,
    pub ordinal: u32,
}
```

and its target should retain:

```text
package identity
structured target identity
artifact path
dependency artifacts
ArtifactIdentity
selected entries
```

Execution must not re-run selectors.

## What must move into planning

The following decisions currently happen too late and should be moved before first test invocation:

```text
V1 test selection
source fixture filter/ID/failed/shard selection
--changed target skipping
all explicit-ID validation
global deterministic shard assignment
legacy-catalog capability validation
replay target resolution
```

The invariant should be:

```text
build/discover/catalog
        ↓
select
        ↓
validate
        ↓
freeze
        ↓
execute
```

not:

```text
partially select
        ↓
validate IDs
        ↓
execute target A
        ↓
plan source/V1 target B
```

## Key files

### `archon/src/cli.rs`

Principal symbols:

```text
run_test_command
WorkspaceTestRequest

WorkspaceTestCatalog
WorkspaceTestCatalog::collect_package
WorkspaceTestCatalog::plan

WorkspaceTestPlan

TestRunSummary
TestRunSummary::execute_plan
TestRunSummary::finish

prepare_v2_direct_plan
run_v2_direct_target

TestStateStore
TEST_STATE_SCHEMA_V2
test_state_target_key
```

This file currently owns too much of the architecture. Once semantics stabilize, moving workspace catalog/plan types into a dedicated module would improve ownership.

### `archon/src/test_plan.rs`

Principal symbols:

```text
TestPlanOptions
TestShardSpec

TestPlanV2
TestPlanV2::build
TestPlanV2::build_with_options
TestPlanV2::verify_against

PlanError

TestPlan
```

`TestPlanV2` should remain the **per-artifact selector**, but the workspace planner should compose it into a higher-level immutable plan.

Legacy `TestPlan` should remain compatibility-only.

### `archon/src/source_test/mod.rs`

Principal symbols:

```text
plan_source_fixtures
catalog_source_fixtures
run_source_lane
run_source_fixtures
SourceLaneReport
```

The current `run_source_lane()` mixes planning and execution.

The completion architecture should split this into something equivalent to:

```text
discover_source_tests
plan_source_tests
execute_source_plan
```

### `archon/src/source_test/fixture.rs`

Principal symbols:

```text
SourceTestId
DiscoveredFixture
discover_fixtures
```

The existing source identity scheme should be preserved.

---

# 4. Deterministic workspace selection

Sharding, filtering and history must be independent of runtime scheduling.

The canonical pre-execution enumeration should be explicitly defined.

A suitable ordering is:

```text
workspace member selection order
→ PackageTestTopology target order
→ structured target role/name
→ canonical catalog registration order
→ canonical source fixture path
```

Then apply:

```text
lane
∩ target selection
∩ StableTestId selection
∩ kind
∩ tags
∩ failed history
∩ changed history
∩ text filter
∩ deterministic shard
```

The implementation may optimize intersection order internally, but **the resulting canonical order must be stable**.

Never shard by:

```text
thread
completion order
runtime scheduler position
```

---

# 5. `--changed` belongs to planning, not execution

Current `--changed` target skipping still occurs in `TestRunSummary::execute_plan()`.

Architecturally it should happen before execution.

The current intended semantics are correctly limited to:

```text
target ArtifactIdentity unchanged
→ skip full target
```

Do **not** expand this branch into semantic per-test changed dependency tracking.

That belongs to a future program.

For this branch:

```text
--changed == target/artifact selection
```

is sufficient, but the decision needs to be reflected in `WorkspaceTestPlan`.

---

# 6. Source/runtime lanes must share planning, not merely IDs

The architecture specification is correct that source and runtime testing may use different physical engines.

They should still share:

```text
StableTestId
selection
history
sharding
reporting
run identity
```

The current code shares much of this, but source selection remains inside the execution phase.

The final architecture needs:

```text
source fixture discovery
        ↓
WorkspaceTestCatalog
        ↓
global selector
        ↓
PlannedSourceTest
        ↓
source execution engine
```

This also preserves:

> Source tests remain discoverable even if a runtime artifact cannot be built.

Relevant invariant:

```text
ARCH-TEST-SOURCE-PRE-ARTIFACT
```

---

# 7. Test registration semantic authority

This subsystem is now mostly correct, but two important hardening requirements remain.

## Key file

### `telos-semantic/src/testing_attribute.rs`

Principal symbols:

```text
TestingPackageAuthority

TestingRegistrationKeyKind
registration_key_kind_authorized

TestRegistrationKind
TestIsolation

EffectiveTestPolicy
EffectivePropertyPolicy
PropertySettingsPolicy

TestRegistration
TestRegistrationIssue
TestRegistrationProduct

build_registration_product
import_catalog_product

validate_primary_registration_shape
validate_property_registrations

check_test_site
check_example_site
check_bench_site
check_property_site

extract_property_policy_for_callable
```

---

# 8. Fix effective return-type validation

The new canonical validation function is the correct architectural place:

```rust
validate_primary_registration_shape(...)
```

but its result validation is currently too permissive.

For Test / Example / Property, it effectively accepts:

```text
declared Unit
OR
unannotated declaration
```

The second case is unsafe.

A callable can be unannotated but infer a non-Unit return.

The canonical semantic contract should use the callable's **published result**, not merely the written return annotation.

Relevant existing API:

### `telos-semantic/src/signature.rs`

```text
CallableSemanticSignature

CallableSemanticSignature::published_return_knowledge
CallableSemanticSignature::published_return_term
```

The correct rule should be conceptually:

```rust
let result = signature.published_return_knowledge();

if result.ty() != Some(store.unit()) {
    reject;
}
```

with deliberate handling for incomplete/unknown signatures.

Required regression cases:

```telos
@customTest
fn accepted() {
  ()
}

@customTest
fn rejected() {
  42
}
```

The second must not enter `testing_registrations`.

This is a semantic correctness requirement, not merely a diagnostic improvement.

---

# 9. Replace descriptive testing-package trust with canonical authority

`TestingPackageAuthority::from_projects()` currently recognizes framework projects using descriptive package/name checks.

That is weaker than the rest of Telos's authority model.

Compiler-known registration keys should be authorized by exact resolved package/project identity, not merely:

```text
name == testkit
namespace == testkit
```

or:

```text
name == hypothesis
namespace == hypothesis
```

The right architecture is:

```text
dependency resolution
        ↓
canonical resolved project identity
        ↓
TestingPackageAuthority
        ↓
declaration identity
        ↓
registration key authorization
```

Do not reserve `testkit` and `hypothesis` globally just to solve this.

Instead, carry their canonical resolved project identities into semantic analysis.

Key related files:

```text
telos-semantic/src/testing_attribute.rs
telos-semantic/src/session.rs
telos-modules/src/project.rs
telos-modules/src/resolver.rs
telos-modules/src/manifest.rs
```

Relevant symbols include:

```text
ProjectIdentity
ProjectUniverse
ResolvedProjectId
TestingPackageAuthority::from_projects
```

---

# 10. Preserve key-owner authentication, not attribute-name authentication

One of the strongest choices in the implementation is:

> compiler testing semantics authenticate the typed registration key owner, not the attribute spelling.

Keep this.

This allows:

```telos
@myCompanyTest
fn t() -> Unit { ... }
```

provided the attribute legitimately publishes the canonical:

```text
TestRegistrationKey
```

through the attribute protocol.

Do not regress to:

```text
attribute.name == "test"
```

as semantic authority.

The user-facing marker checks:

```text
check_test_site
check_example_site
check_property_site
check_bench_site
```

should remain early diagnostics.

The **registration product** is the canonical correctness barrier.

---

# 11. Testkit source architecture

### `packages/testkit/src/registration.telos`

Important declarations:

```text
test
example
bench

TestRegistrationKey
ExampleRegistrationKey
BenchRegistrationKey

tag
timeout
isolate
skip

TestTagKey
TestTimeoutKey
TestIsolationKey
TestSkipKey

TestIsolation

TestDescriptor
DiscoveredTest
TestCatalog
```

The latter reflection structures are transitional.

The architecture should state clearly:

```text
typed registration keys = canonical static authority
legacy TestCatalog/reflection = compatibility layer
```

No new feature should depend on the reflection catalog.

---

# 12. Hypothesis/property architecture

### `packages/hypothesis/src/property/property.telos`

Principal declarations:

```text
property
propertyOptions
example
strategy

PropertyRegistrationKey
PropertyOptionsKey
PropertyExampleKey
PropertyStrategyKey

PropertyOptionsMetadata
PropertyExampleMetadata
PropertyStrategyMetadata
```

### Runtime side

`telos-core/src/modules/package_executable.rs` contains the private property adapter.

Principal symbols:

```text
PrivateTestAdapter::Property
execute_property_direct_entry
HypothesisPropertyRuntime
```

The current architecture is sound:

```text
public test catalog
        ↓
private TestEntryId
        ↓
resolved canonical CallableId
        ↓
private Property adapter
        ↓
Hypothesis runtime
```

Property argument generation must never be exposed as public callable authority.

---

# 13. Resolve property-policy persistence semantics

There is a subtle source/artifact asymmetry.

`TestRegistration` contains:

```rust
property_policy: EffectivePropertyPolicy
```

but imported V2 catalog registration reconstruction currently defaults this to empty.

Runtime later reconstructs property policy from preserved privileged attribute data.

That means there are effectively two representations.

The architecture should choose one explicit contract.

Recommended:

> `testing_registrations` is the canonical registration product, including property policy, and artifact import reconstructs the same product.

That gives:

```text
source snapshot.testing_registrations
==
imported snapshot.testing_registrations
```

semantically.

Alternatively, if property policy intentionally belongs only to privileged attribute publication data, remove the implication that imported testing registrations are complete.

Do not leave this ambiguous.

Relevant files:

```text
telos-semantic/src/testing_attribute.rs
telos-semantic/src/artifact/import.rs
telos-core/src/modules/package_artifact.rs
telos-core/src/modules/package_executable.rs
```

---

# 14. Public test catalog versus private execution authority

This architecture is already good and should be preserved exactly.

## Public catalog

### `telos-compiler-artifact/src/test_catalog_v2.rs`

Key symbols:

```text
TEST_EXECUTION_PROTOCOL_V1

TestRegistrationKindV2
TestIsolationV2

TestTargetRoleV2
TestTargetIdentityV2

ArtifactIdentity
StableTestId
TestEntryId

TestCatalogEntryInputV2
TestCatalogEntryV2
TestCatalogSectionV2

SelectedTestEntryRequestV1
TestExecutionRequestV1
TestExecutionCapability

derive_test_instance_seed
```

The catalog is descriptive.

It must not expose a raw callable execution token.

## Private authority

### `telos-compiler-artifact/src/test_entries_v1.rs`

Key symbols:

```text
TestEntryAuthorityV1
TestEntryAuthoritySectionV1

validate
validate_against_catalog
rebind_to_catalog
```

Required invariant:

```text
public TestCatalogEntryV2
    StableTestId
    display/provenance
    policy
    TestEntryId
            │
            │ exact cross-check
            ▼
private TestEntryAuthorityV1
    TestEntryId
    StableCallableRef
```

If either side disagrees, loading must fail closed.

---

# 15. Artifact-side catalog projection

### `telos-core/src/modules/package_artifact.rs`

Important symbols:

```text
package_identity_digest

project_test_catalog_section
project_test_catalog_v2_section
project_test_entry_authority_section
```

Required producer source:

```rust
snapshot.testing_registrations
```

Only.

Do not recreate testing registrations by:

```text
reflection scanning
attribute spelling
function-name convention
stdout
module traversal
```

The semantic product is the authority.

---

# 16. Direct-entry execution architecture

### `telos-core/src/modules/package_executable.rs`

Key symbols:

```text
LoadedPackageArtifact

PrivateTestAdapter
PreparedDirectTestEntry
PreparedDirectTestExecution

DirectTestProtocolError
DirectTestExecutionOutput
DirectBenchmarkMeasurement

LoadedPackageArtifact::execution_capability
LoadedPackageArtifact::prepare_direct_test_execution
LoadedPackageArtifact::execute_direct_test_entry

resolve_test_catalog_entry
invoke_nullary_target

execute_property_direct_entry
execute_bench_direct_entry
```

The invocation contract should remain:

```text
Archon
  StableTestId
  TestEntryId
  ArtifactIdentity
  target identity
  ordinal
  root seed
        ↓
prepare_direct_test_execution
        ↓
validate exact private authority
        ↓
PreparedDirectTestEntry
        ↓
execute
```

No public string/name lookup may replace this boundary.

---

# 17. Test lifecycle architecture

### `archon/src/harness.rs`

Principal symbols:

```text
CaseRecord
CaseStatus
EventRecord
EventKind
HarnessSink
HarnessSink::direct
TargetReport
validate_direct_event_prefix
```

### `archon/src/supervise.rs`

Principal symbols:

```text
Watchdog
CaseClock
RunFailure
terminal_for
```

Required lifecycle:

```text
TestStarted
    ↓
exactly one host-owned terminal result
    Passed
    Failed
    Skipped
    TimedOut
    Crashed
    Cancelled
```

Direct V2 guest output must remain:

```text
ordinary output
```

not lifecycle authority.

Legacy sentinel output such as:

```text
##archon-test
```

must remain confined to legacy compatibility mode.

---

# 18. ATTR001 semantic pipeline

The core ATTR001 design is substantially complete and should not be redesigned.

## Attribute analysis

### `telos-semantic/src/attribute_analysis.rs`

Key symbols:

```text
AttributeOwnerId
AttributeStorageId
AttributeApplicationId

AttributeAnalysisContext
AttributeExecutionMode

AttributeArgumentId
AttributeArgumentAnalysis
AttributeArgumentSite

AttributedMemberKind
AttributedMember

collect_supported_attribute_argument_sites
```

Canonical IDs must remain structural semantic identities.

Do not replace them with:

```text
source offsets
attribute names
array positions
```

---

# 19. Attribute staging

### `telos-semantic/src/attribute_staging.rs`

Key symbols:

```text
PrivilegedProtocol
PrivilegedProtocol::PHASE_ORDER

TargetViewKind
TargetView
TargetShape

ProtocolApplication
PrivilegedAttributeApplication

PendingAttributeProviders

provider_preflight
discover_protocol_heads
target_views
select_protocol_view
declared_argument_pack
```

Canonical phase order:

```text
Layout
→ Implementation
→ Registration
→ Dynamic
→ DynamicClass
```

This order must remain single-source.

Do not duplicate it in the compiler or VM.

---

# 20. Attribute context and effect recording

### `telos-semantic/src/attribute_context.rs`

Key symbols:

```text
AttributeContextOperation

WrapperFrame
StagedCallEvidence
StagedHookEffect
HookOutcome
StagedHook

ContextCall
ContextCallFailure

AttributeEffectHost
HookRecorder

context_operation
hook_callable
```

The important contract is:

> Hooks do not mutate runtime/compiler objects directly. They record semantically validated staged effects.

That is why artifact persistence and deterministic incremental compilation are possible.

Preserve that separation.

---

# 21. Attribute publication

### `telos-semantic/src/attribute_publication.rs`

Principal symbols:

```text
AttributeEffectKind
AttributeStageKind

AttributePublicationApplication
AttributeHiddenSlotPublication
AttributePublicationProduct

build_attribute_publications
build_single_attribute_publication
compute_publication_digest
```

This is the semantic bridge from staged hooks to portable compiler-owned publication.

The publication digest must include exactly semantic inputs, not process-local/provenance noise.

---

# 22. Compiler transaction architecture

### `telos-core/src/compiler/attribute_plan.rs`

Key symbols:

```text
ApplicationRef
HostKind
DeclaredSurface

MediationTier
InterceptTarget
AttributeEffect

PlanConflict
HiddenSlot
Mediator
ChainBody
ExecutableChain
RegistrationRecord

FrozenAttributePlan

DeclarationTransaction
DeclarationTransaction::commit
```

The invariant is:

```text
record effects
    ↓
validate conflicts
    ↓
freeze
    ↓
commit exactly once
```

No partial declaration mutation before conflict checking.

This transactional boundary is one of the strongest pieces of the ATTR001 design.

---

# 23. VM attribute runtime

### `telos-core/src/vm/attribute.rs`

Key areas/symbols:

```text
RepresentationRuntimeRegistry

AttributeInvocationObject
AttributeLayoutSlotObject

ensure_method_attribute_chain_ready
enter_method_attribute_chain

hidden slot access/materialization

implementation enter/resume/forward

dynamic mediation

storage representation installation
representation read/write/build
```

The VM must remain the only issuer of runtime capability objects.

Source/compiler code can describe:

```text
slot
invocation
representation
```

but must not mint runtime capability tokens itself.

---

# 24. Storage representation architecture

ATTR001's physical representation layer is sophisticated and should remain isolated from logical type semantics.

Logical:

```text
field: T
```

may have physical:

```text
StorageRepresentation<T>::Physical = P
```

but externally the declaration is still `T`.

Relevant surfaces:

### `packages/universe/src/attribute.telos`

Key declarations/protocols:

```text
Attribute

ClassTarget
DataTarget
CallableTarget
GetterTarget
NullaryMethodTarget
UnaryMethodTarget
SetterTarget

StorageTarget
DataComponentTarget

StorageRepresentation
PhysicalStorage

LayoutContext
ImplementationContext
RegistrationContext
DynamicContext
DynamicClassContext

LayoutDerive
ImplementationDerive
RegistrationDerive
DynamicBehavior
DynamicClassBehavior
DeclarationIntercept
```

### Runtime

`telos-core/src/vm/attribute.rs`

and heap/layout related code.

Required invariant:

```text
logical type authority = semantic T
physical storage = private P
```

Never allow physical representation type to leak into ordinary field/data typing.

---

# 25. Attribute artifact persistence

### `telos-compiler-artifact/src/attribute.rs`

Principal symbols:

```text
ATTRIBUTE_SECTION_SCHEMA_V1
AttributeSectionLimitsV1
AttributeArtifactSectionV1
```

plus encode/decode/limit validation.

### Source-side capture/import

```text
telos-core/src/artifact/capture.rs
telos-semantic/src/artifact/import.rs
```

The key rule is:

> Imported artifacts reproduce the frozen semantic result. They do not replay the original attribute hooks.

This is essential.

Hook replay would make artifact load:

```text
non-deterministic
dependent on framework source availability
dependent on static evaluator behavior
potentially side-effectful
```

So imported data must represent the committed result.

---

# 26. Semantic snapshot persistence inventory

### `telos-semantic/src/artifact/manifest.rs`

Key symbols:

```text
SNAPSHOT_FIELD_MANIFEST
SnapshotFieldManifestRow
ArtifactAuthorityDisposition

snapshot_field_disposition
```

The manifest now classifies the full snapshot, including the new ATTR001/testing fields.

One remaining quality requirement is to remove stale comments such as the outdated “44 fields” statement.

More importantly, every row must stay aligned with actual import behavior.

Examples:

```text
attribute_analyses
    SourceOnly

privileged_attributes
    Wire

testing_registrations
    DerivedOnLoad

attribute_argument_packs
    Wire

class_wide_attribute_targets
    Wire

pending_attribute_providers
    Wire

static_callable_programs
    Wire

module_function_tables
    SourceOnly / recertified

module_routes
    SourceOnly / recertified
```

Any future `SemanticSnapshot` field should fail an exhaustiveness test until classified.

---

# 27. Artifact fail-closed architecture

The artifact layer is now much healthier but remains a release-critical boundary.

## Metadata

### `telos-compiler-artifact/src/metadata.rs`

Important symbols:

```text
MetadataPreflightLimits
MetadataSectionV1
MetadataSectionError
MetadataTransportError

validate_envelope

from_bundle
decode_bundle
decode_bundle_with_allocation_budget

encode
decode
decode_with_allocation_budget

validate_metadata_preflight
validate_and_charge_metadata_preflight
```

The required decode order is:

```text
validate wire tags/version
→ validate envelope
→ inspect payload budget
→ charge/copy
→ probe inner header
→ check outer/inner agreement
→ allocate/decode
→ structural validation
→ commit budget transaction
```

Failure must not consume shared allocation budget.

---

# 28. Semantic-world artifact authority

### `telos-compiler-artifact/src/semantic/world.rs`

Important symbols:

```text
SemanticWorldV3
SemanticWorldV4
SemanticWorldValidationView

validate
validate_inner

validate_invocation_target
validate_associated_member_owner
validate_conditional_dispatch_selection
validate_behavioral_family_spec
trait_reaches_requirement_owner
```

Required authority rule:

> Derived/index surfaces may reference primary semantic authority but may not manufacture it.

Examples:

```text
AssociatedSurface
    cannot invent enum/member authority

ConditionalDispatchSelection
    must correspond to actual ConditionalInherentSet/member authority

Behavioral family
    cannot infer conditional authority merely because a callable signature exists
```

---

# 29. Semantic incremental database is the largest remaining compiler risk

This is the other major blocker.

The semantic DB must establish:

```text
cold build
==
incremental build
==
artifact-imported reusable product
```

for all reusable semantic products.

The branch still has evidence of current-revision dependency problems and warm/cold divergence.

## Core files

### `telos-semantic/src/db/key.rs`

Key symbols:

```text
QueryKey
QueryKind
QueryKind::ALL

InputFingerprint
ProductFingerprint
QueryFingerprint
```

Keep these concepts distinct.

### `telos-semantic/src/db/query.rs`

Critical symbols:

```text
semantic_dependency_query_key
callable_body_dependency_edges
publish_current_product

query_parsed_module
query_unlinked_interface
query_resolved_imports
query_semantic_component
query_hierarchy_edge

query_declaration_surface
query_callable_signature
query_callable_definition
query_field_signature
query_constructor_initialization_owner

query_linked_interface
query_linked_name
query_public_export
query_public_module_route

query_module_behavior_catalog
query_module_behavior_route

query_callable_body
query_attribute_argument
query_attribute_publication

ensure_dependency_state_current
ensure_formal_semantic_dependency_current
ensure_cached_formal_semantic_dependencies_current
revalidate_existing_query_dependency
```

### `telos-semantic/src/db/fingerprint.rs`

High-risk fingerprint functions include:

```text
declaration_surface_source_input_fingerprint
declaration_surface_product_fingerprint
declaration_surface_product_fingerprint_with_routes
with_effective_route_fingerprint

attribute_publication_input_fingerprint
attribute_publication_product_fingerprint

callable_signature_input_fingerprint
callable_signature_product_fingerprint

callable_body_input_fingerprint*
callable_body_product_fingerprint

resolved_import_input_fingerprint
resolved_import_product_fingerprint

linked_name_input_fingerprint
linked_name_product_fingerprint

public_export_input_fingerprint
public_export_product_fingerprint

module_behavior_route_fingerprints
module_behavior_catalog_fingerprints
```

### `telos-semantic/src/db/product.rs`

Important products:

```text
DeclarationSurfaceProduct
CallableSignatureProduct
FieldSignatureProduct
EnumRequirementsProduct

LinkedNameProduct
PublicExportProduct

ModuleBehaviorRouteProduct
ModuleBehaviorCatalogProduct

SemanticProduct
```

---

# 30. Incremental correctness investigation model

Do not fix individual failing tests randomly.

Almost every broad incremental failure should be classified into one of four buckets:

```text
missing dependency edge
excess dependency edge
input fingerprint missing semantic input
product fingerprint includes irrelevant/provenance input
```

The known:

```text
HierarchyEdge is Ready but not validated for current revision
```

failure strongly suggests that a consumer records or reuses a dependency without successfully advancing its validity to the current revision.

The fix must be local to the dependency/revalidation mechanism.

Do not “solve” it by making all Ready nodes current.

Do not globally invalidate the semantic DB.

---

# 31. Effective-route incremental correctness

ATTR001 added receiver-relative route composition to semantic products.

That makes these boundaries particularly important:

```text
DeclarationSurfaceProduct.effective_routes
SurfaceDispatchResolver
EffectiveRouteSet
```

A route change must invalidate exactly:

```text
dispatch products
call-site products
attribute mediation products
lowering products
```

whose semantic meaning changes.

It must not invalidate unrelated modules.

Relevant files include:

```text
telos-semantic/src/dispatch.rs
telos-semantic/src/effective_route.rs
telos-semantic/src/db/fingerprint.rs
telos-core/src/compiler/
telos-core/src/vm/dispatch.rs
```

---

# 32. Universe/module architecture

The goal is one canonical source/catalog/resolution authority.

## `telos-modules/src/builtin.rs`

Key symbols:

```text
UniverseNodeSpec
UniverseNodes
UNIVERSE_NODES

UniverseSourceMode
UniverseSourceProvider

source_id
load_interface
load_parsed
source_text
contains
kind
nodes
```

## `telos-modules/src/builtin_interface.rs`

Key symbols:

```text
UniverseSourceDeclarationCatalog
UniverseSourceDeclarationCatalog::build
UniverseSourceDeclarationCatalog::canonical
UniverseSourceDeclarationCatalog::declaration_for

BuiltinInterfaceBuilder
BuiltinInterfaceBuilder::load_parsed
BuiltinInterfaceBuilder::build
BuiltinInterfaceBuilder::build_from_parsed
```

## `telos-modules/src/resolver.rs`

Important symbols:

```text
ImportPathIdentity
ResolutionTopologyDependencies
ImportResolutionProduct
ImportResolutionTrace
ModuleResolver

universe_location
resolve_import
resolve_import_product
resolve_import_product_for_site
resolve_import_with_trace

load_package_surface
locate_project_module
load_parsed
load_interface
```

Required invariant:

```text
Universe source
→ generated declaration catalog
→ interface builder
→ resolver
```

Root convenience imports must not invent declarations that do not exist in source.

Aliases may change exposure, not ownership.

Project identity must remain Universe when resolving relative Universe imports.

---

# 33. Universe artifact regeneration

Any change affecting:

```text
semantic source
compiler metadata
Universe declarations
artifact schemas
```

may invalidate:

```text
artifacts/universe.telosc
```

Regeneration should happen once the relevant semantic/compiler slice is stable, then all strict Universe suites should be rerun against the regenerated artifact.

Do not repeatedly bless generated artifacts while semantics are still changing.

---

# 34. URL package needs an explicit completion decision

`packages/url` is not currently a coherent finished library.

Important files:

```text
packages/url/Archon.toml

packages/url/src/.telos
packages/url/src/url.telos
packages/url/src/uri.telos
packages/url/src/reference.telos
packages/url/src/scheme.telos
packages/url/src/authority.telos
packages/url/src/host.telos
packages/url/src/hierarchy.telos
```

Current problems include:

```text
empty root module
empty reference module
placeholder `...` bodies
duplicate/overlapping URI model
URI vs Uri naming inconsistency
URIAuthority vs URLAuthority inconsistency
large legacy url.telos monolith beside incomplete split
no meaningful package test target
```

The branch must choose one of two strategies.

### Strategy A — finish the split

Preferred long term.

Define a single canonical model:

```text
URIScheme
URIHost
URIAuthority
URIPath
URIHierarchy
URI
URIReference
```

Then expose an ergonomic `url` facade.

The module API should support the philosophy already established for Telos:

```telos
import url

const a = url("https://example.com")
const b = url.uri("urn:...")
const c = url.urn("...")

from url import urn
urn("...")
```

Classes/data remain data abstractions; module functions own cohesive construction and interaction APIs.

### Strategy B — retract incomplete split

If the new URI split is not ready for this branch, remove or quarantine incomplete files and retain the coherent monolithic implementation.

What should not remain is the current hybrid.

---

# 35. URL semantic model requirements

A complete URL/URI model should distinguish:

```text
URI
URIReference
scheme
authority
host
path
query
fragment
```

and represent invalid states structurally where practical.

Tests should cover:

```text
absolute hierarchical URI
rootless URI
relative reference
network-path reference
absolute-path reference
query-only reference
fragment-only reference
userinfo
empty host
registered host
IPv4
IPv6
IPvFuture
port
percent escaping
relative resolution
opaque/rootless base rejection
render/parse round-trip
```

Do not implement WHATWG browser recovery unless explicitly designed.

---

# 36. Heap-size restoration is correct but should get a performance sentinel

### `telos-core/src/heap/object.rs`

Key symbol:

```text
Object
Object::BoundMethod
```

### `telos-core/src/heap/persistent_hash.rs`

Regression test:

```text
object_slot_size_is_unaltered
```

The restored 48-byte invariant is important because every object slot pays that cost.

But boxing `BoundMethodObject` potentially increases:

```text
allocation count
pointer chasing
GC traffic
```

for method binding.

Keep the 48-byte design, but eventually add a microbenchmark or allocation census around bound-method creation.

This is performance validation, not a reason to revert the structural fix.

---

# 37. Test topology must remain singular

### `telos-modules/src/testing.rs`

Principal symbols:

```text
PackageTestTopology
EffectiveTestsWorld

PackageUnitTestTarget
PackageTestTarget

Manifest::test_topology
effective_tests_world
discover_roots
```

Rules:

```text
package != target
module != target
registration != topology
```

A module containing `@test` does not become a test target.

It participates in whichever selected target's normal module graph contains it.

Unit variants should derive from production targets.

Integration targets should consume production through external visibility.

No Archon-side alternative topology discovery should be introduced.

---

# 38. Target selection

### `archon/src/target.rs`

Important symbols:

```text
TargetId
SelectedBuildTarget

unit_library_target
unit_binary_target
unit_test_targets

select_named_target
select_named_target_at
```

Target identity should remain structured.

Do not encode semantic identity using display labels such as:

```text
foo::lib
foo::test:bar
```

Those are rendering projections.

---

# 39. Legacy testing compatibility

Legacy surfaces remain in:

```text
packages/testkit/src/registration.telos
archon/src/test_plan.rs
archon/src/harness.rs
archon/src/supervise.rs
```

Compatibility may remain during this branch.

But its status must be:

```text
legacy input only
```

not:

```text
fallback canonical authority
```

Specifically:

```text
TEST_CATALOG V1
legacy Harness reflection
ARCHON_TEST_FILTER
name-based crash restart exclusion
##archon-test
```

should not be prerequisites for new V2 functionality.

One subtle remaining bug worth testing is mixed modern/legacy explicit-ID handling: if some selected targets have catalogs and another selected target is uncataloged, Archon cannot always prove a missing ID is globally unknown.

---

# 40. Package migration/acceptance

The important packages for proving the new architecture are:

```text
packages/testkit
packages/cli
packages/hypothesis
packages/attributes
packages/weave
packages/infra
packages/url
```

Each migrated package should eventually prove actual CLI behavior for:

```text
module @test
class-owned @test
@example
@property
@bench

--filter
--id
--kind
--tag
--failed
--shard
--list
--catalog

skip
timeout
isolation

module-function execution
fresh instance receiver
property generation/replay
benchmark measurement
```

Passing Rust unit tests alone is insufficient.

The end-to-end acceptance surface is:

```text
archon test
archon bench
```

against real Telos packages.

---

# 41. CLI semantic distinctions to preserve

These concepts must remain separate:

```text
@example
```

is a declaration registration.

```toml
[[example]]
```

is a package executable target.

Similarly:

```text
@bench
```

and:

```toml
[[bench]]
```

are different.

Current desired behavior:

```text
archon test
    Test ∪ Example ∪ Property

archon bench
    Bench registrations

archon bench --bench NAME
    selected manifest [[bench]] executable
```

Do not collapse these interfaces.

---

# 42. History/state architecture

Current persisted state is deliberately modest:

```text
failed StableTestIds
successful target ArtifactIdentity
```

That is sufficient for:

```text
--failed
--changed
```

for the first stable implementation.

Do not expand this branch into:

```text
duration databases
flakiness models
benchmark baselines
semantic changed-test graphs
```

until the global plan is fully correct.

The important rule is:

```text
load state
→ freeze plan
→ execute
→ update state
→ atomic save
```

State must not mutate while selection is still being formed.

---

# 43. Benchmark architecture

The current baseline direct benchmark system is suitable for initial stabilization.

Relevant runtime symbols:

```text
DirectBenchmarkMeasurement
execute_bench_direct_entry
```

Current measurement:

```text
warmup_iterations
measured_iterations
elapsed_nanoseconds
nanoseconds_per_iteration
```

Future statistical benchmarking can be separate.

Do not let benchmark reporting modify test truth semantics.

---

# 44. Documentation/lifecycle reconciliation

The branch's implementation records currently contain contradictory states such as:

```yaml
status: IN_PROGRESS
completion: COMPLETE
verification: FOCUSED_TESTED
```

while later prose still describes unresolved gates.

Relevant files:

```text
docs/implementation/ATTR001-attributes/PROGRAM.md
docs/implementation/ATTR001-attributes/CHECKPOINT.md

docs/implementation-spec/architecture-history/testing/implementation-map.md
docs/implementation-spec/architecture-history/testing/invariants.md

docs/implementation-spec/testing/plan-completion.md
```

Do not update them prematurely.

First stabilize implementation, then rewrite them from actual current truth.

The testing implementation map in particular should eventually describe the partial-to-complete transition of:

```text
WorkspaceTestCatalog
WorkspaceTestPlan
```

accurately.

---

# 45. Recommended implementation dependency order

I would use this closure sequence:

```text
C0  Reproduce current HEAD and classify baseline vs feature failures
 │
 ├─ C1  Fix testing registration correctness
 │      ├─ effective Unit return validation
 │      └─ canonical testing-package authority
 │
 ├─ C2  Complete WorkspaceTestCatalog representation
 │      └─ include complete source/runtime/legacy descriptors
 │
 ├─ C3  Complete WorkspaceTestPlan
 │      ├─ IDs
 │      ├─ filters
 │      ├─ tags/kinds
 │      ├─ failed
 │      ├─ changed
 │      ├─ replay
 │      └─ global shard
 │
 ├─ C4  Make execute phase selection-free
 │
 ├─ C5  Close semantic current-revision dependency bug
 │
 ├─ C6  Close cold/warm/source-free semantic parity
 │
 ├─ C7  Revalidate Universe source/catalog/resolver
 │
 ├─ C8  Finish or retract URL split
 │
 ├─ C9  Package acceptance migration
 │
 ├─ C10 Legacy isolation / compatibility verification
 │
 ├─ C11 Full crate suites
 │
 └─ C12 Workspace/release certification
```

I would **not** add additional user-facing attribute features before C12.

---

# 46. Consolidated key-file map

| Responsibility | File | Critical symbols |
|---|---|---|
| Attribute identity/analysis | `telos-semantic/src/attribute_analysis.rs` | `AttributeOwnerId`, `AttributeApplicationId`, `AttributeArgumentId`, `AttributeArgumentAnalysis` |
| Attribute staging | `telos-semantic/src/attribute_staging.rs` | `PrivilegedProtocol`, `PHASE_ORDER`, `PrivilegedAttributeApplication`, `PendingAttributeProviders`, `provider_preflight` |
| Attribute hooks/effects | `telos-semantic/src/attribute_context.rs` | `HookRecorder`, `StagedHookEffect`, `HookOutcome`, `ContextCall`, `AttributeEffectHost` |
| Attribute publication | `telos-semantic/src/attribute_publication.rs` | `AttributePublicationProduct`, `build_attribute_publications`, `compute_publication_digest` |
| Testing semantics | `telos-semantic/src/testing_attribute.rs` | `TestingPackageAuthority`, `TestRegistrationProduct`, `build_registration_product`, `validate_primary_registration_shape` |
| Callable result authority | `telos-semantic/src/signature.rs` | `CallableSemanticSignature`, `published_return_knowledge`, `published_return_term` |
| Attribute plan | `telos-core/src/compiler/attribute_plan.rs` | `FrozenAttributePlan`, `DeclarationTransaction`, `ExecutableChain`, `HiddenSlot`, `Mediator` |
| Runtime attributes | `telos-core/src/vm/attribute.rs` | `RepresentationRuntimeRegistry`, invocation/slot/representation machinery |
| Universe attribute API | `packages/universe/src/attribute.telos` | `LayoutDerive`, `ImplementationDerive`, `RegistrationDerive`, `DynamicBehavior`, `StorageRepresentation` |
| Attribute artifact | `telos-compiler-artifact/src/attribute.rs` | `AttributeArtifactSectionV1`, schema/limit validation |
| Snapshot persistence | `telos-semantic/src/artifact/manifest.rs` | `SNAPSHOT_FIELD_MANIFEST`, `ArtifactAuthorityDisposition` |
| Artifact import | `telos-semantic/src/artifact/import.rs` | source-free reconstruction |
| Metadata artifact | `telos-compiler-artifact/src/metadata.rs` | `validate_envelope`, decode/preflight functions |
| Semantic world artifact | `telos-compiler-artifact/src/semantic/world.rs` | `SemanticWorldValidationView`, authority validators |
| Semantic DB identities | `telos-semantic/src/db/key.rs` | `QueryKey`, `QueryKind`, fingerprints |
| Semantic queries | `telos-semantic/src/db/query.rs` | query functions, dependency currentness/revalidation |
| Semantic fingerprints | `telos-semantic/src/db/fingerprint.rs` | route/attribute/callable/import/export fingerprints |
| Semantic products | `telos-semantic/src/db/product.rs` | `DeclarationSurfaceProduct`, `SemanticProduct`, route/export products |
| Test topology | `telos-modules/src/testing.rs` | `PackageTestTopology`, `EffectiveTestsWorld`, `Manifest::test_topology` |
| Runtime target identity | `archon/src/target.rs` | `TargetId`, `SelectedBuildTarget` |
| Workspace test orchestration | `archon/src/cli.rs` | `WorkspaceTestCatalog`, `WorkspaceTestPlan`, `run_test_command`, `execute_plan` |
| Per-target V2 plan | `archon/src/test_plan.rs` | `TestPlanV2`, `TestPlanOptions`, `TestShardSpec` |
| Source test lane | `archon/src/source_test/mod.rs` | planning/catalog/execution functions |
| Source fixture identity | `archon/src/source_test/fixture.rs` | `SourceTestId`, `DiscoveredFixture` |
| Test event truth | `archon/src/harness.rs` | `CaseRecord`, `EventRecord`, `HarnessSink`, `TargetReport` |
| Test supervision | `archon/src/supervise.rs` | `Watchdog`, `CaseClock`, `RunFailure` |
| Public V2 test catalog | `telos-compiler-artifact/src/test_catalog_v2.rs` | `StableTestId`, `ArtifactIdentity`, `TestEntryId`, `TestCatalogSectionV2` |
| Private test authority | `telos-compiler-artifact/src/test_entries_v1.rs` | `TestEntryAuthoritySectionV1` |
| Catalog production | `telos-core/src/modules/package_artifact.rs` | `project_test_catalog_v2_section`, `project_test_entry_authority_section` |
| Direct execution | `telos-core/src/modules/package_executable.rs` | `LoadedPackageArtifact`, `PreparedDirectTestExecution`, property/bench adapters |
| Testkit attributes | `packages/testkit/src/registration.telos` | `test`, `example`, `bench`, policy keys |
| Hypothesis attributes | `packages/hypothesis/src/property/property.telos` | `property`, `propertyOptions`, `example`, `strategy` |
| Universe catalog | `telos-modules/src/builtin.rs` | `UniverseSourceProvider`, `UNIVERSE_NODES` |
| Universe interface | `telos-modules/src/builtin_interface.rs` | `UniverseSourceDeclarationCatalog`, `BuiltinInterfaceBuilder` |
| Module resolver | `telos-modules/src/resolver.rs` | `ModuleResolver`, import resolution products |
| Heap object size | `telos-core/src/heap/object.rs` | `Object`, `BoundMethod` |
| Object-size sentinel | `telos-core/src/heap/persistent_hash.rs` | `object_slot_size_is_unaltered` |
| URL package | `packages/url/src/*` | URI/URL model and facade |

---

# 47. Final completion criteria

I would call `feat-attributes` genuinely complete only when all of the following hold simultaneously:

```text
ATTR001 semantic staging and publication are canonical
ATTR001 runtime mediation/storage behavior is equivalent from source and artifact
all required SemanticSnapshot state has an explicit persistence disposition
artifact import never replays source hooks
testing registrations are validated independently of attribute spelling
test framework authority is canonical, not name-based
public test catalog remains non-executable
private TestEntryId remains executable authority
StableTestId remains stable across rebuilds
ArtifactIdentity/TestEntryId rotate with actual artifact generations
PackageTestTopology is the sole test topology
all selected source/runtime descriptors exist before planning
WorkspaceTestPlan contains the complete selection
no selection happens after execution starts
all explicit IDs are validated before invocation
global sharding is deterministic
--failed and --changed are planning-time selectors
source/runtime lanes share selection/history identity
direct lifecycle truth is host-owned
property and benchmark adapters remain private and typed
legacy behavior remains compatibility-only
Universe source/catalog/resolver are one authority
URL package has one coherent exported architecture
Object remains 48 bytes
semantic cold/incremental/artifact products agree
package acceptance passes through Archon
workspace test/build/clippy/verify gates pass on the exact final HEAD
```

The remaining engineering problem is therefore not “finish ATTR001.” It is **prove that the new semantic and testing architectures behave as one system across every persistence and execution boundary**. That is the correct scope for the final implementation program.