# Canonical Package Source Snapshots

**Status:** Proposed implementation specification

This document defines the algorithm that transforms a mutable package checkout into immutable publishable source authority.

It is shared by local publication and future remote publication.

---

## Goals

The snapshot algorithm must provide:

```text
deterministic file selection
portable canonical relative paths
host-path independence
content-sensitive SourceDigest
safe archive construction
safe materialization/extraction
inspection of included/excluded files
```

It must not depend on VCS implementation details.

Git may help release policy determine whether the checkout is dirty, but Git's object model is not the package source identity.

---

## Core types

Conceptually:

```rust
pub struct SourceSnapshotPlan {
    pub package_root: PathBuf,
    pub included: Vec<SnapshotInputFile>,
    pub excluded: Vec<ExcludedPath>,
}

pub struct SnapshotInputFile {
    pub canonical_path: CanonicalPackagePath,
    pub host_path: PathBuf,
    pub len: u64,
}

pub struct CanonicalSourceSnapshot {
    pub files: Vec<CanonicalSourceFile>,
    pub source_digest: SourceDigest,
    pub total_bytes: u64,
}

pub struct CanonicalSourceFile {
    pub path: CanonicalPackagePath,
    pub bytes: Box<[u8]>,
}
```

For large packages, implementation SHOULD stream file bytes rather than retain all bytes in memory. The conceptual model remains the same.

---

## Snapshot planning versus reading

Use two phases:

```text
plan file set
    ↓
validate path/type policy
    ↓
read/hash/archive
```

This supports `archon publish --dry-run` file preview before final publication.

However, the filesystem can change between planning and reading.

The final snapshot phase must detect races/inconsistency.

---

## Default included roots

V1 derives publishable roots from validated manifest/package structure.

At minimum:

```text
Archon.toml
src/
declared tests world path
declared examples world path
declared benches world path
```

when those development worlds exist and policy includes them.

Package root metadata candidates may include:

```text
README*
LICENSE*
COPYING*
NOTICE*
```

through an explicitly defined deterministic matching policy.

Do not recursively publish every unrecognized top-level directory by default until include/exclude semantics are specified.

That minimizes accidental publication of secrets/build outputs.

---

## Always excluded

Regardless of a broad future include pattern:

```text
.archon/
.git/
.hg/
.svn/
```

and Archon-owned build/cache roots within the package MUST be excluded.

`Archon.lock` is excluded in ordinary library/package publication V1.

Project toolchain selection files are excluded because consumers do not inherit publisher toolchain policy.

---

## Future include/exclude fields

If introduced, manifest syntax should operate on canonical package-relative paths.

Patterns must have:

```text
specified matching grammar
specified precedence
specified directory recursion
specified Unicode/case behavior
```

Do not use platform shell glob behavior as the specification.

---

## Filesystem walk

Walker requirements:

1. do not follow symlinks;
2. use metadata that distinguishes symlink from target;
3. reject special files;
4. enforce package-root containment;
5. collect canonical path candidates;
6. sort canonical paths before digest/archive writing.

A symlink encountered even if it points inside the package is rejected in V1.

---

## Canonical package path

Use a dedicated type.

Conceptually:

```rust
pub struct CanonicalPackagePath(Box<str>);
```

Validation:

```text
non-empty
relative
UTF-8 V1
separator '/'
no root/prefix
no '.' component
no '..' component
no NUL
no empty interior component
```

Host `\` separators on Windows are converted from parsed path components, not by blind string replacement.

Even if Windows support is not initial, defining the canonical form now avoids later digest incompatibility.

---

## Case portability

Supported development hosts may differ in case sensitivity.

V1 should reject exact duplicate canonical names.

For strong portability, also reject names that collide under Unicode/case normalization chosen by the project.

If that broader normalization is not yet selected, document the limitation explicitly and include cross-platform collision tests before remote registry release.

Do not silently lowercase canonical paths; source paths may be case-sensitive language/module data.

---

## SourceDigest V1

Domain-separated stream:

```text
magic/domain: "ARCHON-SOURCE\0"
schema: u32 = 1
file_count: u64

for each file sorted by canonical UTF-8 byte path:
    tag: u8 = FILE
    path_len: u64
    path_bytes
    content_len: u64
    content_bytes
