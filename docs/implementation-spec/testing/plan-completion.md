# Complete implementation and architecture requirements for `feat-attributes`

## 1. Executive conclusion

The implementation should now be treated as a **stabilization and architecture-closure program**, not as another feature-development pass.

`feat-attributes` is currently at `7ebd3924603903a3c57da07a8e01a406a795bd98`, 242 commits ahead of `next` (`bab5e3a7c3fd2a729b7c44a82541f0c671ec15de`). The branch contains a substantially complete ATTR001 implementation, a substantially complete typed testing/catalog/direct-entry system, the expanded Archon CLI, and artifact persistence for both attributes and tests. The broad verification record showed that the workspace builds, while broad artifact, module, semantic, core, and Archon suites remained red.

The key architectural conclusion is:

> **Do not redesign attributes, test identity, module topology, or direct-entry execution. The large architectural pieces are already present.**
>
> The remaining implementation has four distinct responsibilities:
>
> 1. restore correctness and fail-closed invariants exposed by broad verification;
> 2. make the test-registration pipeline shape-safe independently of attribute spelling;
> 3. replace Archon's package-at-a-time build/plan/execute loop with a true **catalog-first workspace plan boundary**;
> 4. complete package adoption and broad certification.

There is one particularly important newly identified orchestration defect: **explicit unknown test IDs are currently diagnosed only in `TestRunSummary::finish`, after earlier matching tests may already have executed and mutated test history**. That directly conflicts with the specified `ARCH-TEST-PLAN-BEFORE-RUN` / unknown-ID-before-launch contract. Fixing this is not merely architectural polish; it is observable command semantics.

---

# 2. Architectural north star

The final architecture should have these ownership boundaries:

```text
Manifest / filesystem
        │
        │ determines target roots only
        ▼
telos-modules
PackageTestTopology
        │
        │ compiler module graph decides module reachability
        ▼
telos-semantic
canonical callable identities
typed @test/@example/@property/@bench registrations
effective test policies
        │
        ▼
compiler artifact
┌─────────────────────────────────────────────────────┐
│ TEST_CATALOG_V2                                     │
│   public, descriptive, static                       │
│   StableTestId                                      │
│   target identity                                   │
│   registration kind                                 │
│   tags / timeout / isolation / skip                 │
│   TestEntryId                                       │
├─────────────────────────────────────────────────────┤
│ TEST_ENTRIES V1                                     │
│   private executable authority                      │
│   TestEntryId → authenticated StableCallableRef     │
├─────────────────────────────────────────────────────┤
│ PORTABLE_EXECUTABLE                                 │
└─────────────────────────────────────────────────────┘
        │
        │ all selected packages/targets + source fixtures
        ▼
Archon
WorkspaceTestCatalog
        │
        │ all selection happens here
        ▼
WorkspaceTestPlan
        │
        │ frozen before first test body invocation
        ▼
Execution
        │
        ├── V2 direct runtime entries
        ├── source/toolchain fixtures
        └── explicitly isolated legacy compatibility lane
        │
        ▼
host-authoritative events/history/reporting
```

The following identities must remain separate throughout this pipeline:

```text
Stable package identity
        │
        └── package name/version identity

StableTestTargetKey
        │
        └── package + structured target role/name

StableTestId
        │
        └── long-lived logical test identity

ArtifactIdentity
        │
        └── one concrete built generation

TestEntryId
        │
        └── executable authority within that artifact

TestInstanceIdentity
        │
        └── run + StableTestId + ordinal
```

No implementation convenience should collapse these concepts.

---

# 3. Non-negotiable architectural invariants

The existing `docs/implementation-spec/architecture-history/testing/invariants.md` is fundamentally sound. Implementation should be completed around it rather than replacing it.

| Boundary | Required invariant |
|---|---|
| Package → target | Package identity does **not** equal test-target identity. |
| Module → target | A module does **not** automatically become an executable target. |
| Target → modules | Once a target root is selected, the ordinary compiler module graph is the only authority for reachable modules. |
| Registration | `@test`, `@example`, `@property`, `@bench` annotate already-reachable declarations. They cannot create topology. |
| Unit tests | Compile inside the production target's semantic/module world. |
| Integration tests | Consume the package through normal external visibility. |
| Discovery | Static registrations must be enumerable without executing test bodies. |
| Descriptor | A public descriptor is descriptive, never executable authority. |
| Execution | `TestEntryId` must resolve only through private artifact authority. |
| Planning | Static selection is frozen before first invocation. |
| Unknown IDs | Rejected before any selected test executes. |
| Dynamic tests | Runtime-created children cannot mutate the static catalog. |
| Events | Host owns direct-entry lifecycle truth. |
| Seeds | Derived from stable identity/ordinal, never scheduler order. |
| Isolation | Process/VM policy cannot change logical test identity. |
| Source lane | May use a different physical engine, but shares identity, filters, shard, history and reporting. |
| Architecture | No Archon/testkit-specific second ontology for packages, modules, declarations or callables. |

These constraints should drive every implementation decision below.

---

# 4. Current implementation status by layer

| Layer | Current state | Required work |
|---|---|---|
| ATTR001 semantic/runtime model | **Substantially complete** | Stabilize; do not redesign |
| Attribute artifact persistence | **Implemented** | Broad regression/fail-closed certification |
| Package test topology | **Implemented** | Preserve as authority |
| Typed static test registration | **Implemented** | Add registration-result shape validation |
| Stable runtime TestId | **Implemented** | Preserve |
| Source StableTestId | **Implemented** | Preserve |
| V2 catalog | **Implemented** | Harden imported/corrupt catalog behavior |
| Private test entries | **Implemented** | Preserve fail-closed validation |
| Direct execution | **Implemented** | Preserve host authority |
| `@property` engine | **Implemented baseline** | Broader acceptance/certification |
| `@bench` | **Implemented baseline** | Statistics/baselines are later work |
| `@example` | **Implemented** | Package acceptance |
| Source fixture lane | **Implemented** | Fold into global catalog/plan |
| Tags/IDs/filter/shard/failed | **Implemented locally** | Move selection to workspace planning boundary |
| `--changed` | **Target/artifact-level** | Move planning decision earlier; semantic changed-tests later |
| Workspace-wide plan freeze | **Missing** | Major architectural implementation |
| Unknown ID before launch | **Violated currently** | Must fix with global plan |
| Legacy Harness | **Compatibility path** | Bound/retire progressively |
| Static legacy `--list` | **Still runtime-assisted** | Do not let new features depend on it |
| URL package | **Incomplete/disconnected** | Complete or retract split |
| Snapshot persistence manifest | **Inconsistent** | Fix complete inventory |
| Broad semantic parity | **Red/mixed provenance** | Differential triage then repair |
| Universe source/catalog tests | **Mixed stale + real defects** | Reconcile only after predecessor classification |
| Runtime `Object` size | **48-byte invariant violated in report** | Restore or explicitly redesign |

The verification report specifically noted that the URL split was not actually reached by the package root and that the monolith remained in parallel.  It also recorded that no clean predecessor comparison had yet been run. Pasted text

---

# 5. Workstream A — establish authoritative regression provenance

