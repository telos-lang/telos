# ATTR001.C1.P7 — Luna Patch-Grade Implementation Plan

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

## Attribute Artifact Authority, Reflection Provenance, Incremental Equivalence, and Release Certification

**Repository:** `telos-lang/telos`  
**Branch:** `feat-attributes`  
**Pinned remote HEAD:** `89b6f5b57f9447ce8c1359cfb3fb163d2c360bba`  
**Baseline:** `next @ bab5e3a7c3fd2a729b7c44a82541f0c671ec15de`  
**Branch relation:** `190 ahead / 0 behind`  
**Program:** `ATTR001`  
**Cycle:** `C1`  
**Plan:** `P7`  
**Status:** `READY FOR IMPLEMENTATION`

---

# 1. Goal Description

ATTR001 is no longer blocked on broad attribute-system architecture. The branch already contains the major semantic, runtime, artifact, validation, relocation, representation, reflection, and query-import machinery required by the program. P7 is now a closure and certification plan.

The remaining implementation work is concentrated in five areas:

1. **Exact runtime reflection provenance**, especially `MethodDescriptor.attributeApplications`.
2. **Canonical semantic fingerprinting**, especially `DeclarationSurface` products that include effective routes.
3. **True incremental equivalence**, where Path B proves reuse/invalidation in one revisioned semantic session rather than performing a second fresh analysis.
4. **True source-free semantic artifact compilation**, where Path C compiles a consumer after the provider source has physically been removed.
5. **Release certification**, including hostile artifact validation, deterministic bytes, no-scan fast-path proof, broader A/B/C/D feature equivalence, and workspace-wide verification.

The implementation must not introduce a parallel attribute architecture. It must finish the current one by making the same semantic identities and publication products authoritative across:

```text
source analysis
    ↓
incremental semantic revisions
    ↓
semantic artifact projection
    ↓
artifact query import
    ↓
executable attribute recipes
    ↓
runtime materialization
    ↓
reflection
```

The final acceptance oracle is:

```text
source AttributePublication
=
incrementally reused AttributePublication
=
artifact-imported AttributePublication
```

and:

```text
source-generated pending runtime recipe
=
artifact-relocated pending runtime recipe
```

and behaviorally:

```text
A clean source
=
B true incremental
=
C source-free semantic artifact compilation
=
D source-free executable artifact execution
```

---

# 2. Architectural Invariants

The following rules are frozen for this plan.

1. `AttributePublicationProduct` remains the canonical semantic authority.
2. Existing attribute applications are reconstructed from persisted semantic publications and pending executable recipes, never by replaying static hooks.
3. Artifacts persist semantic facts and portable recipes, not live VM consequences.
4. `Ready` runtime chains, `StorageCell`, continuation state, heap handles, physical object references, and runtime activation tokens must never enter the wire format.
5. Hidden layout artifacts persist logical slot identity and reservation ordinal, never physical field offsets.
6. `S` and `Site` for declaration mediation are compiler-owned. Runtime dispatch selects only the final `Arm`.
7. Runtime reflection is descriptive. It must not expose or manufacture execution authority.
8. Passive retained attribute metadata must not alter structural type/surface/callable identity unless explicitly defined by the semantic model.
9. Physical representation `P` remains hidden behind logical type `T`.
10. All artifact validation must happen before VM mutation.
11. `ExecutableImageCapture::finish()` remains fail-closed when executable attributes were produced but the caller failed to transport them.
12. Artifact materialization must reuse the existing pending attribute lowerings and runtime installers rather than introducing a second execution system.
13. Missing provenance must fail closed rather than returning fabricated or incomplete reflection data.
14. Current V14 executable encoding remains immutable; V15 is the version that carries exact proven send contracts.
15. Resource limits remain semantically meaningful; they must not be raised to conceal codec or schema errors.
16. Undecorated sends must perform no attribute runtime work.

---

# 3. Current Repository State

The major implementation surfaces are already present.

| Surface | Current state |
|---|---|
| Canonical `AttributePublicationProduct` | Implemented |
| Privileged staging | Implemented |
| Implementation transforms/providers | Implemented |
| Dynamic mediation | Implemented |
| Forwarding | Implemented |
| Hidden `LayoutSlot` state | Implemented |
| Registration | Implemented |
| Physical `StorageRepresentation` | Implemented |
| Semantic `ATTRIBUTES` section | Implemented |
| Executable `ATTRIBUTES` section | Implemented |
| `.telosc` merge/admission | Implemented |
| Executable recipe validation | Implemented |
| Executable materialization | Implemented |
| Imported `AttributePublication` query products | Implemented |
| Runtime chain/slot caching | Implemented |
| Reflection metadata/provenance | One active correctness defect |
| Incremental equivalence | Current test does not prove genuine reuse |
| Source-free downstream compilation | Production path exists; test is weaker than required |
| Hostile artifact certification | Partial |
| Determinism certification | Partial |
| Undecorated fast-path proof | Missing |
| Full workspace certification | Pending |

The implementation should therefore be treated as **P7 closure**, not a redesign.

---

# 4. Execution Order

Implement in this dependency order:

```text
Phase 0  — Pin baseline and preserve fail-closed guards
Phase 1  — Fix exact MethodDescriptor reflection provenance
Phase 2  — Canonicalize DeclarationSurface fingerprints
Phase 3  — Audit Ready DeclarationSurface publication ordering
Phase 4  — Implement genuine incremental Path B
Phase 5  — Make semantic-artifact Path C explicitly source-free
Phase 6  — Prove production AttributePublication query round-trip
Phase 7  — Freeze ATTRIBUTES embedded semantic evidence ABI
Phase 8  — Expand hostile artifact validation
Phase 9  — Prove undecorated fast path
Phase 10 — Add fresh-process determinism
Phase 11 — Expand A=B=C=D feature matrix
Phase 12 — Run full workspace certification and close P7 docs
```

