# Package Publication

**Status:** Proposed specification

This specification defines how a mutable Archon package checkout becomes an immutable package release in a registry.

The first implementation publishes only to the built-in local registry, but the publication semantics are transport-independent.

The governing rule is:

> **Publication freezes package source and publication metadata into one immutable registry release. It does not publish the mutable checkout, and it does not define the release by one compiler artifact.**

A published package release remains reconstructable after the original checkout and all compiler caches have been deleted.

---

## Publication identity

A published release is identified by:

```text
RegistryId
PackageName
PackageVersion
```

and that coordinate is permanently bound by the registry to one immutable release authority.

For example:

```text
local:slotmap@0.1.1
```

may be published exactly once with one release authority.

The release authority includes at least:

```text
canonical source snapshot
SourceDigest
published package metadata
PublishedManifestDigest
published dependency requirements
release schema
```

A compatible `.telosc` built for the current toolchain may be cached alongside or after publication, but that artifact is not the package release.

---

## `archon publish`

The initial user command is:

```bash
archon publish
```

Because the initial configured/default registry is `local`, this is equivalent to:

```bash
archon publish --registry local
```

The command publishes the current package discovered through normal Archon project discovery.

An explicit manifest should be supported consistently with other Archon commands:

```bash
archon --manifest-path /work/slotmap/Archon.toml publish
```

Publication is an Archon operation. Telos does not choose registries or write registry releases.

---

## Publication pipeline

A successful publication follows this logical pipeline:

```text
discover package
    ↓
load + validate Archon.toml
    ↓
validate publication eligibility
    ↓
resolve/validate publication dependency metadata
    ↓
enumerate publishable source files
    ↓
construct canonical source snapshot
    ↓
compute SourceDigest
    ↓
compute PublishedManifestDigest
    ↓
run required verification/build gates
    ↓
construct PublishCandidate
    ↓
registry conflict check
    ↓
transactionally publish immutable release
    ↓
optionally populate derived artifact cache
    ↓
emit publication receipt
```

No registry-visible mutation occurs before the registry transaction.

---

## Publication eligibility

The package MUST have:

```text
valid package name
valid package version
valid namespace
valid production package model
valid dependency declarations
a publishable source snapshot
```

The package version being published is the exact version declared by the package manifest unless a future explicit release-preparation command changes the manifest beforehand.

`archon publish` MUST NOT silently invent or bump a package version.

---

## Path dependencies

### PUBPKG-I1 — mutable path authority is not publishable dependency authority

A registry release MUST NOT publish a dependency requirement that means:

```text
use ../some-mutable-checkout
```

Therefore a production `[dependencies]` entry whose authority is only a path dependency makes the package ineligible for registry publication.

Example:

```toml
[dependencies]
parse = { path = "../parse" }
```

must fail publication unless a future explicit manifest form identifies both:

```text
development path override
published registry requirement
```

as separate authorities.

Archon MUST NOT guess that a path dependency named `parse` means:

```text
local:parse@whatever-version-happens-to-be-in-that-directory
```

and silently rewrite it.

The failure should explain the required registry dependency declaration.

### Development path dependencies

Development dependencies are not part of the consumer's normal dependency surface, but if their declarations are retained in the published source snapshot they still contain mutable host-specific authority.

Initial policy SHOULD reject path dependencies in `[dev-dependencies]` as well for a publishable package source release.

This keeps a published source release self-describing and portable.

A later policy may explicitly exclude development dependency declarations from published package metadata or define a development-source override model.

---

## Registry dependencies

Registry dependencies remain requirements, not exact graph locks.

Example:

```toml
[dependencies]
text = "^1.2"
```

publishes the requirement:

```text
package = text
requirement = ^1.2
registry = local
```

or the selected/configured registry identity if multiple registries are later supported.

A package release does not universally pin the exact transitive version selected by the publisher's current application/workspace lockfile.

Consumers solve the dependency graph and record exact selections in their own `Archon.lock`.

---

## Dependency aliases

Aliases are part of the published package's import surface.

For:

```toml
[dependencies]
parser = { package = "parse", version = "^1.4" }
```

the published dependency metadata retains:

```text
alias = parser
package = parse
requirement = ^1.4
registry = local
```

Publication MUST NOT normalize away the alias.

---

## Source snapshot

Publication copies package files into registry-owned immutable source authority.

The release MUST remain unchanged after the publisher:

```text
edits the checkout
switches branches
moves the checkout
deletes the checkout
deletes .archon
deletes the global compiler cache
```

The snapshot is specified in detail by the local registry and source-snapshot implementation specifications.

At minimum it includes:

```text
Archon.toml
production source
declared development target source when included by policy
selected package documentation/license files
```

and excludes host/generated state.

---

## `SourceDigest`

`SourceDigest` identifies the canonical published file tree.

It is content-sensitive to:

```text
canonical relative path
file bytes
```

and insensitive to:

```text
absolute checkout path
file enumeration order
mtime/ctime
inode
UID/GID
temporary directory
archive compression
process state
```