Before changing broad semantic or Universe behavior, establish whether each representative failure is:

```text
FEATURE_REGRESSION
PREEXISTING_BASELINE
STALE_FIXTURE
INTENTIONAL_CONTRACT_CHANGE
ENVIRONMENT_ONLY
```

This is mandatory because the branch changes 300 files relative to `next`, and multiple broad commits touched semantic query, artifact, VM, module and CLI layers simultaneously.

## Required differential baseline

Use:

```text
next
bab5e3a7c3fd2a729b7c44a82541f0c671ec15de
```

versus current:

```text
feat-attributes
7ebd3924603903a3c57da07a8e01a406a795bd98
```

Start with representative sentinels, not the entire 167-test semantic failure list.

High-value sentinels include:

```text
telos-compiler-artifact:
  metadata_wire_decode_rejects_invalid_envelope_before_materialization
  associated_denotation_rejects_member_without_primary_owner_authority
  behavioral_family_capture_requires_conditional_member_authority
  enum_requirement_rows_round_trip_all_statuses_and_source_order

telos-core:
  object_slot_size_is_unaltered
  repeated_full_vms_reuse_global_compiler_work
  dynamic_method_reflects_its_captured_route_and_kind

telos-modules:
  universe_canonical_sources_match_catalog_and_have_valid_unlinked_interfaces
  builtin_roots_are_packages_and_nested_nodes_have_stable_virtual_uris

telos-semantic:
  cross_module_associated_binding_replacement_recomputes_consumer_and_matches_cold
  f2_body_and_signature_edits_use_callable_products_and_preserve_exact_routes
  deterministic_fresh_store_analysis_matches_structurally
  canonical_universe_error_subclasses_widen_without_erasing_expression_types
```

The result should be checked into an implementation/verification record so later agents do not continually rediscover the baseline.

### Do not

Do not “fix” a feature-branch test simply because current source behavior differs. First determine which side represents the accepted contract.

---

# 6. Workstream B — complete semantic test registration correctness

This is one area where the implementation has a subtle architecture gap.

## 6.1 Current path

Telos source defines:

```telos
data test()
impl Attribute for test {}

data example()
impl Attribute for example {}

data bench()
impl Attribute for bench {}
```

and publishes canonical keys:

```telos
TestRegistrationKey
ExampleRegistrationKey
BenchRegistrationKey
```

through `RegistrationDerive`.

The compiler does the correct thing by authenticating the **key owner** rather than trusting an attribute spelling.

Relevant file:

```text
packages/testkit/src/registration.telos
```

Relevant semantic implementation:

```text
telos-semantic/src/testing_attribute.rs
```

Key symbols:

```text
TestingPackageAuthority
TestingRegistrationKeyKind
registration_key_kind_authorized
build_registration_product
TestRegistrationProduct
TestRegistration
EffectiveTestPolicy
EffectivePropertyPolicy
```

This is a strong design because user-defined framework attributes can legitimately publish the canonical testkit registration key.

---

## 6.2 Current shape-validation weakness

The direct marker checker has explicit constraints:

```rust
check_test_site(...)
check_example_site(...)
check_bench_site(...)
check_property_site(...)
```

For ordinary `@test` and `@example`, it checks:

```text
instance/module callable
nullary
non-generic
Unit result
```

`@bench` is nullary and non-generic but intentionally does not require `Unit`.

`@property` requires generated parameters, non-generic callable shape, and `Unit`.

However, `build_registration_product()` accepts any authenticated primary registration key publication and currently records:

```rust
TestRegistration {
    kind,
    callable,
    parameter_count,
    ...
}
```

without independently revalidating the primary registration's canonical callable shape.

That means a custom attribute can conceptually publish `TestRegistrationKey` without going through `check_test_site()`.

Downstream protection exists:

- `TestEntryAuthoritySectionV1::validate()` rejects parameterized Test/Example/Bench entries;
- Archon's `prepare_v2_direct_plan()` also rejects those selected entries.

But that is too late.

### Required architecture

**Semantic registration must own the applicability contract.**

After folding primary registrations, add a canonical validation step independent of source attribute spelling.

Conceptually:

```rust
fn validate_primary_registration_shape(
    kind: TestRegistrationKind,
    callable: &CallableId,
    signature: &CallableSemanticSignature,
    ...
) -> Result<(), TestRegistrationIssue>
```

Required rules should be centralized there.

| Kind | Parameters | Generics | Result |
|---|---:|---:|---|
| `Test` | 0 | 0 | `Unit` |
| `Example` | 0 | 0 | `Unit` |
| `Bench` | 0 | 0 | current accepted benchmark result contract |
| `Property` | ≥1 | 0 | `Unit` |

The exact receiver legality should likewise be checked from canonical callable identity, not marker syntax.

Then direct marker-specific checks become **early diagnostics**, while the resulting registration product remains correct even for custom registration-producing attributes.

---

## 6.3 Required tests

Add semantic tests for:

```telos
@customTestMarker
fn bad(_ x: Int) -> Int { ... }
```

where `customTestMarker` publishes `TestRegistrationKey`.

The expected result should be a semantic registration-shape diagnostic, not:

```text
compile succeeds
→ artifact construction rejects it
```

Also add imported/corrupt artifact tests to ensure a catalog cannot reintroduce an illegal registration shape.

---

# 7. Workstream C — complete the workspace catalog/planning architecture

This is the largest remaining testing-architecture implementation.

## 7.1 Current problem

The current command path is:

```text
run_test_command
    ↓
for selected workspace member
    ↓
TestRunSummary::run_package
    ↓
for target
    ↓
builder.run(...)
    ↓
prepare_v2_direct_plan(...)
    ↓
run_v2_direct_target(...)
    ↓
next target
    ↓
source fixtures
    ↓
next workspace member
```

The critical current code is in:

```text
archon/src/cli.rs
```

Key symbols:

```rust
run_test_command
WorkspaceTestRequest
TestRunSummary
TestRunSummary::run_package
prepare_v2_direct_plan
run_v2_direct_target
V2DirectPlan
```

`TestRunSummary::run_package()` currently builds a target, opens its artifact, plans it, and immediately executes it.

That violates the intended workspace boundary.

---

# 8. A concrete correctness bug caused by the current orchestration

Explicit `--id` handling demonstrates why the global plan is required.

Current flow:

```text
package A
  catalog
  matches requested id A
  executes A

package B
  catalog
  does not contain requested id Z

...

TestRunSummary::finish()
  notices requested Z was never matched
  returns UnknownId(Z)
```

`finish()` performs final unknown-ID validation:

```rust
if !requested_ids.is_empty() {
    for id in requested_ids {
        if !matched_ids.contains(...) {
            return Err(PlanError::UnknownId(...));
        }
    }
}
```

But execution already occurred before `finish()`.

Worse, during earlier executions `run_package()` updates:

```rust
self.state.failed_ids
self.state.passed_artifacts
```

So a command that should have failed during planning can execute test bodies and mutate history before reporting an invalid selector.

This directly violates:

```text
ARCH-TEST-PLAN-BEFORE-RUN
unknown explicit TestId is diagnosed before launch
```

Therefore the global plan is not optional refactoring. It fixes observable command semantics.

---

