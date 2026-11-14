# Telos Package Registry

**Status:** Proposed consolidated specification

This specification defines the transport-independent registry authority model used by Archon.

The first concrete backend is the built-in local registry.

The governing rule is:

> **A registry owns immutable package releases. A package release is immutable source and published dependency authority; compiler artifacts are derived products.**

---

## Registry identity

Every registry has a stable logical:

```text
RegistryId
```

Initial:

```text
local
```

Future examples may include:

```text
official
company
experimental
```

Registry origin is part of package authority.

These are distinct authorities:

```text
local:parse@1.4.1
official:parse@1.4.1
```

even if their source bytes happen to match.

Archon MUST NOT silently substitute one registry for another.

---

## Release coordinate

The human coordinate is:

```text
RegistryId : PackageName @ PackageVersion
```

Example:

```text
local:parse@1.4.1
```

Once published, the coordinate binds exactly one release authority.

A release includes:

```text
package identity
namespace
version
SourceDigest
PublishedManifestDigest
canonical source snapshot
normalized dependency requirements
release metadata/schema
```

The exact source digest is recorded in lockfiles and resolver authority.

---

## Immutable source authority

The registry must retain enough data to reconstruct the release after all disposable caches are removed.

At minimum:

```text
release metadata
published manifest/source snapshot
SourceDigest
PublishedManifestDigest
dependency requirements
```

The release must not point back to a mutable checkout as its sole source.

---

## Derived artifacts

A registry release may have zero, one, or many compatible compiler artifacts.

For example:

```text
parse@1.4.1 source S
├── toolchain generation G1 -> artifact A
└── toolchain generation G2 -> artifact B
```

The registry may expose artifact hints, but:

```text
A != release authority
B != release authority
```

Artifacts belong to build/cache infrastructure unless a future registry explicitly stores them as optional derived mirrors.

A missing compatible artifact causes rebuild from source, not release disappearance.

---

## Dependency classes

Archon recognizes two initial authority classes:

```text
Path dependency
Registry dependency
```

A path dependency is mutable development source.

A registry dependency is a version requirement against immutable published releases.

The classes are not interchangeable.

Registry resolution must never search arbitrary paths.

Path resolution must never silently select a same-named registry release.

---

## Registry dependency record

Published dependency metadata conceptually contains:

```text
alias
registry
package
version requirement
dependency kind
```

Example:

```text
alias       parser
registry    local
package     parse
requirement ^1.4
kind        normal
```

Development dependency metadata, if retained in releases, remains classified separately.

---

## Version requirements

Requirements use one well-defined SemVer implementation.

Initial forms include:

```text
1.2
^1.2
~1.2.3
=1.2.4
```

Pre-release behavior follows the chosen SemVer library's documented semantics.

Archon MUST NOT implement a second approximate version parser in registry code.

---

## Resolver boundary

The registry backend supplies release facts.

Archon owns graph resolution.

```text
manifest requirements
    ↓
Archon resolver
    ↓ query registry backend(s)
available releases + metadata
    ↓
graph-wide exact solution
    ↓
Archon.lock
    ↓
ResolvedBuildPlan
```

A registry backend MUST NOT recursively choose hidden transitive versions.

---

## Lockfile authority

For every registry package, `Archon.lock` pins at least:

```text
RegistryId
PackageName
exact PackageVersion
SourceDigest
resolved dependency edges
```

The lockfile SHOULD also record enough release metadata identity to detect registry corruption or coordinate rebinding.

The lockfile does not fundamentally define the package release by a `.telosc` digest.

Compiler-artifact selection is derived build state.

---

## Release metadata versus source archive

The registry may maintain:

```text
release metadata
source archive
resolver index
```

These have different roles.

### Release metadata

Immutable normalized authority describing the published coordinate.

### Source archive

Storage/transport representation of canonical source.

### Resolver index

Mutable acceleration structure derived from published releases.

If the index disagrees with immutable release records, the registry is corrupt.

The index is never sole authority.

---

## Release metadata digest

Each immutable release SHOULD have a digest over its normalized release metadata.

Call it conceptually:

```text
ReleaseMetadataDigest
```

It binds:

```text
registry schema
package identity/version
namespace
SourceDigest
PublishedManifestDigest
normalized dependency metadata
source archive format/version
other immutable release-authority fields
```

It excludes mutable registry administration data such as:

```text
index location
local filesystem path
last verification time
cache hints
```

This gives the registry a compact self-consistency check.

---

## Registry backend contract

A registry backend must support conceptually:

```text
list package versions
load exact release metadata
materialize exact source
publish candidate
verify registry/release
```

Future remote backends may additionally support:

```text
authentication
network fetch
upload
yanking
search
```

but must preserve the same immutable release semantics.

---

## Publication

Package publication semantics are specified by `package-publication.md`.

A registry receives a prepared immutable candidate and owns:

```text
coordinate conflict detection
durable immutable storage
index publication
transactional visibility
verification
```

It does not decide what source files belong to the package by independently walking the checkout.

Archon prepares the candidate.

---

## Source materialization

When a consumer needs source:

```text
ExactReleaseAuthority
    ↓
registry materialization
    ↓
validated immutable source tree
```

The materialized directory is cache/scratch, not new package identity.

Moving it does not change release identity.

The source materializer must verify `SourceDigest`.

---

## Registry verification

A registry verification operation should prove:

```text
registry schema supported
registry id matches expected id
every index entry names an existing release
every release has valid metadata
every source archive/materialization matches SourceDigest
PublishedManifestDigest matches normalized included manifest semantics
release metadata digest matches
no duplicate coordinate has conflicting authority
```

Expensive full-source verification may be optional in a quick mode but must be available.

---

## Corruption behavior

Registry corruption is not a cache miss.

If immutable release authority is missing or contradictory:

```text
fail
```

Do not silently substitute:

```text
current path checkout
different registry
same-name package
cached artifact without release authorization
```

A compatible cached artifact may still exist physically, but Archon must not use it as authorization for a release whose registry authority is corrupt/missing.

---

## Yanking

Yanking may be added later as mutable registry metadata.

A yank does not modify release bytes.

It changes candidate-selection policy for new resolution.

Existing lockfiles may remain able to use a yanked exact release according to future policy.

Initial local registry does not require yanking.

---

## Deletion

Immutable published releases should not have an ordinary user-facing delete operation in the initial registry.

If administrative deletion is introduced, it is explicit destructive registry administration and may leave existing locks unresolved.

It is never cache cleanup.

---

## Registry independence from toolchain

A registry release is not bound to the toolchain used when it was published.

Publication may verify/build under one selected toolchain, but the release remains source authority.

A later toolchain can rebuild the same release when source/language compatibility permits.

---

## Non-goals

This specification does not define:

```text
remote search protocol
authentication
accounts
package ownership
signatures
mirrors
remote artifact cache
centralized moderation
```

Those are future registry/transport concerns.