Do not jump directly from wire DTOs to broad workspace testing. The reflection and fingerprint identity defects must be fixed first because later tests rely on them.

---

# 5. Phase 0 — Baseline and Guard Preservation

## [VERIFY] Repository baseline

Confirm implementation begins from:

```text
feat-attributes @ 89b6f5b57f9447ce8c1359cfb3fb163d2c360bba
next            @ bab5e3a7c3fd2a729b7c44a82541f0c671ec15de
```

If remote `feat-attributes` advances before implementation begins, re-pin all source references before editing.

## Requirements

Preserve these existing guards:

- `ExecutableImageCapture::finish()` must reject discarded executable attribute sections.
- `ValidatedExecutableImage::with_attributes(...)` must remain the gate attaching executable attributes to validated authority.
- `load_package_telosc_from_bytes(...)` must continue validating package executable attributes against semantic publications.
- Attribute materialization must remain source-free.
- V14/V15 executable schema compatibility behavior must not regress.

## Verification

Run the existing executable schema compatibility tests before touching P7 closure code:

```bash
RUSTFLAGS='' cargo test -p telos-compiler-artifact \
  --test executable_image_codec_test executable_schema_
```

and:

```bash
RUSTFLAGS='' RUSTC_WRAPPER='' cargo check -p telos-core --lib
git diff --check
```

---

# 6. Phase 1 — Exact `MethodDescriptor` Attribute Provenance

## Issue

The current focused failure is:

```text
missing authoritative attribute reflection provenance
for attribute-bearing target
```

during:

```telos
m.descriptor.attributeApplications
```

The fail-closed error itself is correct. The bug is in provenance lookup.

### Existing exact path

`DynamicMethod.attributeApplications` has exact runtime method identity:

```text
ObjRef
  → typing_registry.method_semantics
  → stable callable identity
  → exact owner/selector/side/local identity
  → CallableId
  → DeclarationReflectionLoweringSpec.callable_applications[CallableId]
```

### Existing weak path

`MethodDescriptor.attributeApplications` currently reconstructs provenance from only:

```text
holder + selector
```

and then searches callable application metadata by selector text/property fallback.

That is insufficient because one logical method arm may additionally depend on:

- dispatch side,
- generated/local callable identity,
- overload/route-arm identity,
- inherited alias identity,
- generic arm identity,
- rest-backed arm identity,
- provider/proxy-generated arm identity.

The correct rule is:

> One `MethodDescriptor` denotes one exact logical arm. Attribute provenance must be keyed to that exact arm.

---

## [MODIFY] `telos-core/src/primitive/route_reflection.rs`

### Required changes

1. Temporarily instrument `resolve_method_descriptor_reflection_apps(...)` to identify the exact current failure point:
   - selector extraction,
   - holder variant,
   - `Applied` head extraction,
   - declaration relocation,
   - module registry resolution,
   - `DeclarationId` construction,
   - `declaration_reflections` lookup,
   - callable candidate set,
   - storage member fallback.

2. Remove the temporary instrumentation in the same implementation slice.

3. Introduce a single exact logical-arm provenance resolver, conceptually:

```rust
fn resolve_method_descriptor_provenance(
    vm: &VM,
    descriptor: Value,
) -> Result<
    Option<Box<[AttributeApplicationReflectionLoweringSpec]>>,
    RuntimeError,
>
```

4. Reuse the same semantic identity conversion used by `method_callable_reflection_apps(...)`.

5. Prefer exact `CallableId` or stable callable identity over selector matching.

6. If public `MethodDescriptor` fields cannot reconstruct an unambiguous callable identity, attach or cache a **non-executable semantic provenance key** when the descriptor is constructed.

### The provenance key may be

```text
CallableId
StableCallableRef
a dedicated logical-arm reflection key
```

### It must not be

```text
ObjRef-only identity
selector text
holder + selector alone
a live Method capability exposed to user code
```

---

## [MODIFY IF REQUIRED] `telos-core/src/modules/reflection_cache.rs`

The current cache contains:

```rust
method_descriptors: HashMap<ObjRef, Value>,
attribute_stages: HashMap<AttributeStageKind, Value>,
attribute_effects: HashMap<AttributeEffectKind, Value>,
```

If descriptor provenance is retained here:

### DO

- key it using a semantic identity or a descriptor lifetime that cannot alias after GC;
- ensure guest `Value`s are rooted deliberately;
- prevent unbounded retention of transient descriptors;
- ensure recycled `ObjRef`s cannot resolve to stale provenance.

### DON'T

- add a permanent `HashMap<ObjRef, ObjRef>` from transient descriptors to methods without sweep semantics;
- expose a hidden live Method object to Telos reflection;
- use selector strings as exact identity;
- weaken fail-closed behavior.

---

## [MODIFY ONLY IF USEFUL] `telos-core/src/modules/semantic_lowering.rs`

Keep this as the canonical reflection provenance map:

```rust
pub struct DeclarationReflectionLoweringSpec {
    pub callable_applications:
        BTreeMap<
            CallableId,
            Box<[AttributeApplicationReflectionLoweringSpec]>
        >,
    ...
}
```