# 9. Required workspace planning model

Introduce a host-side logical catalog and frozen plan. These should **project existing canonical identities**, not invent new semantic identity types.

A suitable implementation shape would be approximately:

```rust
pub struct WorkspaceTestCatalog {
    pub runtime_targets: Vec<RuntimeTargetCatalog>,
    pub source_tests: Vec<SourceTestDescriptor>,
    pub legacy_targets: Vec<LegacyTargetDescriptor>,
}

pub struct RuntimeTargetCatalog {
    pub package: WorkspacePackageRef,
    pub target: TargetId,
    pub artifact_path: PathBuf,
    pub dependency_artifacts: Vec<PathBuf>,
    pub catalog: TestCatalogSectionV2,
}

pub struct PlannedRuntimeTarget {
    pub package: WorkspacePackageRef,
    pub target: TargetId,
    pub artifact_path: PathBuf,
    pub dependency_artifacts: Vec<PathBuf>,
    pub artifact_identity: ArtifactIdentity,
    pub selected: Vec<PlannedRuntimeTest>,
}

pub struct PlannedRuntimeTest {
    pub test_id: StableTestId,
    pub entry_id: TestEntryId,
    pub ordinal: u32,
}

pub struct PlannedSourceTest {
    pub id: StableTestId,
    pub fixture: PathBuf,
    pub ordinal: u32,
}

pub struct WorkspaceTestPlan {
    pub run_identity: TestRunIdentity,
    pub root_seed: i64,
    pub runtime: Vec<PlannedRuntimeTarget>,
    pub source: Vec<PlannedSourceTest>,
    pub legacy: Vec<LegacyTargetPlan>,
}
```

Names can differ. The important point is ownership.

Do **not** introduce alternative representations of:

```text
package identity
module identity
callable identity
StableTestId
ArtifactIdentity
TestEntryId
```

---

# 10. Required orchestration phases

Refactor `run_test_command()` into four strict phases.

## Phase 1 — resolve/build/catalog

For every selected workspace member and target:

```text
resolve package selection
    ↓
derive PackageTestTopology
    ↓
build all required runtime artifacts
    ↓
read V2 catalogs/private capability
    ↓
discover source fixtures
    ↓
record legacy compatibility targets
```

No test bodies may execute.

It is acceptable for compilation to execute compiler/static evaluation because that is ordinary build behavior; the boundary concerns test body/runtime invocation.

### Required files

```text
archon/src/cli.rs
archon/src/build.rs
archon/src/target.rs
archon/src/workspace.rs
archon/src/test_plan.rs
archon/src/source_test/mod.rs
archon/src/source_test/fixture.rs
```

---

## Phase 2 — global selection

Selection is then applied over the complete catalog.

Required ordering semantics:

```text
selected package scopes
∩ lane
∩ target selector
∩ explicit StableTestId
∩ registration kind
∩ include tags
- exclude tags
∩ failed/changed history
∩ textual display filter
∩ deterministic shard
```

The implementation may reorder equivalent intersections for efficiency, but diagnostics must remain correct.

### Critically

Unknown explicit IDs must now be checked here:

```rust
requested_ids - catalog_ids
```

If nonempty:

```text
return PlanError::UnknownId
```

before any invocation.

---

# 11. Preserve deterministic sharding

The current implementation carries one mutable:

```rust
TestRunSummary::shard_cursor
```

through package/target processing. That gives a de facto global ordering even though planning is incremental.

When moving to `WorkspaceTestPlan`, preserve deterministic selection semantics.

Define the canonical enumeration order explicitly rather than accidentally depending on loops.

Recommended ordering:

```text
workspace selection order
→ package target order from PackageTestTopology
→ structured target role/name
→ catalog canonical registration order
→ source fixture canonical relative path order
```

If the existing externally observable order differs, preserve the current order initially and document it before changing it.

Do not shard based on runtime scheduler position.

---

# 12. `--changed` must become a planning selector

Current `--changed` logic occurs after a target catalog is prepared:

```rust
if request.changed &&
   state.passed_artifacts[target] == current_artifact_identity
{
    skip
}
```

That should move into the frozen planning stage.

Current semantics are intentionally **target/artifact-level**, not per-test dependency-level.

Keep that boundary:

```text
current:
  target artifact unchanged → target omitted

future:
  semantic changed-test dependency graph
```

Do not mix semantic changed-test infrastructure into this stabilization program.

---

# 13. `--failed`, replay, filters and history

The frozen plan must read test state once before selection.

Required behavior:

```text
load TestStateStore
        ↓
freeze selection
        ↓
execute
        ↓
collect all final outcomes
        ↓
update state
        ↓
atomic save
```

Do not mutate persistent selection inputs while the plan is still being formed.

Relevant symbols:

```text
archon/src/cli.rs:
  TestStateStore
  TEST_STATE_SCHEMA_V2
  test_state_target_key
  TestRunSummary::finish

archon/src/test_plan.rs:
  TestPlanOptions
  TestPlanV2
  TestShardSpec
```

---

# 14. Source fixture lane must join the same plan

Current source infrastructure is already structurally close.

Files:

```text
archon/src/source_test/mod.rs
archon/src/source_test/fixture.rs
```

Key symbols:

```text
SourceTestId
DiscoveredFixture
discover_fixtures
plan_source_fixtures
catalog_source_fixtures
run_source_fixtures
run_source_lane
SourceLaneReport
```

The current issue is timing: source fixtures are planned/run at the end of each package after runtime target execution.

Required architecture:

```text
source discovery
    ↓
SourceTestDescriptor
    ↓
WorkspaceTestCatalog
    ↓
same StableTestId/filter/history/shard selection
    ↓
PlannedSourceTest
    ↓
source execution engine
```

This preserves:

```text
ARCH-TEST-SOURCE-RUNTIME-LANES
ARCH-TEST-SOURCE-PRE-ARTIFACT
```

A source fixture must remain discoverable even when the package runtime artifact cannot be built.

That means catalog collection should not make source discovery contingent on successful runtime target construction.

---

# 15. Legacy testkit/Harness compatibility

Legacy reflection remains in:

```text
packages/testkit/src/registration.telos
```

with:

```text
TestDescriptor
DiscoveredTest
TestCatalog
```

and in Archon:

```text
archon/src/harness.rs
archon/src/supervise.rs
archon/src/test_plan.rs::TestPlan
```

This is acceptable as a transitional lane.

But its status must be precise:

> Legacy reflection is a compatibility input, not canonical static testing authority.

Do not allow new functionality to require legacy behavior.

In particular:

- V2 listing must remain catalog-only.
- V2 filtering must invoke only selected private entries.
- V2 stdout must remain ordinary guest output.
- V2 event truth must remain host-authoritative.
- Legacy `##archon-test` protocol must never be accepted as V2 authority.

Longer-term retirement can happen after all in-tree packages are migrated.

---

# 16. Workstream D — preserve direct-entry execution architecture

The direct-entry system is one of the stronger parts of the implementation. It should be hardened, not redesigned.

## Artifact side

### `telos-compiler-artifact/src/test_catalog_v2.rs`

Key symbols:

```text
TEST_EXECUTION_PROTOCOL_V1

TestExecutionCapability
SelectedTestEntryRequestV1
TestExecutionRequestV1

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

derive_test_instance_seed
```

Important existing design:

```text
StableTestId
  logical package identity
  structured target role
  canonical module/owner/callable
  registration kind

ArtifactIdentity
  source/interface/semantic/query/metadata/executable generation

TestEntryId
  ArtifactIdentity + StableTestId + adapter identity
```

`package_identity_digest()` in:

```text
telos-core/src/modules/package_artifact.rs
```

is correctly based on package name/version via `TeloscPackageIdentity`, not package contents.

Preserve that.

---

## Private entry authority

### `telos-compiler-artifact/src/test_entries_v1.rs`

Key symbols:

```text
TestEntryAuthorityV1
TestEntryAuthoritySectionV1

validate
validate_against_catalog
rebind_to_catalog
```

This table must remain private executable authority.

Required invariant:

```text
public TestCatalogEntry
        ≠
invocable callable capability
```

Loading must continue to prove:

```text
catalog.test_id
catalog.entry_id
catalog.kind
catalog.parameter_count
        ==
private authority row
```

before allowing direct execution.

---

# 17. Producer-side test catalog requirements

File:

```text
telos-core/src/modules/package_artifact.rs
```

Key symbols:

```text
project_test_catalog_section
project_test_catalog_v2_section
project_test_entry_authority_section
package_identity_digest
```

The intended ownership is correct:

```text
SemanticSnapshot.testing_registrations
        ↓
public TEST_CATALOG_V2
        +
private TEST_ENTRIES
```

The compiler should never recreate registrations by:

- scanning arbitrary attribute names;
- reflecting methods;
- parsing test names;
- looking at output text.

Registration authority must come from:

```rust
snapshot.testing_registrations
```

only.

---

# 18. Loaded execution requirements

File:

```text
telos-core/src/modules/package_executable.rs
```

Key symbols include:

```text
PrivateTestAdapter
DirectBenchmarkMeasurement
DirectTestExecutionOutput

PreparedDirectTestEntry
PreparedDirectTestExecution
DirectTestProtocolError
DirectTestReceiverMode
ResolvedDirectTestEntry

LoadedPackageArtifact
LoadedPackageArtifact::execution_capability
prepare_direct_test_execution
execute_direct_test_entry

execute_bench_direct_entry
execute_property_direct_entry
invoke_nullary_target
resolve_direct_test_catalog_entry
```

The plan/execution boundary should remain:

```text
Archon plan
    sends:
      StableTestId
      TestEntryId
      ordinal
      exact ArtifactIdentity
      exact target identity
      run identity
      root seed
          ↓
LoadedPackageArtifact::prepare_direct_test_execution
          ↓
validated private adapter
          ↓
execution
```

No guest-side string filter should reselect cases after this boundary.

---

# 19. Test instance lifecycle requirements

Host supervision must continue to own terminal truth.

Relevant files:

```text
archon/src/harness.rs
archon/src/supervise.rs
archon/src/cli.rs
```

Key symbols:

```text
CaseRecord
EventRecord
EventKind
TargetReport
HarnessSink::direct
validate_direct_event_prefix

CaseClock
Watchdog
RunFailure
terminal_for
```

Required terminal invariant:

```text
TestStarted
   ↓
exactly one host-authoritative terminal outcome:
   Passed
   Failed
   Skipped
   TimedOut
   Crashed
   Cancelled
```

Malformed structured events must remain protocol failures.

A child process that terminates after `TestStarted` must be attributed to that exact `TestInstanceIdentity`.

---

# 20. Workstream E — artifact fail-closed stabilization

The verification record reported malformed authority/metadata cases and an enum round-trip failure.

Do not assume all four still have the same root cause at current HEAD. Current source already contains some expected checks, particularly `MetadataSectionV1::decode_with_allocation_budget()`, so reproduce them on current HEAD before modifying implementation.

## Metadata

File:

```text
telos-compiler-artifact/src/metadata.rs
```

Key symbols:

```text
MetadataSectionV1
MetadataPreflightLimits
MetadataSectionError
MetadataTransportError

validate_envelope
MetadataSectionV1::from_bundle
MetadataSectionV1::decode_bundle
MetadataSectionV1::decode_bundle_with_allocation_budget
MetadataSectionV1::encode
MetadataSectionV1::decode_with_allocation_budget
MetadataSectionV1::decode
validate_metadata_preflight
validate_and_charge_metadata_preflight
```

The correct ordering is:

```text
borrow wire bytes
    ↓
validate section schema/tag values
    ↓
validate wrapper/inner/profile/identity envelope
    ↓
inspect actual payload budgets
    ↓
copy charged payload
    ↓
probe inner header
    ↓
validate outer/inner agreement
    ↓
allocate/decode metadata graph
    ↓
validate graph
    ↓
commit allocation transaction
```

Do not consume transaction budget on failure.

---

# 21. Semantic-world authority validation

File:

```text
telos-compiler-artifact/src/semantic/world.rs
```

Central symbols:

```text
SemanticWorldV3
SemanticWorldV4
SemanticWorldValidationView

SemanticWorldV3::validate
SemanticWorldV4::validate
SemanticWorldValidationView::validate_inner

validate_invocation_target
trait_reaches_requirement_owner
validate_behavioral_family_spec
```

The reported hostile tests exercise distinct invariants.

### Associated value authority

Test:

```text
associated_denotation_rejects_member_without_primary_owner_authority
```

An `AssociatedSurfaceRecordV1` is not allowed to **invent** a variant merely by listing it.

Required relation:

```text
associated member reference
      ↓
must resolve to primary declaration authority
      ↓
enum/data/type-member authority
```

The surface is an index/projection, not an authority source.

### Conditional behavioral family authority

Test:

```text
behavioral_family_capture_requires_conditional_member_authority
```

Current behavioral-family validation already checks:

```rust
target callable exists
conditional.callable == target callable
operation matches family spec
```

But the captured conditional selection must additionally be justified by the serialized conditional-inherent member authority:

```text
ConditionalDispatchSelectionV1
    impl_id
    callable
    declaring_owner
    side
        ↓
must correspond to
ConditionalInherentSetV1 / ConditionalInherentMemberV1
```

A `ConformanceHeadRecordV1` alone is not enough.

The validator must not infer authority merely from the existence of the callable signature.

---

# 22. Enum requirement codec requirements

Relevant types in:

```text
telos-compiler-artifact/src/semantic/world.rs
```

include:

```text
EnumRequirementOwnerV1
CaseRequirementResultV1
CaseRequirementStatusV1
```

The round-trip test requires exact preservation of:

```text
Satisfied
Missing
Incompatible
Blocked
```

and two different orderings:

```text
requirements:
  canonical selector/owner ordering

case_statuses:
  semantic source ordering
  with requirement_order / variant_order
```

Do not “fix” this by sorting `case_statuses` on decode.

The source order is part of the encoded semantic product.

---

# 23. Workstream F — fix the semantic artifact-manifest model, not just `47 → 48`

This audit found a deeper issue than the verification's stale count.

File:

```text
telos-semantic/src/artifact/manifest.rs
```

The module-level documentation says:

> Every `SemanticSnapshot` field ... has an explicit `ArtifactAuthorityDisposition`.

But the live `SemanticSnapshot` now has **57 public fields**, while `SNAPSHOT_FIELD_MANIFEST` has **48 rows**.

The omitted fields currently include:

```text
attribute_analyses
privileged_attributes
testing_registrations
attribute_argument_packs
class_wide_attribute_targets
pending_attribute_providers
static_callable_programs
module_function_tables
module_routes
```

This is not merely a stale integer.

Several omitted fields are demonstrably artifact-relevant:

- `privileged_attributes` is reconstructed from `ATTRIBUTES`;
- `attribute_argument_packs` is reconstructed from `ATTRIBUTES`;
- `class_wide_attribute_targets` is reconstructed from `ATTRIBUTES`;
- `pending_attribute_providers` is reconstructed from `ATTRIBUTES`;
- `testing_registrations` is reconstructed from `TEST_CATALOG_V2`;
- `static_callable_programs` is reconstructed from semantic-world static callable bodies.

The import path explicitly builds these in:

```text
telos-semantic/src/artifact/import.rs
```

Therefore the manifest's claim of exhaustive authority coverage is currently false.

---

# 24. Required manifest repair

Do not just change:

```rust
assert_eq!(SNAPSHOT_FIELD_MANIFEST.len(), 47);
```

to `48`.

Instead classify **all 57 fields**.

Likely dispositions, subject to exact existing artifact contracts:

| Field | Required classification direction |
|---|---|
| `attribute_analyses` | `SourceOnly` / intentionally absent after source-free import |
| `privileged_attributes` | `Wire` via `ATTRIBUTES` |
| `testing_registrations` | `DerivedOnLoad` from authenticated `TEST_CATALOG_V2` + signatures |
| `attribute_argument_packs` | `Wire` via `ATTRIBUTES` |
| `class_wide_attribute_targets` | `Wire` via `ATTRIBUTES` |
| `pending_attribute_providers` | `Wire` via `ATTRIBUTES` |
| `static_callable_programs` | `Wire` via `SEMANTIC_WORLD::static_callable_bodies` |
| `module_function_tables` | likely `DerivedOnLoad`/recertified rather than independently serialized |
| `module_routes` | source-free import currently intentionally recertifies; classify accordingly |

Then replace the misleading magic-number test with an exhaustive expected field set plus uniqueness checks.

The test should assert:

```text
every actual architecture-owned snapshot field is classified exactly once
no unknown manifest field exists
no duplicate manifest field exists
```

If maintaining exhaustive field names manually is unacceptable, define the snapshot field inventory through a macro shared between the struct declaration and manifest. Otherwise every new snapshot field can silently escape the persistence audit again.

---

# 25. Workstream G — preserve ATTR001 architecture while repairing regressions

ATTR001 itself should not be reopened architecturally.

## Semantic identity and analysis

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

AttributedMemberKind
AttributedMember
AttributeArgumentSite

collect_supported_attribute_argument_sites
```

This owns canonical source/application identity.

Do not replace these IDs with source ranges or ordinal-only identities.

---

## Privileged staging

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

Canonical phase order is:

```text
Layout
→ Implementation
→ Registration
→ Dynamic
→ DynamicClass
```

Do not duplicate this phase order in compiler/core code.

---

## Static hook effects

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

Hooks must publish checked typed effects. Compiler/runtime layers must consume them rather than re-executing privileged source semantics.

---

## Canonical publication

### `telos-semantic/src/attribute_publication.rs`

Key symbols:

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

This remains the reusable declaration-level authority for:

```text
reflection
artifact persistence
incremental fingerprints
compiler lowering
```

---

# 26. Frozen compiler planning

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

The crucial architectural property is transactional:

```text
collect all staged effects
       ↓
validate conflicts/authority
       ↓
commit once
       ↓
FrozenAttributePlan
```

Do not mutate declaration/runtime structures incrementally while processing attributes.

A failure must not partially publish:

- hidden slots;
- method chains;
- providers;
- representations;
- registrations.

---

# 27. VM authority

### `telos-core/src/vm/attribute.rs`

Important symbols include:

```text
RepresentationRuntimeRegistry
HiddenSlotInitializationKey
ResolvedHiddenAttributeSlot

AttributeLayoutSlotObject
AttributeInvocationObject

ensure_method_attribute_chain_ready
enter_method_attribute_chain

materialize_dynamic_attribute_stage
materialize_attribute_stage
enter_attribute_implementation

attribute_layout_slot_get
attribute_layout_slot_set
attribute_layout_slot_get_or_init

resume_attribute_implementation
forward_attribute_declaration
check_attribute_forward_result

register_storage_representation
start_represented_class_field_read
start_represented_class_field_write
start_represented_data_build
install_class_storage_representations
install_data_storage_representations
```

The VM must remain the only issuer of runtime capability objects such as:

```text
AttributeInvocation
AttributeLayoutSlot
StorageCell
```

Do not expose raw heap offsets or allow Telos code to construct these capabilities.

---

# 28. Attribute artifact

### `telos-compiler-artifact/src/attribute.rs`

Key symbols:

```text
ATTRIBUTE_SECTION_SCHEMA_V1
AttributeSectionLimitsV1
AttributeArtifactSectionV1

encode
encode_with_project_inventory
decode
decode_with_allocation_budget
validate_limits
```

The attribute section is semantic/runtime closure, not a request to replay source attribute hooks after loading.

Imported attributes must reproduce the same frozen result as source compilation.

---

# 29. Workstream H — restore the heap `Object` size invariant

The verification run measured `Object` at 56 bytes while `INV-12` expects 48.

Relevant files:

```text
telos-core/src/heap/object.rs
telos-core/src/heap/persistent_hash.rs
```

New ATTR001-specific variants include:

```rust
AttributeInvocation(Box<AttributeInvocationObject>)
AttributeLayoutSlot(Box<AttributeLayoutSlotObject>)
StorageCell(Box<StorageCellObject>)
```

They are already boxed, so do not automatically blame those variants.

### Required implementation method

Instrument sizes for every unboxed `Object` payload on both `next` and `feat-attributes`.

Identify the actual max-size variant.

If a cold payload grew past the old enum maximum, box either:

- the entire cold payload, or
- its newly added large state.

Do not simply update:

```rust
size_of::<Object>() == 56
```

unless a deliberate VM architecture decision accepts the global arena-cost increase.

A size increase from 48 to 56 is approximately a 16.7% increase in the payload slot before allocator/metadata overhead and affects unrelated heap objects.

---

# 30. Workstream I — Universe source/catalog/module authority convergence

The production architecture here is already mostly correct.

## Canonical source authority

### `telos-modules/src/builtin.rs`

Key symbols:

```text
UniverseNodeSpec
UniverseNodes
UNIVERSE_NODES

UniverseSourceMode
UniverseSourceProvider

UniverseSourceProvider::source_id
UniverseSourceProvider::load_interface
UniverseSourceProvider::load_parsed
UniverseSourceProvider::source_text
UniverseSourceProvider::contains
UniverseSourceProvider::kind
UniverseSourceProvider::nodes
```

The provider must remain the canonical source/interface authority.

---

## Interface derivation

### `telos-modules/src/builtin_interface.rs`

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

Important invariant:

```text
source declaration
    ↓
