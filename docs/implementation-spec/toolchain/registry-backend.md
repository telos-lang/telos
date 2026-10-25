# Registry Backend Architecture

**Status:** Proposed implementation specification

This document defines the transport-independent registry interfaces and exact release-domain types used by Archon.

The local registry is the first backend.

---

## Boundary

The registry backend answers:

```text
what releases exist?
what immutable metadata belongs to exact release R?
how can exact release R's source be materialized?
can candidate C be published?
is registry/release authority intact?
```

The backend does not own:

```text
graph-wide dependency solving
package target selection
toolchain selection
compiler execution
BuildKey computation
global artifact cache policy
```

---

## Registry identifier

Conceptually:

```rust
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct RegistryId(Box<str>);
```

Initial built-in:

```rust
RegistryId::local()
```

Registry IDs must have a canonical syntax suitable for lockfiles and diagnostics.

Do not use display URLs or filesystem paths as registry identity.

---

## Exact release coordinate

```rust
pub struct PackageReleaseCoordinate {
    pub registry: RegistryId,
    pub package: PackageName,
    pub version: Version,
}
```

`SourceDigest` is release integrity, not part of the user coordinate, but exact resolved authority includes it:

```rust
pub struct ExactPackageRelease {
    pub coordinate: PackageReleaseCoordinate,
    pub source_digest: SourceDigest,
    pub manifest_digest: PublishedManifestDigest,
    pub metadata_digest: ReleaseMetadataDigest,
}
```

---

## Release metadata

Conceptually:

```rust
pub struct ReleaseMetadataV1 {
    pub schema: u32,
    pub registry: RegistryId,
    pub package: PublishedPackageIdentity,
    pub source: PublishedSourceAuthority,
    pub manifest_digest: PublishedManifestDigest,
    pub dependencies: Box<[PublishedDependencyRequirement]>,
    pub metadata_digest: ReleaseMetadataDigest,
}
```

The in-memory structure may include descriptive metadata as specified.

The `metadata_digest` is computed with its own field zero/omitted during canonical hashing.

---

## Published dependency

```rust
pub enum PublishedDependencyKind {
    Normal,
    Development,
}

pub struct PublishedDependencyRequirement {
    pub kind: PublishedDependencyKind,
    pub alias: ModuleComponent,
    pub registry: RegistryId,
    pub package: PackageName,
    pub requirement: VersionReq,
}
```

The normalized requirement representation must be canonical.

Do not use original TOML text if semantically equivalent requirement spellings can differ.

Use the SemVer domain type's canonical representation or an explicit canonical encoder.

---

## Registry trait

A useful interface shape:

```rust
pub trait PackageRegistry {
    fn id(&self) -> &RegistryId;

    fn versions(
        &self,
        package: &PackageName,
    ) -> Result<Vec<ReleaseSummary>, RegistryError>;

    fn release(
        &self,
        package: &PackageName,
        version: &Version,
    ) -> Result<ExactPackageReleaseRecord, RegistryError>;

    fn materialize_source(
        &self,
        release: &ExactPackageRelease,
        destination: &Path,
    ) -> Result<MaterializedReleaseSource, RegistryError>;

    fn publish(
        &self,
        candidate: &PublishCandidate,
    ) -> Result<PublishedPackageReceipt, RegistryError>;

    fn verify(
        &self,
        mode: RegistryVerificationMode,
    ) -> Result<RegistryVerificationReport, RegistryError>;
}
```

The exact signature may use associated types/async later for remote transport.

Do not make V1 async merely for hypothetical remote support if it complicates local architecture. A future transport adapter can evolve the interface or use an async variant.

---

## Resolver integration

Archon graph resolution needs a release catalogue, not `DependencyProvider::resolve_package` that independently chooses one version without graph context.

Current `phalcom-modules::manifest::DependencyProvider` is a useful package acquisition seam for module/project loading, but graph-wide Archon resolution should expose candidate releases explicitly.

Recommended layering:

```text
PackageRegistry
    versions / release metadata
        ↓
ArchonResolver
    graph-wide solve
        ↓
ResolvedReleaseSet
        ↓
RegistrySourceProvider / artifact cache
        ↓
ResolvedBuildPlan
```

After resolution, a narrow `DependencyProvider` adapter may materialize exact chosen sources for existing module loading APIs.

Do not hide version solving inside that adapter.

---