Do not replace it with selector-indexed authority.

A helper index may be added only if it preserves one-to-one logical callable identity.

---

## Tests

### [MODIFY] `telos-core/tests/core/modules/attribute_artifact_equivalence.rs`

Make the existing storage-representation/reflection fixture pass first.

Add exact parity:

```text
DynamicMethod.attributeApplications
==
DynamicMethod.descriptor.attributeApplications
```

for the same arm.

Cover:

- instance method,
- class-side method,
- same selector across multiple logical arms,
- stored-property getter,
- inherited alias,
- generic method,
- rest-backed method,
- zero-attribute method,
- artifact-loaded method,
- missing authoritative provenance still fails closed.

### [MODIFY] `telos-core/src/primitive/route_reflection.rs` tests

Add unit coverage for exact method→reflection provenance resolution without requiring the full package artifact pipeline.

---

# 7. Phase 2 — Canonicalize `DeclarationSurface` Fingerprints

## Issue

The same semantic product currently has multiple fingerprint definitions.

### Query publication

`telos-semantic/src/db/query.rs` computes:

```rust
declaration_surface_with_generated_product_fingerprint(...)
```

and then:

```rust
with_effective_route_fingerprint(...)
```

### Canonical structural comparison

`canonical_image.rs::aggregate_structural_fingerprint(...)` also includes effective routes.

### Dependency fingerprint collection

`aggregate_dependency_fingerprints_with_scope(...)` currently does not include effective routes.

### Artifact query reconstruction

`query_product_import.rs::reconstruct_declaration_surface_evidence(...)` also omits effective routes.

Therefore:

```text
live query product fingerprint
≠ dependency-export fingerprint
≠ imported reconstruction fingerprint
```

whenever effective routes are non-empty.

This can stay hidden for ordinary single-route declarations because the effective-route contribution is empty.

---

## [MODIFY] `telos-semantic/src/db/fingerprint.rs`

Introduce one canonical completed fingerprint helper, e.g.:

```rust
pub(crate) fn declaration_surface_product_fingerprint(
    surface: &DeclarationSurface,
    generated_signature: impl FnMut(
        &CallableId
    ) -> Option<&CallableSemanticSignature>,
    effective_routes: &[Arc<EffectiveRouteSet>],
    store: &TypeStore,
) -> ProductFingerprint {
    let base =
        declaration_surface_with_generated_product_fingerprint(
            surface,
            generated_signature,
            store,
        );

    with_effective_route_fingerprint(
        base,
        effective_routes,
        store,
    )
}
```

The exact name is flexible. The invariant is not:

> one source of truth for the completed product fingerprint.

---

## [MODIFY] `telos-semantic/src/db/query.rs`

Replace duplicated two-step logic in:

```text
query_bootstrap_declaration_surface_with_routes(...)
query_declaration_surface(...)
```

with the canonical helper.

---

## [MODIFY] `telos-semantic/src/canonical_image.rs`

Use the same helper in:

```text
aggregate_structural_fingerprint(...)
aggregate_dependency_fingerprints_with_scope(...)
```

Prefer making `aggregate_dependency_fingerprints_with_scope(...)` delegate to a single per-product fingerprint implementation rather than duplicating each family.

This is important because the current defect is a product-identity drift bug caused by repeated fingerprint logic.

---

## [MODIFY] `telos-semantic/src/artifact/query_product_import.rs`

Update:

```rust
reconstruct_declaration_surface_evidence(...)
```

to reconstruct the same effective-route-aware fingerprint as live query publication.

If `ImportedDispatchAuthority` does not expose the necessary effective routes, extend it so the imported semantic artifact has enough authority to reproduce the current-main product identity.

### DON'T

Do not accept the artifact-provided product fingerprint without independently recomputing it.

The importer must prove that the wire product means the same thing as current-main semantics.

---

## Tests

Add semantic tests proving:

```text
effective route changes
→ DeclarationSurface fingerprint changes

generated/native callable signature changes
→ fingerprint changes

unrelated body edit
→ fingerprint unchanged

source fingerprint
=
frozen QueryImage fingerprint
=
imported reconstruction fingerprint
```

At least one fixture must have non-empty effective routes.

---

# 8. Phase 3 — Audit Ready `DeclarationSurface` Publication Ordering

## Issue

There is an inherent-impl path in `telos-semantic/src/session.rs` that publishes an effective surface using:

```rust
query_bootstrap_declaration_surface(...)
```

which supplies:

```text
effective routes = []
callable signatures = None
```

The caller is already working with an effective surface.

A Ready query product published with weaker information may become dependency authority before its final fingerprint is known.

---

## [MODIFY] `telos-semantic/src/session.rs`

### Preferred rule

Only publish the Ready `DeclarationSurface` product once these inputs are sufficiently complete:

```text
effective surface
effective routes
generated/native callable signatures
conditional members
```

Then use:

```rust
query_bootstrap_declaration_surface_with_routes(...)
```

with complete authority.

### DON'T

Do not publish a weak Ready product and rely on later replacement.

Ready products participate in dependency validation and may already be observed by `AttributePublication`.

---

## Tests

Add a fixture where an inherent-impl contribution changes the effective route set and assert:

- the final Ready product has the complete fingerprint;
- `AttributePublication` depends on that fingerprint;
- no weak intermediate product remains reusable after the route change.

---

# 9. Phase 4 — Implement Genuine Incremental Path B

## Current problem

The existing `run_incremental_path(...)` writes edited source and calls the analyzer again against an immutable image.