canonical source owner
    ↓
root convenience alias
```

A root alias must not fabricate a root-owned declaration.

---

## Resolver

### `telos-modules/src/resolver.rs`

Key symbols:

```text
ImportPathIdentity
ResolutionTopologyDependencies
ImportResolutionProduct
ImportResolutionTrace

ModuleResolver

universe_location
resolve_import
resolve_import_product
resolve_import_with_trace
load_package_surface
locate_project_module
load_parsed
load_interface
```

The resolver must preserve:

```text
ProjectIdentity::Universe
canonical ModulePath
source-defined exposure
canonical virtual SourceId
```

Compatibility aliases must be represented as routes/import aliases, not alternate canonical module identities.

---

# 31. Do not mass-update Universe tests

Some current tests visibly mix terminology such as:

```text
reflect
reflection
selector at root
selector under reflection
```

That can indicate stale compatibility expectations rather than a production bug.

The required order is:

```text
current canonical packages/universe/src tree
        ↓
generated Universe catalog
        ↓
UniverseSourceProvider
        ↓
BuiltinInterfaceBuilder
        ↓
ModuleResolver
        ↓
tests
```

Decide the canonical source spelling first.

Then update either production or tests based on that authority.

Do not make `UniverseSourceProvider` synthesize alternative paths just to satisfy stale tests.

---

# 32. Key Universe tests

Files:

```text
telos-modules/tests/builtin_catalog.rs
telos-modules/tests/universe_canonical_sources.rs
telos-modules/tests/universe_project_model.rs
telos-modules/tests/integration.rs
```

Important tests:

```text
bcat_01_universe_nodes_source_parity
bcat_02_reflection_exposed_children_in_nodes
bcat_05_load_interface_selector_exports_selector
bcat_08_root_alias_does_not_create_synthetic_declaration
bcat_09_non_root_source_declarations_are_not_implicitly_exported

universe_canonical_sources_match_catalog_and_have_valid_unlinked_interfaces

builtin_roots_are_packages_and_nested_nodes_have_stable_virtual_uris

test_module_resolver_universe_imports_use_source_exposure
test_module_resolver_universe_relative_import_preserves_project_identity
```

The correct fix should make these agree through one source authority rather than individually special-casing each test.

---

# 33. Workstream J — finish or remove the incomplete URL split

The URL package is not currently a coherent package.

Current state includes:

```text
packages/url/Archon.toml                 empty
packages/url/src/.telos                 empty
packages/url/src/authority.telos        empty
packages/url/src/hierarchy.telos        empty
packages/url/src/reference.telos        empty
packages/url/src/scheme.telos           empty

packages/url/src/host.telos             implemented
packages/url/src/uri.telos              partial/inconsistent
packages/url/src/url.telos              large existing monolith
```

The verification record correctly says successful check/build did not exercise the split implementation.

There are concrete inconsistencies in `uri.telos`, including duplicate `URIPath` declarations and conflicting `file` scheme definitions.

## Required decision

Choose exactly one:

### Preferred: finish the split

Target module ownership:

```text
url
├── scheme
├── authority
├── host
├── hierarchy/path
├── reference
├── uri
└── url-specific convenience facade
```

Root `.telos` should expose/re-export the intended public API.

`Archon.toml` must declare the package properly.

Move implementation out of `url.telos` until it becomes only a coherent façade or remove it after migration.

### Alternative

Revert the incomplete split and keep the monolith until a separate URL implementation program.

Do not leave both models active.

---

# 34. URL package acceptance requirements

At minimum test:

```text
scheme parsing
absolute URI
relative URIReference
authority parsing
userinfo
registered host
IPv4
IPv6
port range
absolute/rootless/empty path distinctions
query
fragment
percent encoding
invalid percent encoding
relative resolution
opaque/rootless URI behavior
URN behavior if exposed
canonical rendering
```

And pin the intended module ergonomics:

```telos
import url

const a = url("https://example.com")
const b = url.uri("urn:example:test")
const c = url.urn("urn:example:test")

from url import urn
const d = urn("urn:example:test")
```

if this remains the accepted API direction.

---

# 35. Workstream K — semantic incremental/cold-parity repair

Do this **after** regression provenance and the smaller cross-cutting failures.

The broad semantic failure set should not be repaired test-by-test.

The common architecture to inspect is the semantic query system.

## Query identities

### `telos-semantic/src/db/key.rs`

Key symbols:

```text
QueryFingerprint
InputFingerprint
ProductFingerprint

QueryKey
QueryKind
QueryKind::ALL
```

Every reusable product needs three distinct concepts:

```text
QueryKey
    identity of requested semantic fact

InputFingerprint
    exact inputs that justify recomputation/reuse

ProductFingerprint
    semantic value visible to downstream consumers
```

Do not use one as a substitute for another.

---

# 36. Query execution/dependencies

### `telos-semantic/src/db/query.rs`

High-value symbols:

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

A large fraction of the reported incremental failures can arise from one of four faults:

```text
missing dependency edge
excess dependency edge
input fingerprint omits semantic input
product fingerprint includes nonsemantic/provenance input
```

Investigate those categories before changing tests.

---

# 37. Fingerprinting hotspots

### `telos-semantic/src/db/fingerprint.rs`

Especially important after ATTR001 route/publication changes:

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

ATTR001 made effective routes and attribute publications semantically visible. The required rule is:

> A new route/publication must invalidate exactly the consumers whose semantic product changes—no fewer and no more.

Avoid global generation invalidation as a shortcut.

---

# 38. Semantic products

### `telos-semantic/src/db/product.rs`

Important types:

```text
DeclarationSurfaceProduct
CallableSignatureProduct
FieldSignatureProduct
EnumRequirementsProduct

LinkedNameFact
LinkedNameProduct
PublicExportFact
PublicExportProduct
ModuleBehaviorRouteFact
ModuleBehaviorRouteProduct

SemanticProduct
```

`DeclarationSurfaceProduct` now includes:

```rust
generated_callable_signatures
effective_routes
```

That is a likely high-value boundary for incremental parity investigation because route-aware fingerprinting was added during ATTR001.

---

# 39. Workstream L — package testing migration and acceptance

The following packages should be treated as primary acceptance surfaces for the new test model:

```text
packages/testkit
packages/cli
packages/hypothesis
packages/attributes
packages/weave
packages/infra
packages/url
```

Current manifests show that `testkit`, `cli`, `hypothesis`, `attributes`, and `weave` already have explicit testing worlds/targets.

The goal is not to create nested test packages. The tests world remains part of the owning package topology.

Required acceptance should prove:

```text
module-level @test discovery
class-owned @test discovery
@example registration
@property registration
@bench registration

filter by display identity
filter by --id
filter by kind
filter by tag

--failed
--shard
--list
--catalog

skip
timeout
isolation

direct module function invocation
fresh receiver for instance method
property private adapter
structured benchmark result
```

---

# 40. Attribute-driven test execution semantics

Once the global plan is implemented, the intended semantics for declarations should remain:

```telos
@test
fn t() -> Unit { ... }

