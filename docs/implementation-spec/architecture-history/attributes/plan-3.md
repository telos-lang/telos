# Implementation Assignment: Complete Telos Testing Infrastructure, Hypothesis, and Core Package Runtime Health

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

## 0. Mission

Work in the `telos-lang/telos` repository, using the current `feat-attributes` branch as the implementation baseline. At the time this assignment was prepared, the branch head was:

```text
61d6d60fd91c2a3bface57c8d4f86bcf9dbf38ab
docs(attributes): record certification results
```

Do **not** assume that SHA is still current. Refresh the branch before implementation, preserve any newer work, and re-audit affected surfaces before editing.

This is an **implementation assignment**, not merely a design or audit task. Investigate the current state, establish failing discriminators, implement the required architecture, migrate the affected Telos packages, and drive the work to executable package-level acceptance.

The work has three primary objectives:

1. **Make these Telos packages compile correctly and have their intended executable/test surfaces run successfully:**
  - `packages/slotmap`
  - `packages/state`
  - `packages/numerics`
  - `packages/uuid`
  - `packages/parse`

2. **Complete `packages/hypothesis` as a first-class property-testing library**, including its developer-facing API, typing model, generation/search/shrinking/replay machinery, `Arbitrary`, assumptions, deterministic execution, property registration, common testing integration, attribute-driven configuration, and the remaining functionality described by `docs/spec/next/testing/hypothesis`.

3. **Complete the NEXT testing infrastructure end-to-end**, following `docs/spec/arch/testing` and `docs/spec/next/testing`, so that:
  - ordinary test source files under `tests/` are automatically registered as test targets according to the test-root conventions;
  - ordinary static tests use attribute-driven registration;
  - manually authored `Harness`/central-runner files are not required for statically knowable tests;
  - package tests no longer need nested `tests/runtime/src` or `tests/src` pseudo-project layouts;
  - conventional test targets no longer require redundant `[tests]` and `[[test]]` manifest entries;
  - runtime execution is driven from a frozen compiler-issued test catalog and plan rather than runtime reflection rediscovery;
  - `hypothesis` properties participate in exactly the same common test identity, planning, policy, isolation, event, and reporting machinery as ordinary tests.

Do not achieve package success by weakening the type system, converting generic typed code to dynamic reflection, disabling tests, restoring legacy runner-only behavior, or introducing package-specific compiler special cases.

---

# 1. Read These Specifications First

Treat the specifications below as implementation requirements. Read them before modifying code.

## 1.1 Testing architecture — primary implementation authority

Read the complete directory:

```text
docs/spec/arch/testing/
```

In particular:

```text
docs/implementation-spec/architecture-history/testing/README.md
docs/implementation-spec/architecture-history/testing/invariants.md
docs/implementation-spec/architecture-history/testing/topology-discovery.md
docs/implementation-spec/architecture-history/testing/manifest-module-integration.md
docs/implementation-spec/architecture-history/testing/registration-catalog.md
docs/implementation-spec/architecture-history/testing/identity-selection.md
docs/implementation-spec/architecture-history/testing/artifacts.md
docs/implementation-spec/architecture-history/testing/planning-execution.md
docs/implementation-spec/architecture-history/testing/plan-runtime-protocol.md
docs/implementation-spec/architecture-history/testing/orchestration.md
docs/implementation-spec/architecture-history/testing/concurrency-isolation.md
docs/implementation-spec/architecture-history/testing/source-testing.md
docs/implementation-spec/architecture-history/testing/compatibility-migration.md
docs/implementation-spec/architecture-history/testing/implementation-map.md
docs/implementation-spec/architecture-history/testing/verification.md
```

`docs/spec/arch/testing` is the principal architecture guide for how the implementation is divided between:

```text
package/workspace model
    ↓
effective testing world + target topology
    ↓
canonical module graphs
    ↓
canonical declarations
    ↓
attribute registration
    ↓
target test catalogs
    ↓
workspace catalog
    ↓
test plan
    ↓
versioned execution request
    ↓
runtime execution/supervision
    ↓
events/outcomes/reporting
```

Do not collapse those layers into Archon-specific discovery or runtime reflection.

---

## 1.2 NEXT testing semantics and developer API

Read the complete directory:

```text
docs/spec/next/testing/
```

Especially:

```text
docs/spec/next/testing/developer-api.md
docs/spec/next/testing/targets-and-discovery.md
docs/spec/next/testing/manifest-integration.md
docs/spec/next/testing/registration.md
docs/spec/next/testing/catalog-and-planning.md
docs/spec/next/testing/identity-and-selection.md
docs/spec/next/testing/execution.md
docs/spec/next/testing/fixtures-and-context.md
docs/spec/next/testing/events.md
docs/spec/next/testing/archon.md
docs/spec/next/testing/reflection.md
docs/implementation-spec/architecture-history/testing/candidate-spec-migration.md
docs/implementation-spec/architecture-history/testing/candidate-spec-verification.md
docs/implementation-spec/architecture-history/testing/candidate-cross-spec-reconciliation.md
```

The intended normal developer experience is approximately:

```telos
@test
emptyListHasZeroSize() -> Unit {
  expect(List<Int>().size == 0)
}
```

There should be no requirement for the normal static case to write:

```text
Suite(...)
Harness()
harness.register(...)
harness.run
[tests]
[[test]]
```

unless the developer is deliberately using a dynamic suite, custom target, or non-default layout.

---

## 1.3 Hypothesis specification

Read all of:

```text
docs/spec/next/testing/hypothesis/
```

including:

```text
README.md
model.md
developer-api.md
properties.md
strategies.md
arbitrary.md
generation.md
assumptions-and-budgets.md
shrinking.md
replay-and-persistence.md
classification.md
stateful.md
integration.md
migration.md
```

The existing implementation is substantial but not the finished public design. Treat the current implementation as a kernel to preserve and complete, not as the final ergonomic contract.

---

## 1.4 Attribute architecture

The testing work must build on the generalized attribute infrastructure already present on this branch.

Study at least:

```text
packages/universe/src/attribute.telos

telos-semantic/src/attribute_analysis.rs
telos-semantic/src/attribute_context.rs
telos-semantic/src/attribute_staging.rs
telos-semantic/src/attribute_publication.rs
telos-semantic/src/testing_attribute.rs

telos-core/src/compiler/attribute_plan.rs
telos-core/src/compiler/attribute_elaboration.rs
telos-core/src/compiler/attributes.rs
```

Important existing machinery includes:

```telos
trait RegistrationDerive<Target> {
  register(_ target: Target, _ context: RegistrationContext<Target>) -> Unit
}
```

and:

```telos
RegistrationContext.publish(...)
```

The compiler already has:

```text
PrivilegedProtocol::Registration
AttributeEffect::Publish
RegistrationRecord
FrozenAttributePlan::registrations
```

Do **not** construct a second testing-specific attribute compiler.

The current hard-coded bridge in:

```text
telos-semantic/src/testing_attribute.rs
```

is explicitly a migration prototype. Its marker recognition by module/name and its class-method-oriented restrictions are not the desired endpoint.

---

# 2. Architectural Rules That Must Remain True

These rules are non-negotiable.

## 2.1 Package, target, module, and test are distinct concepts

A package is not a test target.

A module is not automatically a test target.

A static test declaration does not create a target.

The hierarchy is:

```text
Package
  ├─ synthesized unit-test target variants
  ├─ integration test targets
  │    └─ canonical module graph
  │         └─ static test registrations
  └─ source/toolchain fixtures
```

Target membership must be decided before test registration.

---

## 2.2 Registration is non-structural

`@test`, `@property`, `@tag`, `@timeout`, and related attributes may contribute metadata for a declaration that already belongs to a target graph.

They may **not** make an otherwise unreachable source file or module become reachable.

Do not implement:

```text
scan every source file for @test
→ treat matching files as tests
```

The correct model is:

```text
determine target root
→ construct canonical module graph
→ analyze declarations
→ elaborate RegistrationDerive
→ collect registrations belonging to that graph
```

