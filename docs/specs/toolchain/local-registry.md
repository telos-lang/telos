# Local Package Registry

**Status:** Proposed consolidated specification

This specification defines the first concrete package registry backend: `local`.

It implements the generic registry semantics defined by `registry.md` and the publication semantics defined by `package-publication.md`.

The governing rule is:

> **The local registry is durable package-release authority on one machine. It is not a cache and not a search convention over mutable directories.**

---

## Identity

The registry identity is exactly:

```text
local
```

Resolved package authority preserves this identity.

Example:

```text
local:slotmap@0.1.1
```

---

## Location

The registry is stored under the durable Archon data root from the host-storage specification:

```text
$ArchonDataDir/registries/local/
```

Default developer layout:

```text
~/.local/share/archon/registries/local/
```

It MUST NOT be placed in:

```text
<workspace>/.archon/
$ArchonCacheDir/
```

Therefore:

```bash
archon clean
archon cache clean
```

must not delete local published releases.

---

## Root schema

The registry root is versioned.

Conceptually:

```text
registry.toml
```

with:

```toml
schema = 1
id = "local"
```

Mutation requires a supported schema.

If the registry schema is newer than the running Archon understands, Archon must fail closed.

---

## Logical layout

Initial inspectable layout:

```text
local/
├── registry.toml
├── index/
│   ├── parse.toml
│   └── slotmap.toml
├── releases/
│   ├── parse/
│   │   └── 1.4.1/
│   │       ├── release.toml
│   │       └── source.tar
│   └── slotmap/
│       └── 0.1.1/
│           ├── release.toml
│           └── source.tar
├── .staging/
└── .locks/
```

The exact sharding/layout may evolve under a registry schema version.

No correctness rule may depend on filesystem directory enumeration order.

---

## Release directory

The immutable coordinate:

```text
(package, version)
```

maps to one release directory.

After publication:

```text
releases/<package>/<version>/
```

is immutable.

Files within it MUST NOT be updated in place to change release authority.

A release directory contains at least:

```text
release.toml
source.tar
```

The archive extension is illustrative; the archive format is schema-owned.

---

## `release.toml`

Conceptual V1 metadata:

```toml
schema = 1
registry = "local"

[package]
name = "slotmap"
namespace = "slotmap"
version = "0.1.1"

[source]
archive = "source.tar"
digest = "blake3:..."

[manifest]
digest = "blake3:..."

[release]
metadata-digest = "blake3:..."
```

Dependencies are stored as normalized records:

```toml
[[dependency]]
kind = "normal"
alias = "text"
registry = "local"
package = "text"
requirement = "^1.0"
```

If development dependencies are retained:

```toml
[[dependency]]
kind = "development"
...
```

The metadata schema must not encode live checkout paths.

---

## Source snapshot policy

The local registry stores immutable source.

Initial publishable file classes:

```text
Archon.toml
declared package source
declared development-world source, when included
README/license/documentation selected by publication policy
other explicitly publishable ordinary files
```

Always excluded:

```text
.git/
.hg/
.svn/
.archon/
target/
compiler output directories
editor swap/state files selected by policy
OS metadata selected by policy
Archon.lock by default
toolchain selection files by default
```

The exact default include set must be deterministic.

A future package `include`/`exclude` feature can refine the set only after its semantics are specified.

---

## Ordinary files only

Initial V1 source snapshots accept:

```text
directories
regular files
```

and reject:

```text
symlinks
hard-link archive aliases
device files
sockets
FIFOs
other special files
```

The filesystem walker must not follow symlinks while deciding publication contents.

This prevents source escape and platform-dependent identity.

---

## Canonical paths

Snapshot paths:

- are relative to package root;
- use `/` as canonical separator in digest/archive metadata;
- contain no `.` or `..` components after normalization;
- are valid Unicode according to the project path policy, or use an explicitly specified byte-path encoding if non-Unicode support is required later;
- never contain absolute host prefixes.

Case-collision policy must be portable.

Initial recommendation:

> Reject a candidate containing two canonical paths that collide under the portability rule selected for supported hosts.

At minimum, exact duplicate canonical paths are forbidden.

---

## Source digest

Canonical source-tree digest is computed independently of tar encoding.

Conceptual canonical stream:

```text
domain "ARCHON-SOURCE-V1"
record_count

for each record sorted by canonical path:
    path_byte_length
    path_bytes
    file_byte_length
    file_bytes
```

Use a versioned strong digest, recommended BLAKE3 for the new registry/control plane.

Do not hash:

```text
mtime
ctime
mode bits except where executable/source semantics explicitly require them
uid/gid
inode
absolute source root
filesystem enumeration order
tar block padding
compression metadata
```