## Registry manager

Archon should own configured backends through:

```rust
pub struct RegistryManager {
    registries: BTreeMap<RegistryId, Arc<dyn PackageRegistry>>,
    default: RegistryId,
}
```

Initial:

```text
local -> LocalRegistry
default -> local
```

This prevents the rest of Archon from hard-coding local filesystem layout.

---

## PublishCandidate

The generic candidate passed to a backend contains immutable prepared bytes/metadata.

Conceptually:

```rust
pub struct PublishCandidate {
    pub coordinate: PackageReleaseCoordinate,
    pub package: PublishedPackageIdentity,
    pub source: PreparedSourceSnapshot,
    pub source_digest: SourceDigest,
    pub manifest: PublishedManifestV1,
    pub manifest_digest: PublishedManifestDigest,
    pub dependencies: Box<[PublishedDependencyRequirement]>,
    pub release_metadata_digest: ReleaseMetadataDigest,
}
```

The candidate may also carry non-authoritative verification evidence:

```text
toolchain generation used for checks
verified artifact digest
tests/build results
```

Such evidence must be clearly classified and MUST NOT accidentally enter release identity unless the release schema explicitly says so.

---

## PublishCandidate validation

Before backend invocation:

```text
coordinate matches package/version
source digest matches prepared snapshot
manifest digest matches normalized manifest
dependency records match manifest projection
no path dependency
registry IDs valid
metadata digest canonical
```

The local backend validates again at its trust boundary before durable publication.

---

## RegistryError

Preserve typed categories:

```rust
pub enum RegistryError {
    RegistryUnavailable { registry: RegistryId },
    UnsupportedSchema { ... },
    PackageNotFound { ... },
    ReleaseNotFound { ... },
    VersionConflict { ... },
    CorruptRelease { ... },
    SourceDigestMismatch { ... },
    ManifestDigestMismatch { ... },
    MetadataDigestMismatch { ... },
    UnsafeArchive { ... },
    Io { operation: ..., path: ..., source: ... },
    Lock { ... },
}
```

Remote transport failures can later extend the model.

Do not flatten to `String` in `archon/src/build.rs`.

---

## Source authority adapter

After exact resolution:

```rust
pub struct RegistrySourceAuthority {
    pub release: ExactPackageRelease,
    pub materialized_root: PathBuf,
}
```

Archon converts this into the source authority expected by the build plan.

`PackageOrigin::Registry` already exists in `phalcom-core` and includes:

```text
registry
source_digest
```

The new resolver should populate it from actual registry authority.

This is an important current-tree seam: the compiler build-plan model already understands registry origin, even though Archon's graph builder currently reports `RegistryUnavailable`.

---

## Artifact cache authorization

A cache lookup for a registry package must be authorized by the exact release:

```text
RegistryId
PackageName
Version
SourceDigest
```

A cached artifact claiming `slotmap@0.1.1` is insufficient if it cannot be tied to the locked registry release source digest.

The BuildKey slice will define the exact key.

This slice requires only the authorization boundary.

---

## Lockfile integration

The resolver result that feeds `Archon.lock` should use the same exact release types.

Avoid separate "lock package" and "registry package" stringly-typed identities that can disagree.

Conceptually:

```rust
LockedRegistryPackage::from(&ExactPackageRelease)
```

The lock serialization can remain a distinct DTO.

---

## Tests

### Backend conformance

Every `PackageRegistry` backend must pass a shared contract test set:

```text
publish new release
read exact release
enumerate version
materialize source
identical republish
conflicting republish
missing package
missing release
corrupt metadata behavior
corrupt source behavior
verification
```

### Resolver separation

Mock registry with multiple candidate versions proves Archon resolver chooses graph solution, not backend.

### Registry identity

Same package/version/source in two registry IDs remains distinct exact authority.

### Cache authorization

Wrong source digest cannot authorize same-name/version artifact.

---

## Current-tree anchors

```text
phalcom-modules/src/manifest.rs
    DependencySpec
    DependencyProvider
    ResolvedDependencySource

archon/src/build.rs
    ProjectGraph
    BuildError::RegistryUnavailable

phalcom-core/src/toolchain/*
    PackageOrigin::Registry
    ResolvedPackageIdentity
    ResolvedBuildPlan
```

Migration should replace `RegistryUnavailable` with actual resolver integration rather than weakening the explicit registry/path distinction.