---

## 2.3 Static testing must not rely on reflection at execution time

The current compatibility path:

```text
Behavior.methods
→ method.attributes<test>()
→ instantiate class
→ DynamicMethod.call
```

in `packages/testkit/src/registration.telos` is not the final static runner.

Reflection may remain descriptive and may continue to support explicitly dynamic/legacy cases, but a static test must ultimately execute from:

```text
TestPlan
→ selected TestId
→ authenticated artifact-local TestEntryId
→ compiler-generated/private typed adapter
→ invocation
```

A filtered test must not be instantiated, set up, or executed simply so the runtime can discover that it was filtered.

---

## 2.4 Static listing must be inert

Final `archon test --list` behavior must enumerate static tests from compiler/tooling metadata without:

- loading the program;
- executing module initialization;
- invoking test bodies;
- instantiating test receivers;
- generating Hypothesis values.

The existing `--catalog` path is closer to this behavior than the current runtime-driven `--list`. Reconcile the CLI around the architecture rather than preserving two contradictory concepts indefinitely.

---

## 2.5 Stable TestId and artifact-local entry identity are different

The current V1 catalog derives `TestId` partly from `package_digest`. That is transitional.

The final stable logical TestId must derive from stable semantic provenance equivalent to:

```text
stable package identity
+ structured test target identity
+ stable module identity
+ canonical declaration/callable identity
+ primary test-kind identity
+ registration occurrence where semantically required
```

It must **not** intentionally depend on:

```text
artifact digest
absolute checkout path
build directory
display string
VM allocation identity
```

Execution authority is separate:

```text
ArtifactIdentity + TestEntryId
```

A stable TestId identifies the logical test. A private entry identifies how one particular artifact executes it.

---

# 3. Current Repository State You Must Start From

Do not throw away the existing work.

## 3.1 Manifest/test topology is still explicit-target driven

`telos-modules/src/manifest.rs` currently exposes, among other things:

```rust
pub struct Manifest {
    ...
    pub tests: Vec<Target>,
    ...
    development_worlds: BTreeMap<DevelopmentKind, DevelopmentWorld>,
}
```

The current parser requires an authored tests world in situations where test targets exist.

Important current behavior includes:

```rust
Manifest::development_world(...)
Manifest::source_directory(...)
Manifest::world_view(...)
DevelopmentKind::Tests
```

`Manifest::world_view(World::Development(DevelopmentKind::Tests))` currently has no effective default when `[tests]` is absent.

That must change.

---

## 3.2 Archon currently enumerates only `manifest.tests`

Relevant files:

```text
archon/src/target.rs
archon/src/build.rs
archon/src/cli.rs
```

Current behavior includes:

```rust
targets_of(manifest, TargetKind::Test) -> &manifest.tests
```

and `WorkspaceTestRequest::has_runtime_targets` currently checks:

```rust
self.target.is_some() || !manifest.tests.is_empty()
```

`TestRunSummary::run_package` similarly iterates `manifest.tests`.

This cannot discover conventional test roots that have no `[[test]]` declaration.

---

## 3.3 Development test builds currently assume an authored test world

`archon/src/build.rs` builds development overlays using:

```rust
manifest.source_directory(
    World::Development(target.id.kind.development_kind()...)
)
```

and expects the manifest to declare that development world.

Once tests acquire an effective default world, the test build path must consume the resolved/effective topology rather than assuming the declaration exists verbatim in the manifest.

---

## 3.4 The test catalog is still V1

Relevant file:

```text
telos-compiler-artifact/src/test_catalog.rs
```

Current important types:

```rust
pub struct TestId(pub [u8; 16]);

pub struct TestCatalogEntryV1 {
    pub entry: u32,
    pub test_id: TestId,
    pub display_name: String,
    pub module: String,
    pub owner: String,
    pub selector: String,
    pub occurrence: u32,
}

pub struct TestCatalogSectionV1 {
    pub package_digest: [u8; 32],
    pub tests: Vec<TestCatalogEntryV1>,
}
```

Current `TestId::derive` includes the package digest.

The V1 catalog also lacks the full desired data model for:

- structured target identity;
- static test kind;
- stable source identity/span;
- tags;
- timeout/isolation/skip policy;
- property-test metadata;
- private direct entry/adapters;
- stable logical identity independent of artifact bytes.

Do not silently redefine V1 wire semantics. Introduce a versioned successor and migration path.

---

## 3.5 Planning is currently `CatalogPlanningV1`

Relevant file:

```text
archon/src/test_plan.rs
```

The current plan uses:

```text
selected
deselected
ARCHON_TEST_DESELECT
```

and communicates deselection to the guest runtime using names.

This is a migration bridge.

The desired execution model sends the **selected entries**, not the universe of tests minus a list of deselected display names.

---

## 3.6 `testkit` still reflection-discovers ordinary static tests

Relevant files:

```text
packages/testkit/src/registration.telos
packages/testkit/src/harness.telos
packages/testkit/src/suite.telos
packages/testkit/src/context.telos
packages/testkit/src/identity.telos
packages/testkit/src/event.telos
packages/testkit/src/event-stream.telos
packages/testkit/src/outcome.telos
packages/testkit/src/wire.telos
```

The current `TestCatalog.discover` path scans `Behavior.methods`.

Preserve `Suite`/`Harness` for genuinely dynamic tests and migration. Do not preserve runtime reflection as static-test authority.

---

## 3.7 Source fixtures already have useful implementation

`archon/src/source_test.rs` already implements much of the source-test lane around:

```text
<package>/tests/source/**/fixture.toml
```

Preserve that convention.

`tests/source` remains package-relative even when `[tests].path` points elsewhere.

Source fixtures must eventually join runtime descriptors at the `WorkspaceTestCatalog`/planning layer instead of behaving as a completely unrelated command path.

---

## 3.8 `hypothesis` already has a useful typed kernel

Do not rewrite it from zero.

Current implementation includes typed pieces such as:

```text
Strategy<T>
ChoiceProvider
ChoiceProviderFactory<P>
DrawData<P>
Example
Settings
Statistics
PropertySpec<T, S>
SearchEngine
Evaluator
structural regions
complexity ordering
shrink passes
replay providers
collection/combinator strategies
```

Important current files include:

```text
packages/hypothesis/src/choices/
packages/hypothesis/src/core/
packages/hypothesis/src/engine/
packages/hypothesis/src/property/
packages/hypothesis/src/strategies/
packages/hypothesis/src/integration/
```

The low-level kernel is useful. The missing work is largely completion, integration, typing around the source-facing property abstraction, and removal of transitional global/runtime behavior.

---

# 4. Workstream A — Effective Test World and Package Test Topology

Implement the package-level topology owner before mass-migrating package test trees.

## 4.1 Separate authored manifest data from effective test configuration

Do not mutate the conceptual meaning of `Manifest.tests` into a bag containing both authored and inferred targets.

Introduce an explicit topology/resolution layer.

A reasonable shape is conceptually:

```rust
enum TestWorldProvenance {
    Authored,
    DerivedDefault,
}

struct EffectiveTestsWorld {
    namespace: ModuleComponent,
    path: PathBuf,
    provenance: TestWorldProvenance,
}

enum TestTargetRole {
    LibraryUnit,
    BinaryUnit(ModuleComponent),
    Integration(ModuleComponent),
}

enum TestTargetProvenance {
    Synthesized,
    Inferred,
    Explicit,
}

struct PackageTestTarget {
    identity: TestTargetIdentity,
    root: ...,
    provenance: TestTargetProvenance,
}

struct PackageTestTopology {
    effective_tests_world: Option<EffectiveTestsWorld>,
    unit_variants: Vec<...>,
    integration_targets: Vec<PackageTestTarget>,
    source_test_root: PathBuf,
}
```

The exact Rust names may differ, but the concepts must remain explicit.

Prefer adding a focused owner module such as:

```text
telos-modules/src/testing.rs
```

or:

```text
telos-modules/src/test_topology.rs
```