If executable mode later becomes semantically relevant for published scripts, it requires a source-digest schema revision or explicitly versioned record field.

---

## Archive

`source.tar` is a deterministic storage representation.

If tar is used:

```text
sorted entries
normalized timestamps
normalized uid/gid
normalized user/group names
normalized modes
relative canonical names
regular files/directories only
```

The registry verifies source identity from canonical tree semantics, not from opaque tar bytes alone.

`ArchiveDigest` may also be recorded for storage corruption detection, but it is distinct from `SourceDigest`.

---

## Index

The index accelerates version enumeration.

Conceptual package index:

```toml
schema = 1
package = "slotmap"

[[release]]
version = "0.1.0"
source-digest = "blake3:..."
metadata-digest = "blake3:..."

[[release]]
version = "0.1.1"
source-digest = "blake3:..."
metadata-digest = "blake3:..."
```

The index is mutable derived registry structure.

It is not sole release authority.

A release missing from index may be recoverable by registry repair.

An index entry pointing to missing/conflicting release authority is corruption.

---

## Publication transaction

The local registry publishes transactionally.

For `slotmap@0.1.1`:

```text
validate registry root
    ↓
acquire coordinate publication lock
    ↓
re-check destination
    ↓
write complete candidate under .staging
    ↓
verify staged release metadata + source
    ↓
atomically publish release directory
    ↓
atomically update package index
    ↓
verify visible coordinate
    ↓
return receipt
```

Readers MUST NOT observe the index naming an incomplete release.

---

## Publication ordering

Two safe strategies exist:

### Strategy A — release first, index second

```text
publish immutable release directory
then update index
```

A crash may leave an unindexed but valid release.

Registry repair can discover it.

### Strategy B — generation-stamped registry transaction

A more elaborate transaction can atomically switch a registry-root index generation.

The initial implementation SHOULD use Strategy A because it is simpler and fail-safe: an unreachable valid release is preferable to an index authorizing absent bytes.

---

## Coordinate lock

Lock scope:

```text
RegistryPublishLock(package, version)
```

Two different package versions may publish concurrently.

The lock protects:

```text
destination conflict check
final release publication
index update for that coordinate/package
```

Package index updates also require serialization among versions of the same package or an atomic merge/CAS protocol.

Initial implementation may use a package-level index lock in addition to coordinate lock.

---

## Idempotence

If the destination exists:

1. load existing release;
2. validate it;
3. compare immutable release authority.

If identical:

```text
AlreadyPresent
```

If different:

```text
VersionConflict
```

Never overwrite.

---

## Registry source materialization

For build use, Archon may materialize a release into:

```text
$ArchonCacheDir/sources/...
```

or another reconstructable scratch location.

Materialization:

```text
read immutable source archive
    ↓
safe extraction
    ↓
compute canonical SourceDigest
    ↓
compare expected digest
    ↓
return validated source authority
```

A materialized source path is not release identity.

---

## Resolver queries

The backend supports exact and enumeration operations.

Conceptually:

```text
versions(package)
release(package, version)
materialize_source(release)
```

Version enumeration derives from the index but should be able to detect index/release inconsistency.

---

## CLI

Required initial management commands:

```bash
archon registry list
archon registry show local
archon registry path local
archon registry verify local

archon package list --registry local
archon package show slotmap --registry local
archon package show slotmap@0.1.1 --registry local
```

Because only `local` initially exists, `--registry local` may be omitted.

These commands inspect registry authority; they do not discover arbitrary path checkouts.

---

## `archon registry verify local`

Quick mode should verify:

```text
root schema/id
index syntax
release metadata syntax
index -> release existence
metadata digest fields
```

Full mode should additionally verify every release source:

```bash
archon registry verify local --full
```

including:

```text
archive extraction safety
SourceDigest
PublishedManifestDigest
ReleaseMetadataDigest
dependency metadata consistency
```

---

## Repair

Initial implementation SHOULD prefer explicit verification over automatic mutation.

A future:

```bash
archon registry repair local
```

may rebuild derived indexes from immutable release directories.

Repair MUST NOT rewrite conflicting immutable release authority automatically.

Conflicts require manual/admin intervention.

---

## Cache independence acceptance test

Required scenario:

```text
publish local:slotmap@0.1.1
build consumer successfully
delete $ArchonCacheDir
verify local registry
build consumer again
```

The second build must rematerialize/recompile from registry source and succeed.

---

## Future remote compatibility

Remote registry transports should expose the same logical release records.

A local registry release may later be exportable/uploadable without changing its package identity semantics, though the target registry identity becomes different authority unless an explicit mirroring protocol says otherwise.