That is behaviorally useful but not a proof of incremental reuse.

It does not prove:

```text
revision N
    ↓
same SemanticDb
    ↓
source mutation
    ↓
revision N+1
    ↓
dependency revalidation
    ↓
AttributePublication reused or recomputed correctly
```

---

## Existing infrastructure

`SemanticWorkspaceSession` already exposes:

```rust
pub struct SemanticWorkspacePublication {
    pub snapshot: Arc<SemanticSnapshot>,
    pub invalidated: Arc<[QueryKey]>,
    pub recomputed: Arc<[QueryKey]>,
    pub stats: SemanticUpdateStats,
}
```

and tracks:

```text
query_products_recomputed
query_products_revalidated
semantic_dependents_recomputed
semantic_dependents_reused
```

`query_attribute_publication()` can return the same cached `Arc<AttributePublicationProduct>` when reuse succeeds.

---

## [MODIFY] `telos-core/src/modules/compile.rs`

Expose the already-existing borrowed-session path publicly or crate-publicly.

Recommended APIs:

```rust
pub fn analyze_entry_selection_with_borrowed_session(
    entry: EntrySelection,
    semantic_session: &mut SemanticWorkspaceSession,
) -> Result<AnalyzedProgram, ProgramCompileError>
```

and, if needed:

```rust
pub fn analyze_entry_selection_with_borrowed_session_and_mode(...)
```

This must delegate to the existing internal:

```rust
analyze_entry_selection_inner(..., Some(&mut session))
```

Do not create a new compiler pipeline.

---

## [MODIFY] `telos-core/tests/core/modules/attribute_artifact_equivalence.rs`

Replace the current Path B helper with a persistent-session harness.

### Required sequence

```text
Create one SemanticWorkspaceSession
        ↓
Analyze revision N
        ↓
capture target AttributePublication Arc + fingerprint
        ↓
compile / execute
        ↓
apply irrelevant edit
        ↓
analyze revision N+1 in SAME session
        ↓
publication must be reused
        ↓
compile / execute
        ↓
apply attribute-relevant edit
        ↓
analyze revision N+2 in SAME session
        ↓
publication must recompute
```

### Reuse oracle

For an irrelevant edit:

```rust
Arc::ptr_eq(publication_before, publication_after)
```

must be true where the product is expected to be reused.

Also assert equal product fingerprint.

### Recompute oracle

For an attribute-relevant edit:

```rust
!Arc::ptr_eq(...)
```

and changed fingerprint where semantics changed.

### Identity constraint

If repeated high-level `EntrySelection::Project` analysis causes project/module identities to be reallocated, move the test down to the retained module-session mutation API.

Do not weaken identity assertions merely to keep the convenient analyzer API.

---

## [MODIFY] `telos-semantic/src/session.rs` tests

Add semantic-level incremental tests:

### Irrelevant edit

Change only:

```text
comment
unrelated body
unrelated declaration
```

Assert target publication reuse.

### Attribute argument edit

Change:

```telos
@Attr(1)
```

to:

```telos
@Attr(2)
```

Assert recomputation.

### Surface dependency edit

Change something that affects:

```text
DeclarationSurface
HierarchyEdge
callable contract
class-wide target set
```

Assert correct invalidation.

---

# 10. Phase 5 — Make Path C Explicitly Source-Free

## Existing production path

`build_full_package_telosc(...)` already takes dependency artifacts:

```rust
dependencies: &[Vec<u8>]
```

and builds the root package over:

```text
admit_package_set(...)
→ StagedTeloscCompilerWire
→ compose_artifact_semantic_base_over_projects(...)
→ PackageCompilerImage::capture_from_base(...)
```

The dependency source is not supposed to be semantic authority.

Do not invent a separate artifact compiler.

---

## [MODIFY] `telos-core/tests/core/modules/attribute_artifact_equivalence.rs`

Change Path C ordering to:

```text
1. Build provider .telosc from provider source.
2. Verify provider artifact.
3. Physically remove provider source.
4. Build consumer .telosc from consumer source + provider artifact bytes.
5. Execute the newly built consumer.
6. Keep provider source absent throughout.
```

This proves:

```text
consumer source
+
provider semantic artifact
→
consumer compilation
```

### Path D

Then remove consumer source too and run:

```text
provider artifact
+
consumer artifact
```

with no source.

---

# 11. Phase 5B — Prove Provider Static Hooks Work Source-Free

Add a fixture where the consumer applies a provider-defined attribute to a new consumer-owned declaration.

Example shape:

```telos
from provider.lib import AddOffset

class ConsumerOwned {
  @AddOffset(5)
  value -> Int = 10
}
```

Required conditions:

```text
provider artifact already built
provider source physically deleted
consumer compilation starts afterward
```

The provider's exported static hook program must execute from artifact authority.

This proves new downstream staging without hook replay of an existing publication.

---

# 12. Phase 6 — Prove Production `AttributePublication` Query Round-Trip

The query import substrate already reconstructs `Kind::AttributePublication` and retains dependency edges.

What remains is production end-to-end proof.

## [MODIFY] `telos-core/tests/core/modules/attribute_artifact_equivalence.rs`

or create a dedicated package-artifact query-import test.

### Required test

1. Build an attributed provider `.telosc`.
2. Decode `QUERY_IMAGE`.
3. Locate `QueryKey::AttributePublication(owner)`.
4. Decode `ATTRIBUTES`.
5. Import the artifact into a source-free semantic base.
6. Recover `SemanticProduct::AttributePublication`.
7. Assert:

```text
wire query-root product fingerprint
=
imported product fingerprint
=
current-main AttributePublication product fingerprint
```

8. Assert dependency edges are preserved.
9. Start a downstream semantic session over the imported base.
10. Confirm the imported publication can be reused without source reconstruction.

This is the required bridge between semantic `ATTRIBUTES` authority and incremental QueryImage authority.

---

# 13. Phase 7 — Freeze the Embedded Semantic Evidence ABI

## Issue

`AttributeArtifactSectionV1` has:

```rust
ATTRIBUTE_SECTION_SCHEMA_V1
```

but embeds shared semantic evidence DTOs whose decoding is controlled by a semantic-world schema parameter.

The current decoder explicitly sets a historical semantic schema while the semantic-world format has continued evolving.

That is an ABI ownership ambiguity.

---

## [MODIFY] `telos-compiler-artifact/src/attribute.rs`

Introduce an explicit constant describing the semantic evidence representation frozen into `ATTRIBUTE_SECTION_SCHEMA_V1`.

Conceptual example:

```rust
const ATTRIBUTE_SHARED_SEMANTIC_EVIDENCE_SCHEMA_V1: u32 = ...;
```

Use it in the decoder rather than treating an old semantic-world schema constant as an implicit current schema.

Document this rule:

> Any incompatible change to a shared semantic evidence DTO embedded in `ATTRIBUTES` must preserve V1 decoding or bump the attribute section schema.

### DON'T

Do not fix future evidence misalignment by increasing vector/resource limits.

Wire misalignment must fail as schema incompatibility/corruption, not be hidden by looser limits.

---

## [MODIFY] `telos-compiler-artifact/tests/attribute_section_test.rs`

Add a rich V1 round-trip fixture containing:

- indexed conformance-head references,
- generic conformance keys,
- call evidence,
- type bindings,
- conformance slots,
- representation witnesses,
- mediator witnesses,
- forward recipes,
- reflection recipes.

Required tests:

```text
rich V1 round-trip
wrong section schema rejected
trailing bytes rejected
bounded allocation preserved
complex evidence does not trigger false vector-limit failures
project inventory stable
```

A golden V1 encoded fixture is desirable if practical.

---

# 14. Phase 8 — Expand Hostile Artifact Certification

Current hostile testing covers useful outer container failures, but P7 needs inner semantic/executable corruption tests.

## [MODIFY] `telos-core/tests/core/modules/attribute_artifact_equivalence.rs`

Create helpers that:

```text
decode valid AttributeArtifactSectionV1
mutate one invariant
re-encode
rebuild .telosc container
load through public package admission
assert rejection
```

### Required hostile families

| Family | Mutations |
|---|---|
| Semantic publication | duplicate owner, bad application identity, invalid source ordinal, bad fingerprint/digest |
| Hidden layout | duplicate ordinal, gap, absent application, owner mismatch |
| Method chains | duplicate method constant, wrong callable target, malformed provider body |
| Call evidence | invalid type binding, bad conformance slot/index |
| Witness | invalid requirement/evidence reference |
| Forward recipe | malformed target/environment |
| Representation | wrong storage identity, application mismatch, incoherent physical recipe/witness |
| Registration | wrong module/application/target |
| Reflection | provenance points to wrong callable/storage owner |
| Query dependencies | absent dependency, fingerprint mismatch, cycle |
| Resource bounds | explicit `ATTRIBUTES` section limit exceedance |

Where codec-only validation is sufficient, extend:

```text
telos-compiler-artifact/tests/hostile_matrix_test.rs
telos-compiler-artifact/tests/attribute_section_test.rs
```

Where cross-section semantic coherence matters, use:

```rust
load_package_telosc_from_bytes(...)
```

---

## Fail-before-mutation requirement

Each hostile package-load test must prove rejection before:

```text
module installation
class mutation
registration publication
initializer execution
```

Do not accept tests where load succeeds and runtime later errors.

---

# 15. Phase 9 — Clarify Capability/Section Semantics

Full executable packages can currently carry an `ATTRIBUTES` section even if semantic attribute publications are empty because executable declaration reflection recipes may still exist.

For P7:

1. Keep those general declaration reflection recipes.
2. Treat `ATTRIBUTE_PUBLICATION` as authenticating the `ATTRIBUTES` publication/provenance section, including executable descriptive reflection recipes.
3. Document the policy.
4. Do not use section absence as the performance oracle.

Do not redesign the entire artifact section taxonomy in this plan merely to make plain packages omit `ATTRIBUTES`.

---

# 16. Phase 9B — Prove the Undecorated Runtime Fast Path

## Required invariant

An ordinary undecorated send must perform:

```text
no attribute chain lookup/materialization
no chain flattening
no AttributeInvocation construction
no declaration mediator continuation
no hidden-slot attribute resolution
no attribute reflection construction
```

## [MODIFY, test-only] `telos-core/src/vm/attribute.rs`

and, only if necessary:

## [MODIFY, test-only] `telos-core/src/vm/send.rs`

Add `#[cfg(test)]` counters/probes at semantic attribute work boundaries.

Potential counters:

```text
attribute_chain_resolution
attribute_activation_plan_resolution
attribute_invocation_frame_creation
hidden_slot_resolution
```

### Test

Execute many undecorated sends and assert every attribute-work counter remains zero.

Then execute an attributed send and assert the relevant probe increments.

### DON'T

Do not add production atomics or branches to release fast paths.

---

# 17. Phase 10 — Fresh-Process Determinism