rather than growing `manifest.rs` into the entire testing subsystem.

---

## 4.2 Implement the effective default tests world

When runtime integration testing needs a tests world and the author has no `[tests]` declaration, derive:

```text
namespace = <production namespace>_tests
path      = tests
```

Derived values must go through the same validation as authored values.

Detect and diagnose collisions with:

- production namespace;
- dependency aliases;
- development-world namespaces;
- reserved roots;
- overlapping/illegal paths.

Do not silently select an alternative namespace when a collision occurs. Require the author to resolve the collision explicitly.

---

## 4.3 Implement automatic integration target discovery

Recognize roots only at the effective tests-world root.

Baseline:

```text
tests/foo.telos
    → Integration(foo)

tests/http/.telos
    → Integration(http)
```

Do **not** recursively convert every `.telos` file into an executable target.

For example:

```text
tests/http/.telos
tests/http/client.telos
tests/http/server.telos
```

must be one target:

```text
Integration(http)
```

with `client` and `server` ordinary modules in that target's graph.

A directory is an inferred root only when the ordinary Telos directory-root rule makes it one, i.e. the directory has the appropriate `.telos` root source.

---

## 4.4 Reserve `tests/source`

With the default runtime test path:

```text
tests/
```

exclude:

```text
tests/source/
```

from inferred runtime-target root discovery.

Do not change source fixture discovery when an author uses:

```toml
[tests]
path = "conformance/runtime"
```

Source fixtures still live at:

```text
<package>/tests/source/
```

---

## 4.5 Add the automatic-discovery opt-out

Implement the manifest-owned setting required by the testing specification, equivalent to:

```toml
[package]
autotests = false
```

Use the final spelling reconciled with the package specification.

Its scope is narrow:

`autotests = false` disables only inferred integration targets.

It must **not** disable:

- unit-test variants;
- explicit `[[test]]`;
- source fixtures;
- directly selected explicit targets.

---

## 4.6 Explicit and inferred integration targets share identity

An inferred target and explicit target with the same normalized identity are a collision.

Do not define:

```text
Explicit(foo) != Inferred(foo)
```

Their identity is:

```text
package + Integration(foo)
```

and provenance is metadata.

Use the module system's existing physical-name normalization rules. Do not invent test-only filename normalization in Archon.

---

## 4.7 Build target graphs using ordinary module machinery

Once a root has been recognized:

```text
root
→ canonical module graph
```

must use ordinary source/module semantics.

Do not make Archon recursively scrape source files and hand a synthetic file list to the compiler.

Use existing machinery in:

```text
telos-modules/src/source.rs
```

including its physical source normalization and directory-root model.

---

# 5. Workstream B — Unit-Test Variants

The architecture specifies synthesized unit variants for production targets.

Implement them coherently rather than treating all tests as integration overlays.

A library unit variant conceptually is:

```text
production library module graph
+ test registration visibility
+ dev dependencies
+ testing runtime/catalog metadata
```

It is **not**:

```text
an unrelated external program importing the package library artifact
```

Unit tests must therefore observe ordinary target-internal visibility.

Integration targets must remain external package consumers.

Keep this distinction represented in target identity:

```text
LibraryUnit
BinaryUnit(name)
Integration(name)
```

Do not encode it only into target display names.

If the full unit-test source authoring surface requires additional source/layout work, implement the architecture needed by the specs rather than folding unit tests into integration targets as a shortcut.

---

# 6. Workstream C — Replace the `@test` Prototype with RegistrationDerive

This is a critical convergence point.

## 6.1 Use the generalized registration protocol

Current generalized attribute infrastructure already provides:

```telos
RegistrationDerive<Target>
RegistrationContext<Target>
RegistrationContext.publish(...)
```

and compiler-side:

```text
PrivilegedProtocol::Registration
AttributeEffect::Publish
RegistrationRecord
FrozenAttributePlan
```

Build testing registration on that machinery.

The intended conceptual pattern is:

```telos
data test()

impl Attribute for test {}

impl ... RegistrationDerive<...> for test {
  register(target, context) {
    context.publish(
      <typed testing registration key>,
      target,
      metadata: <typed metadata>
    )
  }
}
```

The final exact target view and generic conformance must be type-correct within Telos's existing attribute target model.

---

## 6.2 Eliminate marker recognition by string/module convention

`telos-semantic/src/testing_attribute.rs` currently identifies testkit's marker using roughly:

```text
module == registration
name   == test
```

That is acceptable only during migration.

The finished implementation should consume typed/frozen registration products.

Do not create equivalent replacement checks such as:

```rust
if attribute_name == "property" { ... }
```

for Hypothesis.

Testing frameworks should publish typed registration metadata through the generalized registration phase.

The compiler/catalog layer may understand a stable **registration schema/key type**, but it must not need bespoke knowledge of arbitrary attribute spelling.

---

## 6.3 Statically validate callable shape

Ordinary `@test` must accept the specified callable shape, including module functions once the language attribute surface permits them.

Baseline:

```text
nullary
non-generic unless explicitly allowed by the test kind
returns Unit
```

Do this before runtime.

The runtime must not discover malformed `@test` methods and then reject them after launch.

---

## 6.4 Support module-function tests

The desired API explicitly permits:

```telos
@test
works() -> Unit {
  ...
}
```

Do not require developers to manufacture:

```telos
class SomeTests {
  @test
  works() -> Unit { ... }
}
```

only because the reflection bridge currently understands methods.

Investigate parser/semantic attribute ownership for module-level callables. If support is incomplete, extend the canonical attribute/callable model rather than working around it in `testkit`.

---

# 7. Workstream D — Typed Test Policy Contributions

Implement policy as separate frozen contributions associated with the same declaration.

At minimum support the currently specified common attributes:

```telos
@test
@tag(#fast)
@tag(#storage)
@timeout(Duration.seconds(1))
...
```

and the common policy model for:

```text
tag
timeout
isolation
skip
```

where currently in scope.

Rules:

- primary registration (`@test`, `@property`, future test kinds) is separate from policy;
- repeated tags are deduplicated deterministically;
- singleton policy contributions conflict if duplicated incompatibly;
- policy without a primary test registration is an orphan error;
- two incompatible primary kinds on the same callable are an error;
- policy folding is deterministic;
- registration and policy publication are atomic with the declaration attribute transaction.

Do not make `@property` internally equivalent to:

```text
@test + runtime flag saying "actually property"
```

It is its own primary test kind, sharing the common testing substrate.

---

# 8. Workstream E — Compiler-Issued Catalog V2 and Private Entries

## 8.1 Preserve V1 as a versioned compatibility artifact

Do not mutate the existing V1 encoding in-place.

Introduce the next version of the test catalog.

Search all call sites of:

```text
TestCatalogSectionV1
TestCatalogEntryV1
TestId::derive
collect_test_targets
TestCatalogSectionV1::from_targets
```

before changing publication.

---

## 8.2 Model public descriptor and private execution entry separately

The public descriptor should contain data sufficient for:

```text
listing
filtering
tags
kind selection
history
IDE integration
replay routing
diagnostics
planning
```

but no general source-level callable capability.

Conceptually:

```rust
struct RuntimeTestDescriptor {
    test_id: StableTestId,
    target: TestTargetIdentity,
    module: StableModuleIdentity,
    declaration: StableDeclarationIdentity,
    kind: TestKindIdentity,
    display_name: String,
    source: Option<StableSourceLocation>,
    tags: Vec<...>,
    policy: EffectiveTestPolicy,
    ...
}
```

Private execution information should be artifact-scoped:

```rust
struct TestEntry {
    entry_id: TestEntryId,
    test_id: StableTestId,
    adapter: PrivateCallableReference,
    ...
}
```

Do not serialize arbitrary reflective callables in the public descriptor.

---

## 8.3 Stable TestId

Introduce a new domain/version for stable logical identities.

The conceptual hash input should include stable structured identities, not strings chosen only for presentation.

Something equivalent to:

```text
TEST_ID_V2 domain
stable package identity
structured target role
stable module key
canonical callable/declaration identity
primary test kind identity
registration occurrence if semantically required
```

must yield the same ID across an unrelated rebuild.

Add a discriminator proving:

```text
edit unrelated body
rebuild artifact
artifact digest changes
TestId remains the same
```

---

## 8.4 Artifact-local entries must fail closed

The plan/runtime relationship must prove that a selected entry belongs to the artifact being launched.

Tests must cover:

- stale artifact;
- stale entry index;
- TestId/entry mismatch;
- unknown TestId;
- forged entry;
- plan created from one artifact but executed against another.

Never fall back to “find something with the same display name.”

---

## 8.5 Generate private typed execution adapters

Support at least:

```text
module function @test
instance method @test
@property
```

and leave an extensible engine boundary for future primary test kinds.

Examples:

```text
module function @test
→ direct callable adapter

instance method @test
→ approved receiver-construction policy
→ typed method invocation

@property
→ Hypothesis property adapter
→ typed strategy generation
→ typed property invocation
```

Do not expose the adapter mechanism as a general reflection/callable API.

---

# 9. Workstream F — WorkspaceTestCatalog and Planning

Introduce or complete the common pre-run catalog layer described by the architecture.

It must combine:

```text
runtime static descriptors
+
source fixture descriptors
```

before final test selection.

Conceptually:

```text
PackageTestTopology
  ↓
runtime target catalogs
source fixture descriptors
  ↓
WorkspaceTestCatalog
  ↓
selectors
  ↓
TestPlan
```

Selection must happen before runtime loading wherever descriptor information is sufficient.

---

## 9.1 Selection semantics

Implement the specified compositional selectors, including the currently applicable subset of:

```text
package/workspace
runtime/source lane
target role
named integration target
stable TestId
test kind
tag include/exclude
previous failures
text filter
replay routing
```

Maintain the crucial CLI distinction:

```text
archon test --test public-api
```

selects the target.

Whereas:

```text
archon test parser
```

uses `parser` as a test text filter after target selection.

Do not overload `--test` to mean a case name.

---

## 9.2 Static list behavior

`archon test --list` should eventually be the normal static catalog listing path.

It should not need the current runtime mechanism:

```text
ARCHON_TEST_LIST=1
launch guest
guest enumerates cases
```

for static tests.

Dynamic `Suite` children may remain absent from static listing until their parent executes. Do not fabricate them.

---

# 10. Workstream G — DirectEntriesV2 Runtime Protocol

Move beyond `CatalogPlanningV1`.

The current model:

```text
plan selected + deselected
→ send ARCHON_TEST_DESELECT
→ guest rediscovers static tests
→ skips deselected names
```

must become selected-entry execution.

The final request should conceptually carry:

```text
artifact/target authority
selected TestIds
corresponding TestEntryIds
instance ordinals
effective policy
derived deterministic seed
protocol/capability version
```

Only selected static tests should be instantiated and run.

Keep legacy environment variables only as an explicitly bounded compatibility bridge.

Do not make V2 continue to depend on:

```text
ARCHON_TEST_FILTER
ARCHON_TEST_DESELECT
ARCHON_TEST_EXCLUDE
```

for static test authority.

---

# 11. Workstream H — `testkit` Runtime Refactoring

Use the existing common runtime rather than creating a new Hypothesis runner.

Relevant files:

```text
packages/testkit/src/context.telos
packages/testkit/src/identity.telos
packages/testkit/src/registration.telos
packages/testkit/src/harness.telos
packages/testkit/src/suite.telos
packages/testkit/src/event.telos
packages/testkit/src/event-stream.telos
packages/testkit/src/failure.telos
packages/testkit/src/outcome.telos
packages/testkit/src/phase.telos
packages/testkit/src/wire.telos
packages/testkit/src/assertion.telos
packages/testkit/src/assertions.telos
```

## 11.1 TestContext must be the execution-scoped authority

Each test instance needs a context containing or backing:

```text
stable TestId
TestRunIdentity
TestInstanceIdentity / ordinal
effective policy
deterministic seed
deadline/cancellation
temporary resources
output/attachments
cleanup
test-engine extension state
```

It must be isolated under parallel execution.

Do not use process-global mutable state for per-test semantics.

---

## 11.2 Preserve structured events

The existing structured host event path is useful.

Preserve/evolve:

```text
TestStarted
terminal outcomes
phase/origin information
structured host event transport
Archon supervision
timeout/crash recovery
```

Do not regress to parsing textual `##archon-test` lines as the primary protocol.

Legacy sentinel output may remain temporarily for compatibility only.

---

## 11.3 Keep `Suite` and `Harness` intentionally dynamic

Do not delete them.

They remain valid for:

```telos
let suite = Suite("generated cases")
...
let harness = Harness()
harness.register(suite)
harness.run
```

when the cases genuinely do not exist statically.

But static tests must not be routed through `Suite` solely because that is how old package tests were written.

---

# 12. Workstream I — Complete `hypothesis`

`packages/hypothesis` must become a complete typed property-testing package integrated into the common test system.

Do not merely make its existing low-level kernel compile.

---

## 12.1 Desired ergonomic property API

The normal source experience must support code equivalent to:

```telos
@property
reverseTwice(_ values: List<Int>) -> Unit {
  expect(values.reversed.reversed == values)
}
```

Multiple generated parameters must not require users to manufacture a tuple wrapper:

```telos
@property
divisionRoundTrip(_ x: Int, _ y: Int) -> Unit {
  assume(y != 0)
  ...
}
```

Support explicit examples:

```telos
@example((0, 1))
@example((1, 1))
@property
...
```

Support property settings:

```telos
@propertyOptions(
  propertySettings(
    maxExamples: 200,
    maxDiscards: 1000,
  )
)
@property
...
```

and composition with common policy:

```telos
@property
@tag(#fast)
@timeout(Duration.seconds(2))
...
```

Exact syntax must follow the specification and current attribute grammar.

---

## 12.2 `@property` is a primary static test kind

Implement `@property` through the same generalized registration infrastructure as `@test`.

It must publish a distinct typed primary registration.

The compiler/catalog builder must reject:

```text
@test + @property
```

on the same declaration unless a future specification explicitly permits composition.

The registration must statically validate:

- at least one generated parameter, where required by the spec;
- result is `Unit`;
- every generated parameter has a usable strategy;
- attribute configuration is closed/static as required;
- explicit examples match the callable parameter schema;
- property options are valid;
- duplicate singleton property policy is rejected.

---

## 12.3 Generate a typed property adapter

Do not implement public-property invocation using reflection over parameter types.

The compiler-generated/private property adapter should know the callable's checked parameter pack.

For each parameter:

```text
explicit @strategy override
        ↓ if absent
Arbitrary<T>.strategy
        ↓
typed Strategy<T>
```

The property adapter should construct the full generated argument pack and invoke the original property callable using its normal typed calling convention.

The library runtime owns generation/search/shrink semantics. The compiler owns the static parameter schema and typed invocation adapter.

---

# 13. Hypothesis Typing Requirements

Preserve static provider and strategy typing.

The existing core model:

```telos
trait Strategy<T> {
  draw<P>(_ drawData: DrawData<P>) -> T
    where P |= ChoiceProvider
}
```

is directionally correct.

Do **not** replace it with:

```text
Any
Object
untyped strategy boxes
reflection-driven choose()
runtime cast chains
```

just to avoid generic conformance issues.

If valid generic trait dispatch or nested conditional conformance currently fails in the compiler/runtime, isolate the defect with a minimal Telos reproducer and fix the shared type/dispatch machinery correctly.

Historical Hypothesis work has exposed failures around generic `Strategy.draw<P>` and conformance-owned callables. The current docs also still record open issues for nested conditional strategy conformances. Reproduce current behavior first; do not assume those historical failures remain identical, but do not hide a surviving compiler bug behind a weaker Hypothesis API.

---

# 14. `Arbitrary` and Derived Generation

Implement the `Arbitrary` surface described by the spec.

The conceptual shape is:

```telos
trait Arbitrary
  where Self::Strategy |= Strategy<Self>
{
  type Strategy
  Self.strategy -> Self::Strategy
}
```

Provide standard conformances for at least the specified foundational types, including:

```text
Bool
Int
Byte
String
Option<T>
List<T>
```

plus other types required by the strategy/spec surface.

Implement:

```telos
data User(...) deriving(Arbitrary)
```

for supported products/sums.

Derived strategies should remain concrete typed strategy values.

Do not erase them into a runtime registry keyed by string type names.

---

## 14.1 Component generation metadata

Implement the specified metadata model, including applicable forms such as:

```text
@range
@size
@weight
```

and parameter-specific strategy override:

```text
@strategy(...)
```

Use typed/static metadata where possible.

Validate illegal combinations at compile time.

For recursive derived types, diagnose a type with no terminating/base generation path instead of entering unbounded runtime recursion.

---

# 15. Hypothesis `assume` Must Be Execution-Scoped

Current `packages/hypothesis/src/core/assume.telos` uses a process-wide/static latch around evaluation.

That is not acceptable as the final implementation because it conflicts with parallel property evaluation and common test isolation.

The desired source API is:

```telos
assume(condition)
```

An assumption failure represents:

```text
Discarded
```

not:

```text
Passed
Falsified
Errored
```

Implement assumption state through the active property/test execution context or an equivalent execution-scoped control channel.

Requirements:

- no process-global mutable rejection latch;
- nested/interleaved property evaluations remain isolated;
- parallel properties cannot observe each other's assumption state;
- discard reason can be retained where useful;
- assumption discard accounting is deterministic.

A compatibility `Assume.that(...)` facade may delegate to the scoped mechanism if needed, but it must not retain global semantics.

---

# 16. Hypothesis Budgets and Accounting

Implement the specified independent counters and limits.

`Statistics` should distinguish at least:

```text
attemptedExamples
validExamples
discardedExamples
shrinkEvaluations
acceptedShrinks
verificationReplays
```

Rules:

```text
maxExamples
    counts valid generated examples

maxDiscards
    limits discarded attempts

maxAttempts
    bounds the total generation search

maxShrinkEvaluations
    bounds candidate evaluations

maxAcceptedShrinks
    bounds accepted improvements
```

Do not overload one counter to mean multiple concepts.

Explicit examples and persisted counterexamples must follow the budget semantics in the spec rather than accidentally consuming fresh-generation budgets.

---

# 17. Hypothesis Generation and Determinism

Preserve the choice-tape architecture.

Fresh generation must derive deterministic streams from stable semantic inputs, equivalent to:

```text
engine RNG/version
run seed
stable TestId
phase
example ordinal
lane ordinal where needed
```

It must not depend on:

```text
thread number
worker scheduling order
queue order
target restart count
machine clock
```

Parallelizing a test run must not change a property's generated sequence for the same semantic execution identity.

---

# 18. Hypothesis Replay and Persistence

Complete versioned replay tokens.

A replay token should identify enough semantic information to validate:

```text
token format version
engine version
RNG version
stable TestId
strategy fingerprint
phase/example identity
recorded choice tape
```

Replay must consume decisions, not serialize arbitrary generated runtime objects as the principal representation.

Reject:

- wrong TestId;
- incompatible strategy fingerprint;
- invalid choice domain;
- incomplete consumption where full consumption is required;
- unsupported token version.

Implement:

```text
archon test --replay <token>
```

through common test selection/routing.

Hypothesis owns replay semantics.

Archon owns CLI routing, persistence location, artifact resolution, and process orchestration.

---

# 19. Hypothesis Shrinking

Complete the structural shrinking model already partially implemented.

Retain structural regions/spans as first-class recorded information.

The intended pass family includes, where applicable:

```text
StructuralDeletion
BranchSimplification
NumericSimplification
BooleanSimplification
BytesSimplification
TextSimplification
CollectionSimplification
user-supplied shrink hints
```

Every accepted candidate must:

1. replay legally;
2. preserve compatible failure identity;
3. be strictly smaller by the defined complexity ordering.

Do not accept a shrink solely because it still throws “some error.”

Failure-origin compatibility matters.

After convergence, verify the minimal failing tape as specified.

---

# 20. Hypothesis Strategy Surface

Complete the typed strategy API around the existing implementation.

Current useful implementations already include forms corresponding to:

```text
IntStrategy
BoolStrategy
IndexStrategy
BytesStrategy
TextStrategy
JustStrategy
SampledFromStrategy

MapStrategy
FlatMapStrategy
FilterStrategy
OptionalStrategy
OneOfStrategy

Product2Strategy
Product3Strategy
ListStrategy
SetStrategy
DictionaryStrategy
MutSetStrategy
MutMapStrategy

Tuple2Strategy
Tuple3Strategy
Record2Strategy
Record3Strategy
PackStrategy

RecursiveStrategy
```

Ensure the public API provides ergonomic factories/combinators so ordinary users do not have to name every implementation class.

Prefer source ergonomics equivalent to:

```text
integers(...)
booleans()
lists(of: ...)
oneOf(...)
optional(...)
sampledFrom(...)
recursive(...)
```

while keeping concrete implementation types available where useful.

Do not sacrifice return-type precision for a more fluent syntax.

---

# 21. Hypothesis Stateful Testing and Classification

“Complete Hypothesis” includes the currently specified later-stage surfaces, not only generation of primitive properties.

Implement the scoped functionality described by:

```text
docs/spec/next/testing/hypothesis/classification.md
docs/spec/next/testing/hypothesis/stateful.md
```

Stateful testing should preserve a typed relationship among:

```text
Model
Action
System
```

Generated action sequences must remain:

```text
replayable
shrinkable
deterministic
failure-origin aware
```

Do not build a separate stateful-test runner outside the common property engine.

---

# 22. Hypothesis Common Testing Integration

A property must appear to Archon as one common static test descriptor with:

```text
kind = property
stable TestId
common policy
source identity
target identity
```

Internal examples are normally property-engine progress under that test instance, not thousands of separate common tests.

Emit structured property progress/details through the common event model where specified.

A property result must adapt cleanly into common outcomes without losing property-specific detail such as:

```text
counterexample
replay token
statistics
shrink history/summary
failure origin
generation health diagnostics
```

Continue using/evolving:

```text
packages/hypothesis/src/integration/outcome.telos
```

rather than creating an unrelated reporting stack.

---

# 23. Workstream J — Migrate Telos Package Test Layouts

The package-level migration is part of the acceptance criteria.

## 23.1 General rule

Replace layouts such as:

```text
tests/runtime/src/...
```

and:

```text
tests/src/...
```

with the normal test world:

```text
tests/...
```

Do not create another `Archon.toml` inside `tests`.

The root package remains the owner.

Use inferred test roots.

Remove redundant authored:

```toml
[tests]
namespace = "<package>_tests"
path = "tests"
```

when it only restates the default.

Remove conventional explicit:

```toml
[[test]]
...
```

once the same target is inferred correctly.

Keep explicit entries only where they have a real non-conventional reason.

---

## 23.2 Important helper rule

Under automatic discovery:

```text
tests/support.telos
```

is itself a target.

Therefore non-target helpers must instead live in:

```text
tests/support/helpers.telos
```

with no:

```text
tests/support/.telos
```

or beneath one specific grouped target:

```text
tests/http/.telos
tests/http/support.telos
```

Audit every package for accidental helper targets.

---

## 23.3 Remove central static runners

Old layouts frequently contain:

```telos
let harness = Harness()
harness.register(Foo.suite)
harness.register(Bar.suite)
harness.run
```

Do not merely relocate that file to `tests/main.telos`.

Where the cases are static, migrate them to `@test` declarations and let compiler registration create the catalog.

Delete the central runner when it no longer represents genuine dynamic behavior.

---

# 24. Required Package Migration Census

A repository-tree census currently shows legacy nested runtime layouts in at least:

```text
packages/attributes/tests/runtime/src
packages/cli/tests/runtime/src
packages/hypothesis/tests/runtime/src
packages/measure/tests/runtime/src
packages/slotmap/tests/runtime/src
packages/telogue/tests/runtime/src
packages/testkit/tests/runtime/src
packages/toml/tests/runtime/src
```

and `tests/src` layouts in at least:

```text
packages/http/tests/src
packages/nanoid/tests/src
packages/semver/tests/src
packages/snowflake/tests/src
packages/uuid/tests/src
packages/weave/tests/src
```

Do a fresh repository-wide census before migrating.

The requirement is broader than only the five package-health targets: move **ordinary Telos package testing** to the new `tests/` target-discovery model.

Do not mechanically migrate a deliberately specialized/non-conventional test target. For every explicit target retained, be able to state why inference is insufficient.

---

# 25. Package-Specific Migration and Completion

## 25.1 `slotmap`

Current manifest includes:

```toml
[tests]
namespace = "slotmap_tests"
path = "tests/runtime/src"

[[test]]
name = "runtime"
entry = "slotmap_tests.main"
```

Current runner:

```text
packages/slotmap/tests/runtime/src/main.telos
```

registers `basic_test` and `dense_test` suites manually.

### Required end state

- no `tests/runtime/src`;
- no conventional `runtime` wrapper target;
- static cases use `@test`;
- use direct inferred roots such as separate `basic`/`dense` roots or one deliberately grouped target;
- helper assertions are non-root helper modules;
- remove redundant test manifest declarations;
- preserve `testkit` as dev dependency where the source API requires it;
- preserve the package's binary and `self_key` example;
- compile, build, execute binary/example where applicable, and run all tests.

Keep coverage for:

```text
typed key domains
insert/remove
stale key invalidation
generation reuse
clear invalidation
retain
iteration
insertWithKey
DenseSlotMap relocation/stable-key behavior
```

---

## 25.2 `state`

Current tests already live directly under:

```text
packages/state/tests/
```

but the manifest still explicitly declares targets:

```text
cells
access-cache
observation
coordination
model-resources
disposal
```

and the filesystem currently contains pairs such as:

```text
cells.telos
cells_test.telos
```

plus a top-level:

```text
support.telos
```

Under automatic inference, the latter two categories can accidentally become targets.

### Required end state

Restructure the test tree deliberately so exactly the intended targets are roots.

For example, use grouped roots where they improve helper organization:

```text
tests/
  cells/.telos
  cells/cases.telos

  access-cache/.telos
  access-cache/cases.telos

  observation/.telos
  ...

  support/assertions.telos
```

with no `support/.telos` if support is not a target.

Alternatively use single-file target roots where the entire target naturally fits in one file.

Remove wrapper files whose only job is:

```text
import suite
Test.run(suite)
```

Migrate static suite cases to `@test`.

Audit the package's large compatibility facade in:

```text
packages/state/src/.telos
```

which currently exposes both organized subpackages and numerous compatibility modules. Do not introduce more duplicate APIs. Repair actual compilation/API inconsistencies, preserve intended compatibility exports, and add tests around the canonical public surface.

---

## 25.3 `numerics`

Current `packages/numerics` has no test tree.

Create meaningful tests under the new automatic target model.

Cover at minimum representative functionality from:

```text
special
statistics
probability
```

including:

- special-function identities/boundaries;
- invalid-domain errors;
- descriptive statistics;
- variance/covariance/correlation;
- mergeable/running moments where exposed;
- probability normalization;
- distribution support;
- PMF/PDF/CDF/tail behavior;
- quantiles/inverses where implemented;
- deterministic explicit-RNG sampling;
- likelihood helpers;
- Bayes/Monte Carlo surfaces that are part of the active public API.

Use Hypothesis properties where they are semantically valuable once Hypothesis is functioning, for example:

```text
probabilities stay in [0, 1]
CDF monotonicity
inverse/CDF round trips within numeric tolerance
normalization sums to one
variance non-negativity
```

Do not use unseeded randomness or tests that become scheduling/flakiness hazards.

`numerics` is a library package; “run” acceptance means executable test/example consumers where there is no standalone binary.

---

## 25.4 `uuid`

Current manifest points testing at:

```text
tests/src
```

with one manual `runtime` entry.

Current runner manually registers:

```text
representation
sha1
generation
typed
```

suites.

### Required end state

- flatten/migrate to the normal `tests/` world;
- remove `tests/src`;
- remove central static runner;
- migrate known cases to `@test`;
- infer targets conventionally;
- remove redundant `[tests]`/`[[test]]`.

Preserve/add coverage for:

```text
canonical parsing/formatting
byte round trips
UUID variant/version bits
RFC UUIDv5 vectors
UUIDv4
UUIDv7
timestamp extraction
monotonic UUIDv7 generator
typed/tagged UUIDs
SHA-1 name-based generation
error cases
```

Avoid wall-clock tolerance as the only proof of correctness when deterministic construction/injection can test the same logic more robustly.

---

## 25.5 `parse`

Current package uses:

```toml
[tests]
namespace = "parse_tests"

[[test]]
name = "runtime"
entry = "parse_tests.main"
```

and:

```text
packages/parse/tests/main.telos
```

manually registers many suites from:

```text
core/
expr/
clients/
```

The current tree already has useful grouped directories.

### Required end state

Prefer deliberate inferred target groups, likely based around coherent groups such as:

```text
core
expr
clients
```

if that granularity remains useful.

Remove the central `main.telos` static runner.

Ensure helper modules such as:

```text
support
source-factory
mini-toml helper code
```

do not accidentally become targets.

Be especially careful with `.telos` files currently present in:

```text
tests/core/.telos
tests/expr/.telos
tests/clients/.telos
tests/support/.telos
```

A `.telos` root means something under the new target topology. `support/.telos` should not remain if `support` is not intentionally executable.

Run the complete parser tests, including cases historically affected by artifact/conformance dispatch. If a shared compiler/runtime issue reappears, fix its root cause instead of skipping the parser case.

---

# 26. `hypothesis` Test-Tree Migration

Current layout:

```text
packages/hypothesis/tests/runtime/src/
```

contains natural groups:

```text
choices
core
engine
integration
property
strategies
support
main.telos
```

This maps well onto the new grouped target convention.

A likely final shape is:

```text
tests/
  choices/.telos
  choices/...

  core/.telos
  core/...

  engine/.telos
  engine/...

  integration/.telos
  integration/...

  property/.telos
  property/...

  strategies/.telos
  strategies/...

  support/...
```

with **no** `support/.telos` unless support is intentionally a target, and no central `main.telos` harness.

Convert static suites to `@test`.

Add new tests for the completed property-facing API rather than testing only low-level engine internals.

---

# 27. `testkit` Must Dogfood the New Model

`packages/testkit` itself currently has:

```text
packages/testkit/tests/runtime/src/
```

with grouped tests for:

```text
assertions
context
events
legacy
origin
outcome
registration
support
```

Migrate `testkit` as part of the infrastructure work.

Keep an explicitly named legacy/dynamic target or test cases where required to certify `Suite`/`Harness` compatibility, but use the new static path for the testing system's own ordinary tests.

This is an important acceptance condition: the new testing system should be able to test its own static registration/runtime infrastructure.

---

# 28. CLI Completion

Reconcile `archon test` with the desired workflow.

The target surface in the specification includes workflows such as:

```sh
archon test

archon test parser

archon test --lib
archon test --bin server
archon test --test public-api
archon test --tests

archon test --source
archon test --runtime

archon test --list

archon test --tag fast
archon test --kind property

archon test --failed

archon test --replay <token>
```

Implement according to the staged/current specifications rather than blindly adding flags without backend semantics.

Important:

```text
--test NAME
```

means target selection.

The positional filter is test selection.

Help text and diagnostics must make that difference obvious.

Unknown stable IDs and replay tokens that cannot resolve into the selected workspace must fail before guest execution.

---

# 29. Concurrency, Timeout, and Restart Semantics

Reuse and improve:

```text
archon/src/harness.rs
archon/src/supervise.rs
```

rather than replacing working supervision.

Ensure:

- every `TestStarted` has exactly one terminal outcome;
- timeout/crash attribution points at the exact `TestInstanceIdentity`;
- restarting a target reruns only unfinished/pending work;
- completed tests are not accidentally executed again;
- filtering occurs before test-scoped resource acquisition;
- deterministic test seeds do not change because a target restarted;
- cleanup failure does not erase the original body failure;
- parallel execution does not leak `TestContext` or Hypothesis assumption/generation state.

---

# 30. Required DOs

- **Do** investigate the latest branch before each architectural edit.
- **Do** search all call sites before replacing V1 catalog and reflection paths.
- **Do** use the generalized attribute registration protocol.
- **Do** preserve type evidence through property strategy generation.
- **Do** represent target identity structurally.
- **Do** keep stable TestId separate from artifact-local execution identity.
- **Do** make listing and filtering happen before runtime execution.
- **Do** generate private typed execution adapters.
- **Do** preserve `Suite` for genuine dynamic tests.
- **Do** use package migrations as end-to-end architecture discriminators.
- **Do** add negative tests for illegal topology, invalid attributes, stale plans, and malformed replay.
- **Do** fix shared compiler/runtime defects when a valid typed Hypothesis or package use case exposes them.
- **Do** update implementation/migration documentation when compatibility bridges are retired or capability stages advance.

---

# 31. Required DON'Ts

- **Do not** make Archon recursively scan every `.telos` file as a target.
- **Do not** treat every module as an executable.
- **Do not** make `@test` create module reachability.
- **Do not** add another testing-specific annotation pipeline.
- **Do not** identify `@property` by attribute-name strings in the compiler.
- **Do not** keep runtime reflection as the authority for static tests.
- **Do not** send only deselected display names as the final execution protocol.
- **Do not** derive stable TestId from artifact digest.
- **Do not** use display names as semantic identity.
- **Do not** hide a typed generic-dispatch defect by converting Hypothesis to dynamic typing.
- **Do not** use process-global mutable state for `assume`.
- **Do not** add central runner files merely to satisfy old target semantics.
- **Do not** accidentally create `support` integration targets.
- **Do not** disable or skip package tests to obtain a green run.
- **Do not** rewrite functioning generation/shrinking machinery unnecessarily.
- **Do not** turn the source-fixture lane into runtime targets.
- **Do not** let V1 compatibility constraints dictate the V2 architecture.

---

# 32. Recommended Implementation Sequence

The sequence matters. Avoid migrating every package before the substrate can represent the desired topology.

## Phase 0 — Baseline and discriminators

Before implementation:

1. refresh `feat-attributes`;
2. build the relevant Rust crates/toolchain;
3. run current package checks/tests;
4. capture exact failures;
5. inventory every `packages/*/tests/runtime/src`, `tests/src`, `[tests]`, and `[[test]]`;
6. identify call sites of the V1 catalog and hard-coded `@test` prototype.

Do not treat historical failure reports as current evidence. Reproduce current behavior.

---

## Phase 1 — Effective tests world and target topology

Implement:

```text
effective_tests_world
automatic target inference
autotests opt-out
explicit/inferred merging
collision checking
tests/source reservation
structured TestTargetIdentity
```

Add focused `telos-modules` tests before changing package manifests.

Certify at least:

```text
no [tests] + tests/foo.telos → inferred foo target
tests/foo/.telos → inferred foo target
nested helper → no target
top-level helper.telos → target
tests/source → not runtime target
explicit + inferred same identity → error
autotests=false → explicit remains, inference suppressed
derived namespace collision → deterministic error
```

---

## Phase 2 — Archon consumes topology

Update:

```text
archon/src/target.rs
archon/src/build.rs
archon/src/cli.rs
workspace scheduling paths as required
```

Remove assumptions that runtime tests exist only in `manifest.tests`.

Make inferred targets build through the same target/build authority as explicit targets.

Use one selected target abstraction downstream.

---

## Phase 3 — RegistrationDerive testing registration

Move ordinary `@test` onto generalized attribute registration.

Implement policy contributions.

Support module-function tests.

Start replacing the hard-coded semantic prototype, but retain compatibility only where needed while the catalog still consumes V1.

---

## Phase 4 — Catalog V2 + stable identities + private entries

Implement:

```text
stable TestId
structured descriptors
policy metadata
test kind
source identity
private TestEntry table
generated ordinary-test adapters
versioned artifact encoding
validation
stale-entry rejection
```

Keep V1 reader/writer compatibility only where still needed.

---

## Phase 5 — Workspace catalog and direct execution plan

Build the common:

```text
WorkspaceTestCatalog
→ TestPlan
→ DirectEntriesV2 request
```

Merge source and runtime descriptor planning.

Move static `--list`, filter, IDs, tags/kinds to this layer.

---

## Phase 6 — `testkit` direct-entry execution

Add the direct static executor using `TestContext`.

Keep the legacy `Harness` lane separately.

Once parity is proven, stop reflection-scanning static V2 tests.

---

## Phase 7 — Canary package migration

Migrate one small package first—`slotmap` is a good discriminator.

Use it to prove:

```text
default tests world
inferred root
attribute registration
static listing
pre-run filtering
direct entry invocation
structured outcome
```

Do not migrate the entire repository until this vertical path is sound.

---

## Phase 8 — Complete Hypothesis integration and API

Implement:

```text
@property
@propertyOptions
@example
@strategy
Arbitrary
derived Arbitrary
scoped assume
settings/budgets
replay/persistence
property adapter
property event integration
remaining strategy/shrinking work
classification/stateful support
```

Add minimal compiler regressions for every shared type/dispatch bug repaired during this phase.

---

## Phase 9 — Remaining package migrations and repairs

Migrate:

```text
state
uuid
parse
hypothesis
testkit
numerics
```

then complete the repository-wide ordinary package test-layout migration.

For each package:

```text
check
build
static list
run tests
run executable/example where relevant
```

Fix package implementation bugs revealed by the stronger test coverage.

---

## Phase 10 — Retire compatibility bridges

Only after parity is proven, remove or isolate obsolete static authority paths such as:

```text
hard-coded @test marker recognition
V1-only package-digest TestId assumptions
static Behavior.methods discovery
ARCHON_TEST_DESELECT static planning
runtime static list
central static Harness runners
```

Keep explicitly documented dynamic/legacy APIs where they remain part of the product.

---

# 33. Verification Requirements

Use `docs/implementation-spec/architecture-history/testing/verification.md` as the master certification matrix.

At minimum, add or retain coverage for all of the following.

## Topology

```text
default [tests] derivation
derived-world validation
autotests=false
file integration roots
directory integration roots
nested helper exclusion
tests/source exclusion
explicit/inferred collisions
unit-vs-integration visibility distinction
```

## Registration

```text
reachable @test requires no manifest edit
unreachable @test does not become target
module function @test
instance method @test
invalid arity
invalid result
duplicate primary kind
orphan policy
duplicate singleton policy
tag folding
```

## Catalog and identity

```text
static enumeration executes no program
stable TestId survives unrelated rebuild
artifact-local entry mismatch rejected
stale plan rejected
unknown TestId rejected
descriptor does not expose invocation capability
```

## Planning/execution

```text
--test selects target
positional filter selects tests
deselected test has no setup
selected test executes once
started test gets one terminal outcome
timeout attribution
crash attribution
restart only pending work
```

## Source tests

```text
source fixture is discoverable without runtime target
source fixture is planned before artifact execution
source + runtime share workspace catalog/plan semantics
```

## Legacy compatibility

```text
dynamic Suite still runs
legacy bridge cannot double-run a static DirectEntriesV2 test
explicit [[test]] remains supported
```

## Hypothesis

```text
deterministic generation
scripted replay
replay domain rejection
full-consumption validation
assumption discard
discard budgets
valid-example budgets
structural spans
strictly decreasing shrink complexity
same-failure shrink rule
final verification replays
strategy fingerprint mismatch
stable replay routing by TestId
parallel properties do not leak state
@property static registration
@property pre-run filtering
@example typing
Arbitrary default generation
derived Arbitrary
strategy override
stateful action replay/shrink
```