@example
fn usage() -> Unit { ... }

@bench
fn b() { ... }

@property
fn p(_ x: Int) -> Unit { ... }
```

Within a reachable runtime target:

```text
@test      → kind Test
@example   → kind Example
@property      → kind Property
@bench     → kind Bench
```

Bare:

```text
archon test
```

selects:

```text
Test ∪ Example ∪ Property
```

and excludes `Bench`.

Bare:

```text
archon bench
```

selects declaration-level `Bench`.

A manifest:

```toml
[[bench]]
```

is a **package executable target**, not the same thing as `@bench`.

Likewise `[[example]]` and `@example` are separate concepts.

Preserve this distinction throughout CLI diagnostics.

---

# 41. Workstream M — history architecture

Current state lives in:

```text
archon/src/cli.rs
```

through:

```text
TEST_STATE_SCHEMA_V2
TestStateStore
```

Current useful persisted authority is deliberately modest:

```text
failed StableTestIds
successful target ArtifactIdentity
```

That is enough for:

```text
--failed
--changed
```

baseline behavior.

Do not expand history to durations/flakiness/baselines until the global planner is complete.

Future additions can include:

```text
duration
timestamp
flakiness
machine metadata
benchmark baselines
semantic changed-test dependency evidence
```

but none are necessary for initial stabilization.

---

# 42. Workstream N — benchmark architecture

The baseline benchmark implementation is adequate for the first stable version.

Relevant implementation:

```text
telos-core/src/modules/package_executable.rs
```

with:

```text
DirectBenchmarkMeasurement
execute_bench_direct_entry
```

Current baseline behavior records:

```text
warmup iterations
measured iterations
elapsed nanoseconds
derived ns/iteration
```

Do not couple benchmark statistics to ordinary test truth.

Future work—explicitly deferred—includes:

```text
sample distributions
median/percentiles
confidence intervals
stored baselines
regression thresholds
machine/environment fingerprints
configurable warmup policy
```

---

# 43. Workstream O — compatibility cleanup after stabilization

After all in-tree testing targets use V2 direct entries, progressively retire:

```text
TEST_CATALOG V1
legacy TestPlan
testkit reflection TestCatalog as runner authority
ARCHON_TEST_FILTER guest-side selection
name-based crash restart exclusion
##archon-test sentinel lifecycle authority
```

But retirement must happen only after migration.

Do not delete compatibility paths merely to make the new architecture look cleaner while actual packages still depend on them.

---

# 44. Key file/symbol map

This is the core implementation map an implementer should keep open.

| Responsibility | File | Principal symbols |
|---|---|---|
| Package test topology | `telos-modules/src/testing.rs` | `PackageTestTopology`, `EffectiveTestsWorld`, `PackageUnitTestTarget`, `PackageTestTarget`, `Manifest::test_topology`, `effective_tests_world`, `discover_roots` |
| Runtime target selection | `archon/src/target.rs` | `TargetId`, `SelectedBuildTarget`, `unit_library_target`, `unit_binary_target`, `unit_test_targets`, `select_named_target_at` |
| CLI orchestration | `archon/src/cli.rs` | `run_test_command`, `WorkspaceTestRequest`, `TestRunSummary`, `run_package`, `prepare_v2_direct_plan`, `run_v2_direct_target`, `TestStateStore` |
| Test planning | `archon/src/test_plan.rs` | `TestPlanOptions`, `TestShardSpec`, `TestPlanV2`, `TestPlanV2::build_with_options`, `verify_against`, legacy `TestPlan` |
| Source tests | `archon/src/source_test/mod.rs` | `plan_source_fixtures`, `catalog_source_fixtures`, `run_source_lane`, `SourceLaneReport` |
| Source fixture discovery | `archon/src/source_test/fixture.rs` | `SourceTestId`, `DiscoveredFixture`, `discover_fixtures` |
| Host events | `archon/src/harness.rs` | `CaseRecord`, `EventRecord`, `HarnessSink`, `TargetReport`, `validate_direct_event_prefix` |
| Supervision | `archon/src/supervise.rs` | `Watchdog`, `CaseClock`, `RunFailure`, `terminal_for` |
| Static testing semantics | `telos-semantic/src/testing_attribute.rs` | `TestingPackageAuthority`, `TestRegistration`, `TestRegistrationProduct`, `build_registration_product`, `validate_property_registrations`, `import_catalog_product` |
| Telos test attributes | `packages/testkit/src/registration.telos` | `test`, `example`, `bench`, policy attributes, registration keys, compatibility `TestCatalog` |
| Property attributes | `packages/hypothesis/src/property/property.telos` | `property`, `propertyOptions`, `example`, `strategy`, registration/policy keys |
| Public V2 catalog | `telos-compiler-artifact/src/test_catalog_v2.rs` | `StableTestId`, `ArtifactIdentity`, `TestEntryId`, `TestCatalogSectionV2`, `TestExecutionRequestV1`, `TestTargetIdentityV2` |
| Private test authority | `telos-compiler-artifact/src/test_entries_v1.rs` | `TestEntryAuthorityV1`, `TestEntryAuthoritySectionV1`, `validate_against_catalog` |
| Catalog projection | `telos-core/src/modules/package_artifact.rs` | `project_test_catalog_v2_section`, `project_test_entry_authority_section`, `package_identity_digest` |
| Direct execution | `telos-core/src/modules/package_executable.rs` | `LoadedPackageArtifact`, `PreparedDirectTestExecution`, `PrivateTestAdapter`, `execute_direct_test_entry`, `execute_property_direct_entry`, `execute_bench_direct_entry` |
| Attribute source identity | `telos-semantic/src/attribute_analysis.rs` | `AttributeApplicationId`, `AttributeArgumentId`, `AttributeOwnerId`, `AttributeArgumentAnalysis` |
| Attribute staging | `telos-semantic/src/attribute_staging.rs` | `PrivilegedProtocol`, `PHASE_ORDER`, `PrivilegedAttributeApplication`, `TargetView`, `provider_preflight` |
| Attribute effects | `telos-semantic/src/attribute_context.rs` | `StagedHookEffect`, `StagedCallEvidence`, `HookRecorder`, `AttributeContextOperation` |
| Attribute publication | `telos-semantic/src/attribute_publication.rs` | `AttributePublicationProduct`, `build_attribute_publications`, `compute_publication_digest` |
| Frozen attribute plan | `telos-core/src/compiler/attribute_plan.rs` | `FrozenAttributePlan`, `DeclarationTransaction`, `ExecutableChain`, `Mediator`, `HiddenSlot`, `PlanConflict` |
| Attribute VM | `telos-core/src/vm/attribute.rs` | `AttributeInvocationObject`, `AttributeLayoutSlotObject`, representation and mediation entry points |
| Attribute wire | `telos-compiler-artifact/src/attribute.rs` | `AttributeArtifactSectionV1`, `AttributeSectionLimitsV1` |
| Metadata wire | `telos-compiler-artifact/src/metadata.rs` | `MetadataSectionV1`, `validate_envelope`, `decode_with_allocation_budget`, `validate_metadata_preflight` |
| Semantic artifact | `telos-compiler-artifact/src/semantic/world.rs` | `SemanticWorldV3/V4`, `SemanticWorldValidationView`, `validate_inner`, `validate_invocation_target` |
| Snapshot persistence audit | `telos-semantic/src/artifact/manifest.rs` | `SNAPSHOT_FIELD_MANIFEST`, `ArtifactAuthorityDisposition` |
| Artifact import | `telos-semantic/src/artifact/import.rs` | source-free `SemanticSnapshot` reconstruction, imported attribute/testing products |
| Snapshot | `telos-semantic/src/snapshot.rs` | `SemanticSnapshot`, `has_source_free_artifact_contents` |
| Semantic query IDs | `telos-semantic/src/db/key.rs` | `QueryKey`, `QueryKind`, `InputFingerprint`, `ProductFingerprint` |
| Semantic query engine | `telos-semantic/src/db/query.rs` | query functions, dependency refresh, `query_attribute_publication` |
| Fingerprints | `telos-semantic/src/db/fingerprint.rs` | route/publication/body/import fingerprint functions |
| Query products | `telos-semantic/src/db/product.rs` | `SemanticProduct`, `DeclarationSurfaceProduct`, module/export products |
| Universe source authority | `telos-modules/src/builtin.rs` | `UniverseSourceProvider`, `UniverseNodeSpec`, `UNIVERSE_NODES` |
| Universe interfaces | `telos-modules/src/builtin_interface.rs` | `UniverseSourceDeclarationCatalog`, `BuiltinInterfaceBuilder` |
| Module resolution | `telos-modules/src/resolver.rs` | `ModuleResolver`, `ImportResolutionProduct`, `resolve_import*`, `load_interface` |
| Heap invariant | `telos-core/src/heap/object.rs` | `Object` |
| Heap size test | `telos-core/src/heap/persistent_hash.rs` | `object_slot_size_is_unaltered` |

---

# 45. Exact implementation dependency order

The work should proceed in this dependency order:

```text
P0  Reproduce current HEAD + next differential sentinels
 │
 ├─ P1  Mechanical fixture/path cleanup
 │      + complete persistence-manifest inventory
 │
 ├─ P2  Artifact fail-closed / codec regressions
 │
 ├─ P3  Object 48-byte invariant
 │
 ├─ P4  Universe source/catalog/resolver regressions
 │
 ├─ P5  URL package completion/retraction
 │
 └─ P6  Re-run broad baseline
          │
          ▼