Current tests already compare artifacts built from different paths in one process.

Add a process-isolation proof.

## [MODIFY] `telos-core/tests/core/modules/attribute_artifact_equivalence.rs`

Build the same semantic package in two fresh processes.

Compare raw:

```text
ATTRIBUTES bytes
QUERY_IMAGE bytes
full .telosc bytes
ArtifactDigest
```

Vary:

```text
checkout/temp path
process
allocation history
interner history
dependency argument order where semantically irrelevant
```

Artifact identity must not depend on:

```text
ObjRef
TypeId allocation order
HashMap iteration
filesystem path
runtime environment ids
debug formatting
process-local symbol ordering
```

Do not normalize output after generation. Producer bytes themselves must be deterministic.

---

# 18. Phase 11 — Expand the Four-Path Feature Matrix

Do not build one giant fixture. Group by semantic risk.

## Group A — Dynamic mediation and call evidence

Cover:

```text
generic mediator
conformance witness
repeated proceed
argument replacement
rest/open Pack
```

Verify exact compiler-owned Site and runtime-selected Arm behavior.

## Group B — Forwarding

Cover:

```text
forward
nested forward
generic forward
rest forward
```

Ensure target environment and call evidence survive artifact relocation.

## Group C — Bilateral dispatch

Cover:

```text
direct orientation
reflected orientation
direct decline → reflected selection
```

Use a case where compiler-owned Site differs materially from the runtime-selected Arm.

## Group D — Class-wide/inheritance

Cover:

```text
instance side
class side
inherited ordinary method
descendant-local class-wide publication
multiple hierarchy levels
```

This group also certifies the effective-route fingerprint repair.

## Group E — Registration

Assert A/B/C/D equality for:

```text
registry key
target
metadata
module ownership
publication count
initializer ordering
```

## Group F — Physical representation

Cover:

```text
closed represented field
generic represented field
represented data component
logical Eq
logical Hash
logical reflected type T
hidden physical P
GC behavior
```

## Group G — Reflection/viewer authority

Cover:

```text
declaration attributes
method attributes
storage attributes
data component attributes
variant attributes
private/protected/module/package filtering
generic logical type reflection
artifact-loaded descriptors
```

---

# 19. Exact Four-Path Semantics

After Phase 11, the four paths must mean:

## Path A — clean source

```text
all relevant source available
fresh compilation
fresh runtime
```

## Path B — true incremental

```text
same mutable SemanticWorkspaceSession
revision N
→ source mutation
→ revision N+1
→ query revalidation/reuse
→ compile resulting snapshot
```

## Path C — semantic artifact

```text
provider source absent
provider compiler authority only from .telosc
consumer source compiled over provider artifact semantic base
```

## Path D — executable artifact

```text
provider source absent
consumer source absent
both loaded and executed from .telosc
```

Only then is this a meaningful completion oracle:

```text
Behavior(A) = Behavior(B) = Behavior(C) = Behavior(D)
```

---

# 20. Existing Production Architecture to Preserve

## `telos-core/src/modules/package_artifact.rs`

Preserve:

```text
export_semantic_attributes(...)
AttributeArtifactSectionV1 {
    semantic_modules,
    executable: None
}
ATTRIBUTE_PUBLICATION capability
REQUIRED Attributes section
attribute project-reference inventory
```

## `telos-core/src/modules/package_executable.rs`

Preserve:

```text
finish_with_attributes()
validate_package_executable_image(...)
validated.with_attributes(...)
merge executable recipes into existing AttributeArtifactSectionV1
source-free dependency admission
```

## `telos-core/src/artifact/capture.rs`

Preserve the fail-closed `finish()` behavior when executable attribute recipes would otherwise be discarded.

## `telos-core/src/artifact/materialize.rs`

Do not reopen the relocation architecture.

Artifact load must continue to:

```text
validate
→ relocate semantic identities
→ reconstruct pending recipes
→ derive physical layout from live class authority
→ install with existing runtime mechanisms
```

Never:

```text
re-run source analysis
re-run static hooks for existing applications
deserialize ready chains
deserialize physical offsets
deserialize live VM handles
```

---

# 21. File-Level Change Map

| File | Planned changes |
|---|---|
| `telos-core/src/primitive/route_reflection.rs` | exact MethodDescriptor logical-arm provenance; focused resolver tests |
| `telos-core/src/modules/reflection_cache.rs` | only if needed for GC-safe semantic provenance retention |
| `telos-core/src/modules/semantic_lowering.rs` | optional exact indexing helper; retain `CallableId` authority |
| `telos-semantic/src/db/fingerprint.rs` | one canonical DeclarationSurface product fingerprint |
| `telos-semantic/src/db/query.rs` | use canonical surface fingerprint helper |
| `telos-semantic/src/canonical_image.rs` | unify structural/dependency fingerprint computation |
| `telos-semantic/src/artifact/query_product_import.rs` | reconstruct effective-route-aware DeclarationSurface evidence |
| `telos-semantic/src/session.rs` | fix weak surface publication ordering; incremental tests |
| `telos-core/src/modules/compile.rs` | borrowed `SemanticWorkspaceSession` analyzer API |
| `telos-core/tests/core/modules/attribute_artifact_equivalence.rs` | real B/C/D harnesses, reflection, hostile, determinism, fast-path and feature matrix |
| `telos-compiler-artifact/src/attribute.rs` | explicit embedded semantic evidence ABI ownership |
| `telos-compiler-artifact/tests/attribute_section_test.rs` | rich V1 evidence round-trip and schema regression tests |
| `telos-compiler-artifact/tests/hostile_matrix_test.rs` | codec-level hostile attribute cases |
| `telos-core/src/vm/attribute.rs` | test-only fast-path probes |
| `telos-core/src/vm/send.rs` | test-only entry probe if required |
| `docs/implementation/ATTR001-attributes/CHECKPOINT.md` | final P7 status and verification evidence |
| `docs/implementation/ATTR001-attributes/ATTR001.C1.P7-walkthrough.md` | final implementation walkthrough |
| `docs/implementation/ATTR001-attributes/ATTR001.C1.P7-handoff.md` | exact final SHA and closure state |