---

# 34. Package Acceptance Matrix

Before calling the work complete, explicitly record the result of each package.

| Package | Check/build | Runtime tests | Static `--list` | Binary/example execution | New topology |
|---|---:|---:|---:|---:|---:|
| `slotmap` | required | required | required | bin + relevant example | required |
| `state` | required | required | required | where executable surface exists | required |
| `numerics` | required | required | required | test/example consumer | required |
| `uuid` | required | required | required | `uuid` binary | required |
| `parse` | required | required | required | `parse` binary | required |
| `hypothesis` | required | required | required | relevant package binary + property E2E | required |
| `testkit` | required | required | required | dynamic compatibility tests | required |

Do not describe a package as “working” merely because its library compiles.

---

# 35. Suggested Verification Commands

Adapt exact commands to the repository's current toolchain bootstrap, but cover the equivalent of:

```sh
cargo check -p telos-modules
cargo check -p telos-semantic
cargo check -p telos-compiler-artifact
cargo check -p telos-core
cargo check -p archon
```

and focused Rust tests for affected crates.

Build the current Archon/toolchain as required, then verify packages using repository/workspace mode, for example:

```sh
target/debug/archon check -p slotmap
target/debug/archon test -p slotmap
target/debug/archon test -p slotmap --list

target/debug/archon check -p state
target/debug/archon test -p state

target/debug/archon check -p numerics
target/debug/archon test -p numerics

target/debug/archon check -p uuid
target/debug/archon test -p uuid

target/debug/archon check -p parse
target/debug/archon test -p parse

target/debug/archon check -p hypothesis
target/debug/archon test -p hypothesis

target/debug/archon test -p testkit
```

Also run executable targets for packages that intentionally define binaries, using the current Archon syntax.

After Hypothesis replay support exists, include a known failing property/replay discriminator equivalent to:

```sh
archon test -p hypothesis --kind property
archon test ... --replay <known-token>
```

Do not rely only on one giant workspace run. Run focused discriminators so failures have clear ownership.

---

# 36. Failure-Handling Guidance

When a package exposes a compiler/runtime failure:

1. reduce it to the smallest valid Telos reproducer;
2. determine whether the failure is package misuse or toolchain defect;
3. compare with the semantic/type-system specification;
4. fix the owning abstraction;
5. add the focused compiler/runtime regression;
6. restore the original package test.

Examples of unacceptable workarounds:

```text
replace generic strategy with Any
skip the test
remove the conformance
convert static test into manual reflection
duplicate the implementation in the package
catch an internal compiler error and report pass
```

A package like Hypothesis is intentionally a stress test of Telos's type system. Valid generic code revealing a real generic-dispatch bug is a compiler/runtime requirement, not a reason to weaken Hypothesis.

---

# 37. File/Surface Checklist

Expect the implementation to touch or closely inspect at least the following.

## Package/module topology

```text
telos-modules/src/manifest.rs
telos-modules/src/source.rs
telos-modules/src/lib.rs
<new focused test-topology module if appropriate>

telos-modules/tests/...
```

## Compiler/semantic registration

```text
packages/universe/src/attribute.telos

telos-semantic/src/testing_attribute.rs
telos-semantic/src/attribute_analysis.rs
telos-semantic/src/attribute_staging.rs
telos-semantic/src/attribute_publication.rs

telos-core/src/compiler/attribute_plan.rs
telos-core/src/compiler/attribute_elaboration.rs

call sites of collect_test_targets(...)
```

## Artifact/catalog

```text
telos-compiler-artifact/src/test_catalog.rs
related section/codec/validation code as required
call sites of TestCatalogSectionV1::from_targets(...)
```

## Archon

```text
archon/src/target.rs
archon/src/build.rs
archon/src/cli.rs
archon/src/test_plan.rs
archon/src/harness.rs
archon/src/supervise.rs
archon/src/source_test.rs
workspace scheduler/build integration as required
```

## testkit

```text
packages/testkit/src/.telos
packages/testkit/src/registration.telos
packages/testkit/src/context.telos
packages/testkit/src/identity.telos
packages/testkit/src/harness.telos
packages/testkit/src/suite.telos
packages/testkit/src/assertion.telos
packages/testkit/src/assertions.telos
packages/testkit/src/event.telos
packages/testkit/src/event-stream.telos
packages/testkit/src/outcome.telos
packages/testkit/src/wire.telos
packages/testkit/tests/...
```

## Hypothesis

```text
packages/hypothesis/Archon.toml
packages/hypothesis/src/.telos

packages/hypothesis/src/core/
packages/hypothesis/src/choices/
packages/hypothesis/src/strategies/
packages/hypothesis/src/property/
packages/hypothesis/src/engine/
packages/hypothesis/src/integration/

packages/hypothesis/tests/...
packages/hypothesis/docs/...
```

## Package migrations

```text
packages/slotmap/Archon.toml
packages/slotmap/tests/...

packages/state/Archon.toml
packages/state/tests/...

packages/numerics/Archon.toml
packages/numerics/tests/...

packages/uuid/Archon.toml
packages/uuid/tests/...

packages/parse/Archon.toml
packages/parse/tests/...
```

plus every other conventional package test tree discovered by the repository-wide migration census.

---

# 38. Completion Definition

This assignment is not complete until all of the following are true.

### Testing topology

- A conventional package can add `tests/foo.telos` and obtain a `foo` integration target without manifest edits.
- A grouped `tests/foo/.telos` target works.
- Nested helpers do not become targets.
- `tests/source` does not become a runtime target.
- `[tests]` is optional for the default layout.
- explicit `[[test]]` remains supported.

### Registration

- ordinary `@test` is registered through the generalized attribute-registration machinery;
- module functions can be tests;
- malformed test declarations fail statically;
- policy contributions are typed and folded statically;
- the hard-coded marker bridge is no longer the normal authority.

### Catalog/planning

- stable TestId is artifact-independent;
- private TestEntry is artifact-bound;
- listing is pre-runtime;
- filtering is pre-runtime;
- unknown/stale identity fails closed;
- source and runtime tests participate in common planning.

### Runtime

- selected static tests run directly from planned entries;
- runtime reflection is not the normal static discovery path;
- test context is isolated;
- timeout/crash/restart attribution remains correct;
- dynamic Suite/Harness still works.

### Hypothesis

- `@property` works as a static primary test kind;
- parameter generation is typed;
- `Arbitrary` works;
- derived `Arbitrary` works for supported structures;
- explicit examples work;
- property settings work;
- assumptions are scoped;
- generation is deterministic;
- replay is versioned and validated;
- shrinking is structurally valid and strictly progressive;
- property failures report usable counterexample/replay information;
- stateful/classification surfaces required by the current specification are implemented;
- no process-global property state remains.

### Packages

The following all compile and execute their intended test surfaces successfully:

```text
slotmap
state
numerics
uuid
parse
hypothesis
testkit
```

and the ordinary Telos package test layouts have been migrated away from redundant nested `tests/runtime/src` / `tests/src` projects.

---

# 39. Final Handoff Expected From the Implementer

When implementation is complete, provide a concise but evidence-based handoff containing:

1. commits produced;
2. major architectural changes;
3. new/changed public testing APIs;
4. new/changed Hypothesis APIs;
5. package test-tree migrations;
6. compatibility bridges retained and exactly why;
7. compatibility bridges removed;
8. exact verification commands run;
9. per-package results;
10. any remaining blockers with minimal reproducers.

Do not report “complete” while leaving a known failing package, disabled test, reflection-only static path, package-digest TestId dependency, or global Hypothesis assumption state hidden behind compatibility language.

The desired result is a coherent testing subsystem that uses Telos's own module system, static type system, generalized attributes, compiler artifacts, and runtime protocol—not a collection of special cases that happen to make the current package corpus pass.