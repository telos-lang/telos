# Local Registry Implementation Specification

**Status:** Proposed

This document defines the filesystem backend implementing `RegistryId("local")`.

---

## Root

Resolved through Slice 1 host paths:

```text
ArchonHostPaths::registries_dir().join("local")
```

Default:

```text
~/.local/share/archon/registries/local
```

No direct `$HOME` concatenation is permitted in registry code.

---

## Root metadata

`registry.toml` V1:

```toml
schema = 1
id = "local"
```

Loader:

```rust
pub struct LocalRegistry {
    root: PathBuf,
    schema: LocalRegistrySchema,
}
```

Opening validates root metadata.

Read-only operations may return an empty/uninitialized registry state if policy allows lazy creation; mutating publication creates a correctly initialized root transactionally.

Do not treat arbitrary directory with matching children as a local registry without root metadata.

---

## Layout V1

```text
local/
├── registry.toml
├── index/
│   └── <package>.toml
├── releases/
│   └── <package>/
│       └── <version>/
│           ├── release.toml
│           └── source.tar
├── .staging/
└── .locks/
```

Package/version filesystem components are derived from validated canonical domain types.

Never interpolate unvalidated user strings.

---

## Release metadata V1

Use a serde-backed DTO distinct from in-memory authority types.

Conceptually:

```rust
#[derive(Serialize, Deserialize)]
struct ReleaseTomlV1 {
    schema: u32,
    registry: String,
    package: ReleasePackageToml,
    source: ReleaseSourceToml,
    manifest: ReleaseManifestToml,
    dependencies: Vec<ReleaseDependencyToml>,
    metadata_digest: String,
}
```

Conversion:

```text
DTO parse
    ↓ validate
domain ReleaseMetadataV1
```

Domain code does not carry unchecked strings for package/version/digest fields.

---

## Index V1

One package index file.

Atomic update algorithm:

```text
load current index or empty
validate every existing record
insert new exact version in sorted order
encode canonical TOML
write temp same directory
flush/close
atomic replace
```

If two publications of different versions race, package-index lock serializes merge.

Lock scopes:

```text
coordinate lock: package+version
package index lock: package
```

Acquire locks in globally fixed order to avoid deadlock.

Recommended:

```text
package index lock
then coordinate lock
```

or one package publication lock covering all versions initially.

The simplest V1 is:

```text
RegistryPackageLock(package)
```

which serializes publications for one package and avoids multi-lock complexity.

Different packages still publish concurrently.

---

## Publication staging

Backend receives a validated `PublishCandidate`.

It creates:

```text
.staging/<opaque-operation-id>/
```

under registry root.

Contents:

```text
release.toml
source.tar
optional staging metadata
```

The final release directory is never created until staged validation succeeds.

---

## Backend candidate revalidation

Trust boundary checks:

```text
candidate registry == local
coordinate package/version == candidate manifest
source digest matches staged source snapshot
PublishedManifestDigest matches candidate projection
dependencies match manifest projection
ReleaseMetadataDigest recomputes
```

The backend does not trust Archon's in-memory claim blindly.

It need not rerun compiler tests.

---

## Archive construction

The registry backend may receive:

```text
stable staged source directory
```

and construct deterministic archive itself, or receive an already canonical archive plus source proof.

Preferred ownership:

```text
source snapshot subsystem -> stable canonical staged tree + SourceDigest
local registry -> deterministic registry archive
```

This avoids making archive format part of Archon publish preparation.

---

## Publication algorithm

Normative:

```text
open/validate registry
    ↓
acquire RegistryPackageLock(package)
    ↓
if final coordinate exists:
    validate existing
    compare exact release authority
    same -> AlreadyPresent
    different -> VersionConflict
    ↓
create unique registry staging dir
    ↓
write deterministic source archive
    ↓
write release.toml
    ↓
read-back/verify staged release
    ↓
create releases/<package> parent
    ↓
atomic rename staging release dir -> final version dir
    ↓
update package index atomically
    ↓
load exact release through normal reader
    ↓
return receipt
```

---

## Atomicity caveat

Final directory rename is atomic only within the same filesystem.

Registry staging is therefore inside the registry root.

The source snapshot may originate elsewhere; its bytes are copied/archive-written into registry staging before final rename.

---

## Crash states

### Before final release rename

Only staging exists.