---

# 22. DOs

- Use exact `CallableId` or stable logical-arm identity for reflection provenance.
- Preserve fail-closed behavior when runtime values and provenance disagree.
- Centralize the completed `DeclarationSurface` fingerprint.
- Run Path B through one mutable semantic session.
- Remove provider source before Path C consumer compilation.
- Test new downstream attribute applications over artifact-only provider authority.
- Recompute imported query fingerprints from current-main semantics.
- Preserve allocation and structural limits.
- Keep executable attribute recipes pending until materialization.
- Exercise hostile artifacts through the public package-load boundary where possible.
- Keep fast-path instrumentation test-only.
- Compare raw bytes for determinism.
- Classify pre-existing baseline failures explicitly.

---

# 23. DON'Ts

- Do not fix reflection by returning an empty applications pack.
- Do not synthesize provenance from raw retained runtime values.
- Do not identify an exact method using selector text alone.
- Do not add a GC-unsafe descriptor→method side table.
- Do not expose a live Method capability through descriptive reflection.
- Do not keep multiple definitions of `DeclarationSurface` product identity.
- Do not call a second fresh analysis "incremental."
- Do not call an artifact built while provider source existed a source-free Path C proof.
- Do not re-read dependency source in Path C.
- Do not replay static hooks for imported existing applications.
- Do not weaken validation to make artifacts load.
- Do not raise resource limits to hide codec bugs.
- Do not persist physical hidden-slot offsets.
- Do not persist Ready chains, `StorageCell`, continuation state, or VM handles.
- Do not redesign the entire reflection artifact model merely to make plain packages omit `ATTRIBUTES`.
- Do not start workspace-wide certification while the focused equivalence gate is still red.

---

# 24. Recommended Commit Slices

## Commit 1 — Exact reflection provenance

Files:

```text
telos-core/src/primitive/route_reflection.rs
telos-core/src/modules/reflection_cache.rs   # only if required
telos-core/src/modules/semantic_lowering.rs  # only if required
telos-core/tests/core/modules/attribute_artifact_equivalence.rs
```

Goal:

```text
MethodDescriptor.attributeApplications
uses exact logical-arm provenance
```

## Commit 2 — Canonical surface fingerprints

Files:

```text
telos-semantic/src/db/fingerprint.rs
telos-semantic/src/db/query.rs
telos-semantic/src/canonical_image.rs
telos-semantic/src/artifact/query_product_import.rs
telos-semantic/src/session.rs
```

Goal:

```text
one effective-route-aware DeclarationSurface product identity everywhere
```

## Commit 3 — True incremental Path B

Files:

```text
telos-core/src/modules/compile.rs
telos-semantic/src/session.rs
telos-core/tests/core/modules/attribute_artifact_equivalence.rs
```

Goal:

```text
same-session revision reuse/invalidation proof
```

## Commit 4 — True semantic artifact Path C

Files:

```text
telos-core/tests/core/modules/attribute_artifact_equivalence.rs
```

Goal:

```text
provider source absent before consumer compilation
```

plus provider static-hook artifact fixture.

## Commit 5 — Imported publication authority

Files:

```text
telos-core/tests/core/modules/attribute_artifact_equivalence.rs
telos-semantic/src/artifact/query_product_import.rs   # only if gaps are discovered
```

Goal:

```text
production AttributePublication QueryImage round-trip and reuse
```

## Commit 6 — Attribute evidence ABI

Files:

```text
telos-compiler-artifact/src/attribute.rs
telos-compiler-artifact/tests/attribute_section_test.rs
```

Goal:

```text
explicit ATTRIBUTES V1 embedded semantic evidence schema contract
```

## Commit 7 — Hostile validation

Files:

```text
telos-core/tests/core/modules/attribute_artifact_equivalence.rs
telos-compiler-artifact/tests/hostile_matrix_test.rs
telos-compiler-artifact/tests/attribute_section_test.rs
```

Goal:

```text
inner semantic/executable corruption fails before VM mutation
```

## Commit 8 — Fast path and determinism

Files:

```text
telos-core/src/vm/attribute.rs
telos-core/src/vm/send.rs   # if needed
telos-core/tests/core/modules/attribute_artifact_equivalence.rs
```

Goal:

```text
zero attribute work on undecorated sends
fresh-process deterministic artifacts
```

## Commit 9 — Feature matrix

Expand grouped A/B/C/D certification tests.

## Commit 10 — Release certification and docs

Run complete workspace verification and close P7 documentation.

---

# 25. Focused Verification Plan

## Stage A — Reflection

```bash
RUSTFLAGS='' cargo test -p telos-core --test core \
  modules_attribute_artifact_equivalence::four_path_equivalence_storage_representation_and_reflection_provenance \
  -- --nocapture
```

Run focused route-reflection unit tests as well.

## Stage B — Semantic fingerprints

