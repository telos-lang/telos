# Registry and Package Publication Verification

**Status:** Proposed implementation verification specification

This document defines the acceptance matrix for Slice 2.

Verification must prove authority, immutability, portability, crash behavior, and compiler integration—not merely successful filesystem writes.

---

## Gate: empty registry bootstrap

From isolated host paths:

```text
no registries/local directory
```

Run first local publication.

Prove:

```text
root created
registry.toml valid
release published
index valid
package show succeeds
registry verify --full succeeds
```

No unrelated global directories are created unnecessarily.

---

## Gate: immutable publication

Publish:

```text
A@1.0.0 source S1
```

Then attempt:

```text
A@1.0.0 source S2
```

Expected:

```text
VersionConflict
S1 unchanged
index unchanged
S2 absent from final releases
```

No overwrite option.

---

## Gate: idempotent publication

Publish identical candidate twice.

Expected second disposition:

```text
AlreadyPresent
```

No archive/metadata rewrite required.

Exact release digests remain unchanged.

---

## Gate: source checkout independence

Publish package.

Then:

```text
edit checkout
move checkout
delete checkout
```

Materialize exact registry release and verify same `SourceDigest`.

---

## Gate: cache independence

Publish A.

Build consumer B using A.

Delete:

```text
$ArchonCacheDir
```

Then:

```text
archon registry verify local --full
archon build B
```

Expected:

- local release survives;
- source rematerializes;
- compatible package artifact is rebuilt;
- consumer succeeds.

---

## Gate: path dependencies

Cases:

```text
normal path dependency
development path dependency
alias to path dependency
absolute path dependency
relative path dependency
```

All V1 publication attempts reject with typed publication eligibility errors.

No candidate reaches registry backend.

---

## Gate: registry dependencies

Publish dependency D first.

Publish A requiring:

```text
D ^1.0
```

Verify A release stores requirement, not publisher's exact resolved D version as universal release dependency.

Build a consumer under a later compatible D release and prove normal graph resolution can choose according to lock/update policy.

---

## Gate: alias preservation

Manifest:

```toml
parser = { package = "parse", version = "^1.2" }
```

Release metadata retains:

```text
alias parser
package parse
```

Materialized published manifest still contains equivalent declaration.

---

## Gate: source digest portability

Create same package tree at two absolute paths.

Normalize file mtimes differently.

Create files in different order.

Expected:

```text
SourceDigest equal
```

Archive semantic contents equal.

If archive bytes are specified deterministic V1, archive digest also equal.

---

## Gate: source sensitivity

Independently mutate:

```text
file contents
file path
Archon.toml formatting
Archon.toml dependency requirement
package README included in policy
```

Expected:

- every included raw-byte/path change affects `SourceDigest`;
- manifest formatting-only change does not affect `PublishedManifestDigest`;
- semantic manifest change affects `PublishedManifestDigest`.

---

## Gate: unsafe source

Reject:

```text
symlink inside package
symlink escaping package
FIFO/special file
canonical duplicate path
path traversal archive
absolute archive path
duplicate archive entry
```

No final release.

---

## Gate: active source mutation

Use synchronization/failpoint to modify a file while snapshot is being copied.

Expected:

```text
SourceChanged
```

or a deterministic retry policy if implemented.

Never publish mixed bytes.

---

## Gate: build verification

Introduce package semantic error.

`archon publish` fails before registry mutation.

Fix error.

Publish succeeds.

Then corrupt generated candidate artifact/cache object and prove registry source release itself remains valid.

---

## Gate: dry run

Before state:

```text
registry has no A@1.0.0
```

Run:

```bash
archon publish --dry-run
```

Verify report contains:

```text
coordinate
file preview
digests
dependencies
verification outcome
Vacant conflict state
```

After state still has no A@1.0.0.

Repeat after actual publication; dry run reports `IdenticalExisting`.

Change source without version bump; dry run reports conflict.

---

## Gate: publication crash matrix

For each failpoint:

```text
after staging archive
after staging metadata
after staged verify
after final release rename
before index replacement
after index replacement
```

Kill/abort operation.

Then:

```text
registry verify
retry publish
```

Allowed durable states:

```text
no release
or complete release
```

A complete release may be temporarily unindexed after crash; verification must identify it.

Forbidden:

```text
index authorizes missing release
partial final release
existing release overwritten
```

---

## Gate: concurrent publication

### Same coordinate, same candidate

Two processes publish identical A@1.0.0.

Expected:

```text
one Published
one AlreadyPresent
```

or equivalent deterministic dispositions.

### Same coordinate, different candidate

Exactly one authority may win if coordinate was initially absent; other receives conflict.

No mixed archive/metadata.

### Different versions same package

Both may succeed; final package index contains both sorted versions.

### Different packages

May proceed concurrently.

---

## Gate: corruption classification

Corrupt independently:

```text
registry.toml
package index
release.toml
source archive
metadata digest
source digest
manifest digest
```

Expected distinct structured findings.

No corruption is silently converted to package-not-found or cache miss when immutable authority physically exists but fails validation.

---

## Gate: index repairability

Create valid release then remove its index entry.

Quick verify reports unindexed release.

Future/implemented repair reconstructs index without changing release bytes.

Create index entry for missing release.

Verify reports dangling index; repair removes/rebuilds derived index if policy allows.

---

## Gate: compiler build-plan authority

Resolve registry package and construct `ResolvedBuildPlan`.

Prove `PackageOrigin::Registry` contains:

```text
registry = local
source_digest = exact published SourceDigest
```

Wrong source digest must fail plan/artifact authorization.

This test connects Archon's new registry resolution to existing core toolchain validation.

---

## Gate: deletion boundaries

After publishing:

```bash
archon clean
archon cache clean
```

release remains.

Toolchain uninstall unrelated to registry also leaves release.

Only explicit registry administration may remove release authority.

---

## Gate: observability

Required command surfaces:

```bash
archon registry list
archon registry show local
archon registry path local
archon registry verify local
archon package list
archon package show A
archon package show A@1.0.0
archon publish --dry-run
```

Human output must not require reading internal TOML manually.

Structured output can be added with the general diagnostics/observability slice but domain report values must already exist.

---

## Focused test organization

Recommended test groups:

```text
archon::registry::source_snapshot
archon::registry::local
archon::publish
archon::resolver::registry
archon integration vertical registry tests
phalcom-core build-plan registry authority tests
```

Avoid one giant end-to-end test as sole evidence.

---

## Slice acceptance

Slice 2 is implementation-complete only when this scenario passes:

```text
1. publish library `keys@0.1.0` to local registry
2. publish `slotmap@0.1.0` requiring `keys`
3. create consumer using registry `slotmap`
4. resolve exact releases into Archon.lock
5. build dependencies to `.telosc`
6. run/check consumer successfully
7. delete global cache
8. rebuild successfully from registry source snapshots
9. modify original keys/slotmap checkouts
10. prove published 0.1.0 releases remain unchanged
11. attempted same-version changed republish fails
12. publish 0.1.1 and update consumer deliberately
```

That proves the local registry is real immutable package authority rather than a path-dependency convenience layer.