Normal readers ignore staging.

### After release rename, before index update

Valid immutable release exists but is not indexed.

Verification reports:

```text
unindexed release
```

Repair may add it.

### After index update

Both authority and index visible.

The ordering intentionally avoids index -> missing release.

---

## Existing coordinate comparison

When final directory already exists:

```text
read release.toml
verify metadata digest
verify source digest in full/idempotent mode
compare:
  registry
  package
  version
  SourceDigest
  PublishedManifestDigest
  normalized dependencies
  ReleaseMetadataDigest
```

If existing release itself is corrupt, return corruption, not `VersionConflict`.

Do not overwrite corrupt authority automatically.

---

## Reading releases

Exact load:

```text
resolve final directory
read release.toml with bounded size
parse supported schema
validate registry id
validate coordinate
validate digest syntax
return ExactPackageReleaseRecord
```

Ordinary resolver reads may not rehash entire source archive every time.

Integrity strategy:

- metadata read validates metadata digest;
- source digest is verified on materialization;
- `registry verify --full` verifies all source archives.

This balances correctness and cost without turning unchecked source bytes into compiler authority.

---

## Materialization

Destination should be a newly created cache/scratch directory.

Algorithm:

```text
load exact release metadata
open source archive
bounded safe extraction
reject unsupported entries
compute canonical SourceDigest
compare expected
parse materialized Archon.toml
derive PublishedManifestDigest
compare expected
return MaterializedReleaseSource
```

Do not return source before all checks complete.

---

## Cache location for materialized source

Recommended:

```text
$ArchonCacheDir/sources/<SourceDigest>/
```

This may be content-addressed and shared across registry coordinates with identical source bytes, but authority still remembers the registry coordinate separately.

If the cached materialization is corrupt, evict/rebuild it from registry archive.

Do not mutate registry release because cache materialization is bad.

---

## Package list/show

Backed by structured reports.

Conceptual:

```rust
pub struct RegistryPackageSummary {
    pub package: PackageName,
    pub versions: Vec<Version>,
}

pub struct RegistryReleaseReport {
    pub release: ExactPackageRelease,
    pub dependencies: Vec<PublishedDependencyRequirement>,
    pub source_archive_bytes: u64,
}
```

Human/JSON render elsewhere.

---

## Verification modes

```rust
pub enum RegistryVerificationMode {
    Quick,
    Full,
}
```

Quick:

```text
root
index syntax
release metadata syntax
metadata digests
index/release references
unindexed release scan
```

Full adds:

```text
safe archive decode
SourceDigest
materialized manifest digest
dependency projection consistency
```

Verification returns report with all findings where safe, rather than fail at first independent issue.

Fatal root/schema errors may stop traversal.

---

## Repair model

A later repair tool can rebuild:

```text
index/
```

from valid immutable `releases/`.

It must not synthesize missing source archives or rewrite release metadata.

If two physical release authorities somehow claim the same coordinate, repair reports conflict.

---

## Limits

Central registry limits:

```text
max release.toml bytes
max index bytes/entries
max package versions
max archive bytes
max source files
max extracted bytes
max path bytes
```

Do not use unbounded TOML/archive parsing on corrupt local files.

---

## Lock implementation

Use cross-process file locking suitable for supported host platforms.

Do not treat "create a lockfile if absent" as sufficient without stale/crash semantics.

If initial implementation uses advisory locks, document:

```text
lock path
exclusive/shared behavior
process crash release behavior
timeout/error behavior
```

Registry reads do not need publication lock once release directories are immutable.

---

## Failpoint matrix

Inject failure:

```text
before staging
after archive write
after release metadata write
after staged verify
before final rename
after final rename
before index temp write
after index temp write
before index replace
after index replace
```

Acceptance:

```text
never index absent/incomplete release
never overwrite existing immutable coordinate
next verify precisely classifies leftover state
retry yields Published or AlreadyPresent correctly
```

---

## Current-tree anchors

New backend likely belongs in Archon rather than `phalcom-modules`, because registry storage/policy is package-manager responsibility.

Integrate with:

```text
archon/src/build.rs
archon/src/cli.rs
phalcom-modules/src/manifest.rs
phalcom-core/src/toolchain/validate.rs
```

`phalcom-modules` may retain generic dependency-provider interfaces but should not learn local registry filesystem layout.