Run focused tests for:

```text
DeclarationSurface
effective routes
canonical image dependency fingerprints
query-product import
AttributePublication dependencies
```

## Stage C — Incremental

Run:

```text
same-session irrelevant edit reuse
same-session attribute edit recompute
same-session surface dependency invalidation
```

Assert both publication pointer identity and fingerprint behavior where applicable.

## Stage D — Semantic artifact

Run Path C with provider source removed before consumer compilation.

Run the downstream-new-application static hook fixture.

## Stage E — Query round-trip

Validate production `AttributePublication` QueryImage root reconstruction and dependency preservation.

## Stage F — Codec

```bash
RUSTFLAGS='' cargo test -p telos-compiler-artifact \
  --test attribute_section_test
```

and relevant hostile matrix tests.

## Stage G — Hostile package admission

Run all mutated `.telosc` cases through public package admission.

## Stage H — Fast path and determinism

Run undecorated send probes and fresh-process artifact byte comparisons.

## Stage I — Full A/B/C/D matrix

Run the entire attribute artifact equivalence suite.

---

# 26. Final Workspace Verification

Only after all focused gates are green:

```bash
cargo fmt --all -- --check
```

```bash
RUSTFLAGS='' RUSTC_WRAPPER='' \
  cargo build --workspace --all-targets
```

```bash
RUSTFLAGS='' RUSTC_WRAPPER='' \
  cargo test --workspace --all-targets
```

```bash
RUSTFLAGS='' RUSTC_WRAPPER='' \
  cargo clippy --workspace --all-targets -- -D warnings
```

```bash
git diff --check
```

Known failures must be checked against `next` under the same command/environment before being classified as baseline failures.

---

# 27. Completion Gates

| Gate | Required evidence |
|---|---|
| G0 | Implementation pinned to current remote feature baseline |
| G1 | `MethodDescriptor.attributeApplications` resolves exact logical-arm provenance |
| G2 | Existing reflection failure is green |
| G3 | One completed effective-route-aware `DeclarationSurface` fingerprint everywhere |
| G4 | No weak intermediate Ready surface becomes reusable authority |
| G5 | True `AttributePublication` incremental reuse/invalidation proven |
| G6 | Provider source absent before Path C consumer compilation |
| G7 | New downstream attribute application works from provider artifact-only static authority |
| G8 | Production `AttributePublication` QueryImage root imports and reuses correctly |
| G9 | `ATTRIBUTES` V1 embedded evidence ABI is explicit and tested |
| G10 | Hostile inner corruption is rejected before VM mutation |
| G11 | Undecorated sends perform zero attribute runtime work |
| G12 | Fresh-process artifact bytes and digest are deterministic |
| G13 | Generic/rest/forward/bilateral/class-wide/registration/representation/reflection matrix is covered |
| G14 | Real A = B = C = D |
| G15 | Full workspace fmt/build/test/clippy/diff certification completed |
| G16 | Checkpoint, walkthrough, and handoff updated at exact final SHA |

---

# 28. Definition of Done

P7 is complete only when all of the following hold:

```text
source AttributePublication
=
incrementally reused AttributePublication
=
artifact-imported AttributePublication
```

```text
source-generated pending attribute recipe
=
artifact-relocated pending attribute recipe
```

```text
Behavior(A)
=
Behavior(B)
=
Behavior(C)
=
Behavior(D)
```

and none of the following occur:

```text
hook replay for imported applications
physical hidden offsets persisted in artifacts
live runtime handles persisted in artifacts
selector-only method provenance
synthetic reflection provenance
weak Ready surface fingerprints
validation after VM mutation
silent attribute degradation
attribute work on undecorated sends
source fallback in Path C or D
```

---

# 29. Immediate Implementation Checklist

Execute in this exact order:

1. Re-pin remote `feat-attributes`.
2. Reproduce the current `MethodDescriptor.attributeApplications` failure.
3. Instrument the resolver locally.
4. Replace weak holder+selector recovery with exact logical-arm authority.
5. Remove instrumentation.
6. Make clean-source reflection fixture green.
7. Add reflection parity regressions.
8. Introduce one canonical `DeclarationSurface` product fingerprint helper.
9. Update query publication.
10. Update canonical dependency fingerprinting.
11. Update artifact reconstruction.
12. Audit and fix weak interim surface publication.
13. Add effective-route fingerprint regressions.
14. Expose borrowed semantic-session analyzer API.
15. Replace fake Path B with same-session revisions.
16. Assert publication reuse/recompute directly.
17. Remove provider source before Path C consumer build.
18. Add downstream-new-application artifact static hook fixture.
19. Add production `AttributePublication` QueryImage round-trip.
20. Freeze the `ATTRIBUTES` V1 embedded evidence schema rule.
21. Expand hostile artifact mutations.
22. Add test-only undecorated fast-path probes.
23. Add fresh-process determinism.
24. Expand grouped A/B/C/D features.
25. Run focused Phase 9 certification.
26. Run full workspace verification.
27. Update P7 checkpoint/walkthrough/handoff with the exact final SHA.

---

# 30. Final Implementation Principle

Do not treat the remaining work as “implement more attribute features.”

The implementation already has the broad machinery.

The remaining task is to make **one exact semantic identity model** hold across:

```text
source
incremental revisions
reflection
QueryImage
ATTRIBUTES
executable relocation
runtime materialization
```

and then certify that model through real source, incremental, semantic-artifact, and executable-artifact execution paths.

That is the condition under which ATTR001 can be considered complete.