P7  Semantic incremental/cold-parity repair
          │
          ▼
P8  Registration-result shape hardening
          │
          ▼
P9  WorkspaceTestCatalog collection phase
          │
          ▼
P10 WorkspaceTestPlan global selection
          │
          ├─ unknown-ID-before-launch
          ├─ global shard
          ├─ --failed
          ├─ --changed
          └─ source/runtime lane selection
          │
          ▼
P11 Plan-only execution phase
          │
          ▼
P12 Package migration / legacy isolation
          │
          ▼
P13 Full release certification
```

P8 can technically be implemented earlier, but placing it after regression stabilization minimizes the number of simultaneous semantic changes.

---

# 46. Things the implementation must explicitly avoid

### Do not create a second test topology

Archon must consume:

```rust
Manifest::test_topology()
```

not rediscover `tests/` independently.

### Do not make every module a target

A target may contain many modules.

Functions registered inside any reachable module belong to that existing target.

### Do not derive execution from reflection

Reflection may observe metadata. It does not determine canonical static runner topology.

### Do not use display names as identity

Display strings are projections for filtering/reporting.

### Do not treat TestId as executable authority

Execution requires:

```text
StableTestId
+
ArtifactIdentity
+
TestEntryId
+
private adapter authority
```

### Do not use artifact digest as stable logical identity

It is generation/freshness evidence.

### Do not let guest stdout define direct test truth

Direct stdout is output only.

### Do not update golden diagnostics while semantic behavior is unresolved

Goldens are downstream evidence.

### Do not solve incremental failures with global invalidation

That would destroy the semantic database architecture.

### Do not loosen artifact validators to make old fixtures decode

Version-specific compatibility must be explicit.

---

# 47. Required verification architecture

Once implementation is complete, verification should be staged.

## Layer 1 — focused invariant tests

```text
test catalog identity
private entry authority
unknown explicit ID
global shard ordering
source/runtime combined shard
host lifecycle
registration shape
artifact hostile matrices
Object size
Universe canonical source/catalog
snapshot manifest exhaustiveness
```

## Layer 2 — package acceptance

```text
testkit
cli
hypothesis
attributes
weave
infra
url
```

through the actual `archon` CLI.

## Layer 3 — crate suites

```text
telos-compiler-artifact
telos-modules
telos-semantic
telos-core
archon
telos-cli
```

## Layer 4 — full workspace

The previous verification did not reach all final workspace/release gates after focused failures. Pasted text

Final certification should include:

```sh
cargo fmt --all -- --check

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo build --workspace --all-targets

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test --workspace --all-targets

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo clippy --workspace --all-targets -- -D warnings

scripts/verify.sh --full
```

plus the project's expected strict Universe configuration.

Environment-only loopback tests should be rerun in an environment that permits local bind; do not weaken them because the current sandbox forbids it.

---

# 48. Final definition of done

I would not call `feat-attributes` fully complete until all of these are true:

| Requirement | Completion criterion |
|---|---|
| ATTR001 source semantics | all scoped attributes produce canonical staged/publication products |
| ATTR001 runtime | source/incremental/artifact/load execution equivalent |
| Attribute persistence | every source-free required field explicitly classified and reconstructed |
| Test registration | result shape validated semantically independent of marker spelling |
| Test catalog | static, deterministic, descriptive |
| Test entry authority | private and fail-closed |
| Runtime TestId | stable across unrelated rebuilds |
| Entry identity | rotates with artifact generation |
| Source identity | shares StableTestId domain type without collision |
| Topology | single `PackageTestTopology` authority |
| Global catalog | all selected runtime/source descriptors collected before execution |
| Global plan | frozen before any body runs |
| Explicit IDs | all validated before invocation |
| Sharding | deterministic across workspace/catalog order |
| `--failed` | selection based on stable IDs |
| `--changed` | target/artifact semantics stable and preplanned |
| Direct lifecycle | host authoritative |
| Property execution | private adapter and replay identity correct |
| Bench execution | structured measurement, not stdout protocol |
| Listing/catalog | body-free for V2/source |
| Legacy | compatibility-only, no new semantics depend on it |
| Universe | source/catalog/interface/resolver have one canonical authority |
| URL | either fully integrated or incomplete split removed |
| Heap | 48-byte `Object` invariant restored or deliberately superseded by an explicit architecture decision |
| Incremental semantic DB | source/cold/incremental products agree without global invalidation |
| Verification | full workspace/release gates run on current HEAD |

The **most consequential implementation after stabilization is the `WorkspaceTestCatalog → WorkspaceTestPlan → execute` refactor**. It resolves the principal documented testing-architecture gap and fixes the current unknown-ID-after-execution flaw at the same time. The most important prerequisite is differential regression classification, because the broad verification currently mixes genuine feature regressions, stale fixtures, compatibility expectations, environment constraints, and historical semantic debt.