```

Recommended digest:

```text
BLAKE3
```

All integer fields are little-endian.

Length prefixes prevent concatenation ambiguity.

Directory entries need not be hashed: parent directories are implied by canonical file paths.

Empty directories therefore do not participate in source identity in V1.

---

## Why raw manifest formatting affects SourceDigest

`Archon.toml` is a regular published source file.

Therefore:

```text
whitespace/comment change
```

changes exact source bytes and `SourceDigest`.

This is correct for exact source provenance.

Separately, `PublishedManifestDigest` normalizes resolver/publication semantics.

These two identities should not be collapsed.

---

## PublishedManifestDigest V1

A normalized publication projection should be produced by the manifest layer.

Conceptually:

```rust
pub struct PublishedManifestV1 {
    pub package: PublishedPackageIdentity,
    pub targets: PublishedTargets,
    pub dependencies: Vec<PublishedDependencyRequirement>,
    pub dev_dependencies: Vec<PublishedDependencyRequirement>,
    pub metadata: PublishedMetadata,
}
```

Canonical encoding uses explicit field tags/order and sorted maps/lists where semantic order is irrelevant.

Do not hash serialized TOML.

### Dependency normalization

For each dependency:

```text
kind
alias canonical module component
registry id
registry package canonical name
canonical version requirement
```

Path dependency cannot enter `PublishedManifestV1` in V1 because publication rejects it.

### Package metadata

Fields such as:

```text
description
license
homepage
repository
authors
```

should enter the normalized published manifest if the registry treats them as immutable release metadata.

If a field is intentionally descriptive-only and mutable outside release authority in a future remote registry, classify that deliberately rather than accidentally.

---

## Race detection

Publication must ensure the snapshot corresponds to one coherent read of source.

V1 options:

### Simple retry/metadata guard

For each planned file:

```text
lstat before
read bytes
lstat after
```

Reject if relevant metadata changes.

Then re-read/validate `Archon.toml` identity before final candidate commit.

### Strong staging copy

Copy files to a private staging snapshot while hashing, then operate only on those bytes.

This is preferred because the registry candidate subsequently needs stable bytes anyway.

The staging copy itself becomes the candidate source authority.

If source changes mid-copy, detect via before/after metadata and fail/retry.

Do not silently publish a mixed revision.

---

## Source changed diagnostic

Structured failure:

```text
package.publish.source_changed
```

with path when known.

Suggested message:

```text
source changed while the publication snapshot was being prepared
```

The user reruns publication after edits settle.

Do not automatically loop indefinitely on actively changing source.

---

## Archive writer

Archive is produced from the stable staged snapshot, not by walking the original checkout again.

If tar V1:

```text
entry order = canonical path order
mtime = 0
uid/gid = 0
uname/gname = empty
mode = normalized regular-file mode
path = canonical path
```

Directories may be implicit or explicitly emitted with normalized metadata.

No PAX fields containing host paths/timestamps.

---

## Archive extraction

Materializer must protect against:

```text
absolute paths
.. traversal
duplicate path entries
symlinks
hard links
special files
archive bombs / excessive sizes
unexpected file count
```

Use configured registry/source limits.

Extract into a fresh private directory.

After extraction:

```text
compute SourceDigest from materialized files
compare release SourceDigest
```

Only then return validated materialized source.

---

## Limits

Define explicit limits, configurable/centralized:

```text
max files
max individual file bytes
max total source bytes
max canonical path bytes
max archive bytes
```

Local registry is still untrusted/corruptible input; materialization should not allocate without bounds.

---

## File preview data

Provide:

```rust
pub struct SourceSnapshotPreview {
    pub included: Vec<PreviewFile>,
    pub excluded: Vec<PreviewExclusion>,
    pub total_files: u64,
    pub total_bytes: u64,
}
```

Exclusion reasons should be typed:

```text
GeneratedState
VcsMetadata
Lockfile
ToolchainSelection
NotInPublishRoots
UnsupportedFileType
ExplicitlyExcluded
```

This powers dry-run output without string parsing.

---

## Tests

Required:

### Determinism

Same tree copied to different absolute directory -> same digest/archive semantic contents.

### Enumeration order

Randomized filesystem creation order -> same digest.

### Metadata independence

mtime/uid-like metadata changes -> same digest.

### Content sensitivity

One byte changes -> digest changes.

### Path sensitivity

Rename file -> digest changes.

### Empty directory

Adding/removing irrelevant empty directory -> digest unchanged V1.

### Symlink rejection

Inside and outside-root symlinks both reject.

### Special-file rejection

FIFO/socket/device where testable.

### Path traversal archive

Malicious archive entry rejects.

### Duplicate archive path

Reject.

### Manifest whitespace

Changes `SourceDigest`, leaves `PublishedManifestDigest` unchanged if semantics unchanged.

### Manifest dependency change

Changes both `SourceDigest` and `PublishedManifestDigest`.

### Active edit race

Publication snapshot fails rather than mixing old/new bytes.

---

## Current-tree anchors

Read first:

```text
phalcom-modules/src/manifest.rs
archon/src/discovery.rs
archon/src/build.rs
docs/specs/toolchain/package-model-and-manifest.md
```

The normalized publication manifest should reuse validated manifest domain types rather than reparse raw TOML in registry code.
