# Build Identity and Global Artifact Cache Implementation Specification

**Status:** Proposed implementation specification
**Product contracts:** [`builds-artifacts-and-caches.md`](../../specs/toolchain/builds-artifacts-and-caches.md), [`incremental-compilation.md`](../../specs/toolchain/incremental-compilation.md)

This document defines package-level request identity and the global immutable
artifact cache. The global cache is separate from registry source
materialization and package-local compiler state.

## Current implementation boundaries

The current tree has three related but distinct mechanisms:

1. `archon/src/cache.rs` implements an authenticated source materialization
   cache for exact registry releases. It is rooted under a caller-provided
   package/workspace `.telos` directory and does not store global package
   `.telosc` build results.
2. `telos-core/src/incremental/` implements package-local generations,
   content-addressed artifact objects, a current pointer, local indexes, and
   previous-generation reuse under `<package>/.telos/`.
3. `GenerationManifest::build_key` identifies that local incremental
   generation. It is not yet the versioned cross-project `PackageBuildKeyV1`
   whose authority includes the selected installed toolchain generation and
   all Archon resolution inputs.

Do not describe the source cache as a package-artifact CAS. Do not describe
package-local generation reuse as cross-workspace cache reuse.

## Build request identity

Archon owns a canonical `PackageBuildKeyV1` projection derived from the
validated resolved build plan. It must include all inputs that can affect the
package artifact, at minimum:

```text
schema/domain version
canonical package manifest fingerprint
package source digest
exact toolchain generation digest
Universe artifact digest
ordered target/profile and compile-affecting options
exact direct dependency artifact digests and interface digests
relevant build action/overlay identity
```

The exact toolchain generation digest binds producer provenance. The
compatibility identity is a separate early-rejection aid and cannot authorize
artifact loading. Any option omitted from the key must be proven not to affect
the artifact.

Encoding must be versioned, domain-separated, canonical, and independent of
filesystem absolute paths, timestamps, Rust `Debug`, process IDs, unordered
map iteration, and transient compiler IDs. A schema change that alters key
meaning increments the key version.

## Store and index

Use the host-path provider from `host-paths.md`:

```text
ArchonCacheDir/
├── objects/<digest-prefix>/<artifact-digest>
├── indexes/<schema>/<build-key> -> artifact-digest
└── staging/<opaque-transaction>/
```

The physical index/database format remains an implementation choice. Indexes
are disposable; object bytes are immutable after atomic publication. A
project-local reference may accelerate lookup, but cannot become the only
authority for registry releases, installed toolchains, or package source.

Publish an object by writing and syncing a same-filesystem staging file,
computing and validating its digest, then atomically installing it at the
content-addressed path. Existing identical bytes are idempotent. A digest
collision or corrupt existing object is a typed integrity error, not an
overwrite.

## Lookup and validation

Lookup proceeds from the exact BuildKey to an artifact digest, then reads the
object and validates its digest, container, compatibility, and composition
against the current plan. Cache metadata alone never authorizes an artifact.

Represent outcomes with typed records, including at least:

```text
Hit(artifact digest)
Miss(no entry)
Miss(index invalid)
Miss(object missing)
Miss(object digest mismatch)
Miss(artifact validation failure)
Miss(compatibility mismatch)
```

If authoritative registry source is available, an invalid cache object may be
evicted and rebuilt. Registry corruption remains a registry error. A missing
cache entry causes compilation from resolved source; it must not change the
resolved plan.

## Concurrency and deletion

Concurrent publication of the same key must converge on one immutable object
and one valid index record. Lock granularity and index storage are mechanical
choices, but lock ordering must be fixed and readers must never observe a
partially written object.

Deleting the global cache may require recompilation. It must not delete or
invalidate `Archon.lock`, registry source releases, installed toolchains, or
workspace source. Deleting package-local `.telos/` must not delete global
cache objects.

## CLI integration

The implementation plan assigns lookup and decision data to typed Archon
services before adding:

```text
archon cache stats|verify|clean
archon explain build
build --explain
```

The explanation uses stored typed hit/miss and build-disposition facts. It
must not parse log strings or run a build solely to fabricate a prior reason.

## Completion evidence

The package-artifact cache slice is complete when identical requests across
projects reuse the same validated immutable artifact, every build-affecting
input class invalidates the key, corruption recovers only through source
authority, publication is atomic under concurrent requests, and deleting the
cache preserves toolchain/registry authority. Current source supplies the
package-local portion only; the global CAS and Archon cache/explain control
plane are not present.
