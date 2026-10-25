# Package Publication Implementation Specification

**Status:** Proposed

This document defines how `archon publish` prepares and verifies a `PublishCandidate` before handing it to a registry backend.

The backend publication transaction is specified separately.

---

## Responsibility split

```text
Archon publish preparation
    package discovery
    manifest validation
    publication eligibility
    source file selection
    source snapshot
    verification/build policy
    PublishCandidate construction

Registry backend
    coordinate conflict
    durable immutable storage
    registry index mutation
    registry integrity
```

Telos owns compiler correctness during verification but does not publish registry state.

---

## Command model

Add Archon command:

```text
Publish(PublishArgs)
```

Conceptual args:

```rust
pub struct PublishArgs {
    pub registry: Option<RegistryId>,
    pub dry_run: bool,
    pub no_tests: bool, // only if policy deliberately permits it
}
```

Initial default registry:

```text
local
```

A bypass such as `--no-tests` should not exist until the publication policy explicitly defines whether it is allowed. V1 can omit it.

---

## Publish workflow

Normative algorithm:

```text
discover exact manifest
    ↓
parse/validate manifest
    ↓
resolve target registry
    ↓
validate package publication eligibility
    ↓
project manifest -> PublishedManifestV1
    ↓
snapshot planner
    ↓
staged canonical source snapshot
    ↓
SourceDigest
    ↓
PublishedManifestDigest
    ↓
publication verification gates
    ↓
construct PublishCandidate
    ↓
candidate self-validation
    ↓
if dry-run:
    query registry conflict status
    render preview
    return without mutation
else:
    registry.publish(candidate)
    ↓
optional artifact-cache population
    ↓
receipt
```

---

## Publication eligibility validator

Create one typed validation pass.

Conceptually:

```rust
pub fn validate_publishable_manifest(
    manifest: &Manifest,
    registry: &RegistryId,
) -> Result<PublishedManifestV1, PublishEligibilityError>;
```

Checks:

```text
package identity/version valid
publishable production target exists
dependency aliases valid
normal dependencies are registry dependencies
development dependency policy satisfied
no unsupported source authority
no publish-only forbidden manifest fields
```

Do not scatter path-dependency checks through snapshot and registry code.

---

## Path dependency errors

Typed:

```rust
PublishEligibilityError::PathDependency {
    kind: DependencyKind,
    alias: ModuleComponent,
    path: PathBuf,
}
```

The diagnostic may display the manifest-relative path.

The error should suggest replacing with a registry requirement, not automatically edit the manifest.

---

## Published manifest projection

Implement in/near the validated manifest domain layer.

Do not let registry code interpret raw TOML.

Conceptual:

```rust
impl Manifest {
    pub fn published_projection(
        &self,
        registry_policy: &PublicationRegistryPolicy,
    ) -> Result<PublishedManifestV1, PublishEligibilityError>;
}
```

This keeps package naming/namespace/target/dependency semantics authoritative in one place.

---

## Source snapshot staging

Use a private publish staging root outside the registry final release directory.

Possible:

```text
<workspace>/.archon/publish/<operation-id>/
```

or:

```text
$ArchonStateDir/publish-staging/<operation-id>/
```

The authority classification matters:

- this is temporary operation state;
- it is not registry release;
- it is not global immutable cache;
- it may be deleted after failure.

A workspace-local staging directory is convenient because source and staging are often same filesystem, but publication must not rely on atomic rename from this location to registry data.

Registry backend copies into its own staging root.

---

## Source change protection

Publication preparation must not produce a mixed source snapshot.

Recommended:

```text
enumerate candidate file
lstat
copy+hash to private snapshot
lstat again
```

If size/mtime/file identity indicates mutation, fail with:

```text
PublishPreparationError::SourceChanged
```

After copy, re-parse staged `Archon.toml` and confirm:

```text
package identity/version
PublishedManifestDigest
```

match the prepared manifest projection.

This catches manifest mutation during snapshot.

---

## Verification environment

Publication verification uses the currently selected exact toolchain.

Record a non-authoritative verification receipt:

```rust
pub struct PublicationVerificationReceipt {
    pub toolchain: ToolchainGenerationDigest,
    pub universe: ArtifactDigest,
    pub checked: bool,
    pub built_artifact: Option<ArtifactDigest>,
    pub tests: VerificationTestDisposition,
}
```

This receipt is useful for output and optional future registry provenance but does not define source release identity in V1.

---

## Build gate

Use normal Archon build machinery over the staged snapshot where practical, not the live checkout.

Why:

> The bytes verified should be the bytes published.

Preferred sequence:

```text
snapshot prepared
    ↓
load package from staged snapshot
    ↓
resolve registry dependencies
    ↓
build/check package
    ↓
freeze/validate package .telosc
```

If staged-source building is initially too invasive, V1 may verify the live source before snapshot only if it performs a final snapshot identity check and documents the weaker race boundary. The target architecture is verification of staged immutable candidate bytes.

---

## Dependency resolution during publication

Published manifest contains version requirements.

Verification still needs an exact graph.

Archon resolves those requirements through the registry manager under normal lock/resolution policy, but publication MUST NOT serialize the publisher's exact solution into release dependency requirements.

If the package has no lockfile or the lockfile is stale, publication may solve a graph for verification.

Whether `Archon.lock` is updated as a side effect should follow normal command lockfile policy; a conservative V1 should avoid modifying the user's lockfile during `--dry-run`.

---

## Self-dependency / unpublished cycle

A package being published cannot rely on its own exact new coordinate already existing in the registry to verify ordinary dependency resolution.

Detect self-dependency requirements that would create impossible publication cycles.

Mutually unpublished package cycles require publishing/version/bootstrap strategy outside a single atomic package publication; V1 may reject them naturally through missing releases.

---

## Dry-run report

Structured:

```rust
pub struct PublishDryRunReport {
    pub registry: RegistryId,
    pub package: PackageName,
    pub version: Version,
    pub source: SourceSnapshotPreview,
    pub source_digest: SourceDigest,
    pub manifest_digest: PublishedManifestDigest,
    pub dependencies: Vec<PublishedDependencyRequirement>,
    pub verification: PublicationVerificationReceipt,
    pub conflict: PublishConflictStatus,
}
```

Conflict:

```rust
pub enum PublishConflictStatus {
    Vacant,
    IdenticalExisting,
    ConflictingExisting { existing: ExactPackageRelease },
}
```

Dry run queries but does not mutate registry.

---

## Publication receipt

Backend receipt:

```rust
pub struct PublishedPackageReceipt {
    pub release: ExactPackageRelease,
    pub disposition: PublicationDisposition,
}

pub enum PublicationDisposition {
    Published,
    AlreadyPresent,
}
```

Archon may augment output with:

```text
verification receipt
cache population disposition
```

---

## Artifact cache population

Only after release publication succeeds.

Use the release authority plus current exact toolchain generation to construct the future BuildKey.

If the verification build already produced a valid package artifact from the exact staged source, it may be imported into the cache through the normal cache publication API.

Do not copy it into registry release directory as canonical release identity.

---

## Cancellation

Cancellation before registry publication:

```text
no release mutation
temporary snapshot may be cleaned
```

Cancellation after backend returns successful publication:

```text
release remains published
```

Do not attempt to delete an immutable release merely because later optional cache population was cancelled.

---

## Error model

```rust
pub enum PublishError {
    Discovery(...),
    Manifest(...),
    Eligibility(PublishEligibilityError),
    Snapshot(SourceSnapshotError),
    Verification(PublicationVerificationError),
    Registry(RegistryError),
    CachePopulation(...),
}
```

Publication success must not be reported as failure solely because optional cache population failed.

Instead:

```text
published release successfully
warning: compatible artifact could not be cached
```

unless cache population is explicitly configured as a required publication gate.

---

## CLI status/exit semantics

- successful new publication -> exit 0;
- identical already-present release -> exit 0 with explicit disposition;
- dry-run vacant/identical -> exit 0;
- dry-run conflict -> nonzero or explicit policy; recommended nonzero because actual publication would fail;
- eligibility/build/test/registry failures -> nonzero.

---

## Tests

### Happy path

Publish package with no dependencies.

### Registry dependency

Publish package with normal registry dependency; release records normalized requirement.

### Alias

Alias preserved.

### Path dependency

Normal path dependency rejects.

### Development path dependency

Reject according to V1 policy.

### Staged bytes

Edit live checkout after snapshot; published bytes remain staged candidate or operation fails before publication.

### Source mutation race

Fails without release.

### Verification failure

No release/index mutation.

### Conflict

Different same-version source fails.

### Idempotent republish

Identical release returns AlreadyPresent.

### Cache failure after publication

Release remains valid; result distinguishes optional cache failure.

### Dry run

No registry/index mutation.

---

## Current-tree anchors

```text
archon/src/cli.rs
archon/src/build.rs
archon/src/discovery.rs
phalcom-modules/src/manifest.rs
phalcom-core/src/toolchain/*
```

Build verification should reuse Archon's existing `Builder`/resolved-plan path rather than introduce a publication-only compiler path.