If the published `Archon.toml` bytes change—even only formatting—`SourceDigest` may change because the exact source release changed.

This is intentional: `SourceDigest` is exact source provenance, not only semantic manifest identity.

---

## `PublishedManifestDigest`

Publication also computes a normalized digest of publication-relevant manifest semantics.

It includes at least:

```text
package identity
namespace
version
production target declarations relevant to the source release
normalized normal dependency requirements
normalized development dependency metadata if retained
publish-relevant package metadata
future publish include/exclude policy where semantically relevant
```

It excludes:

```text
filesystem absolute path
checkout location
project-local cache paths
toolchain selection
current lockfile solution
default-run if it is not release-semantic
output formatting
```

The exact field classification must be specified with the package-manifest implementation.

This digest allows the registry to validate that normalized release metadata corresponds to the included manifest without using raw TOML formatting as resolver metadata.

---

## `Archon.lock`

The root workspace lockfile is not package release authority.

By default:

```text
Archon.lock
```

MUST NOT be included in the canonical package release snapshot.

The package publishes dependency requirements; the consumer obtains its own exact resolution.

If applications later need an explicitly locked application-release mode, that is a separate publication mode and must not silently change library release semantics.

---

## Verification gates

Initial `archon publish` SHOULD be strict.

At minimum it must prove:

```text
manifest/package validity
source snapshot validity
publication dependency eligibility
production package can be checked/built under the selected toolchain
package artifact can be produced and validated
```

The initial implementation SHOULD also run package tests by default where the declared test environment is valid and self-contained.

If test execution is deferred from the first implementation, the command must report exactly which publication gates were run; documentation must not imply tests were certified.

A stable future remote registry may impose stronger server-side gates without changing local candidate identity.

---

## `--dry-run`

Archon MUST support:

```bash
archon publish --dry-run
```

Dry run performs all practical non-mutating preparation and reports:

```text
registry
package
version
namespace
files included
files excluded
source size/count
SourceDigest
PublishedManifestDigest
published dependency requirements
verification gates
whether the coordinate already exists
whether an identical release already exists
whether publication would conflict
derived current-toolchain artifact status, if built
```

Dry run MUST NOT:

```text
publish a release
update the registry index
change Archon.lock solely for publication
move a toolchain channel
```

If verification requires compilation, generated build/cache state may be created under normal build-cache semantics; this is not registry publication.

---

## File visibility preview

Because source snapshot mistakes are expensive once a version is immutable, dry run SHOULD make file selection inspectable.

A verbose mode may show:

```text
included:
  Archon.toml
  src/package.ph
  src/map.ph
  LICENSE
  README.md

excluded:
  .git/...
  .archon/...
  target/...
```

A future:

```bash
archon package files
```

may expose the same selection model independently.

---

## Publication conflicts

### Identical release

If:

```text
registry/package/version
SourceDigest
PublishedManifestDigest
normalized release metadata
```

are identical to the existing immutable release, publication MAY return idempotent success:

```text
already published
```

The release must not be rewritten.

### Conflicting release

If the coordinate already exists with different immutable authority, fail:

```text
error[registry.publish.version_conflict]
```

The user must choose another version.

No force-overwrite option is permitted for immutable releases.

---

## Publication receipt

Successful publication returns structured information conceptually equivalent to:

```text
registry
package
version
SourceDigest
PublishedManifestDigest
release metadata digest
publication disposition:
    Published | AlreadyPresent
derived artifact cache result, if applicable
```

Human output is a rendering of this receipt.

---

## Derived compiler artifact

After the registry release is successfully published, Archon MAY ensure a `.telosc` artifact exists for the selected exact toolchain generation.

That artifact belongs to the global immutable build cache, not the release directory.

Conceptually:

```text
local:slotmap@0.1.1
    source digest S
        │
        ├── toolchain G1 -> artifact A
        └── toolchain G2 -> artifact B
```

Deleting both A and B must not damage `local:slotmap@0.1.1`.

They can be reconstructed from source S.

---

## Publication does not mutate source

`archon publish` MUST NOT:

```text
rewrite package version
rewrite dependency requirements
rewrite source files
delete development files
```

without an explicit separately documented preparation command.

It reads and freezes authority.

---

## Publication diagnostics

Failures should be actionable and structured.

Important codes include:

```text
package.publish.path_dependency
package.publish.invalid_source_file
package.publish.source_escape
package.publish.verification_failed
package.publish.manifest_changed_during_publish
registry.publish.version_conflict
registry.publish.integrity_error
```

Diagnostics and visual rendering are governed by the toolchain diagnostics specification.

---

## Future remote registries

A remote registry receives the same conceptual `PublishCandidate`.

Local publication:

```text
PublishCandidate -> LocalRegistry
```

Future remote publication:

```text
PublishCandidate -> RemoteRegistryTransport
```

The candidate semantics remain the same.

Authentication, upload sessions, signing, moderation, and server-side policy are transport/policy extensions, not a second package-release identity model.
