# Toolchain Publication Implementation Specification

**Status:** Proposed

**Product contract:** [`docs/specs/toolchain/toolchain-publication.md`](../../specs/toolchain/toolchain-publication.md)

This document defines the implementation of local toolchain candidate construction, verification, atomic installation, and optional channel promotion.

## Current source slice

`tools/xtask/src/main.rs` already implements an early `publish-local` path. It
builds release Archon/Telos binaries, stages them with a validated Universe,
creates `toolchain.toml` and a `telos-toolchain-info` generation manifest,
then renames the staged directory to `<toolchains-dir>/<version>/<host>`.
The manifest binds the exact component bytes, Universe, compatibility
digest, host, source revision, and version. `telos-toolchain-info` validates
the manifest and component paths, but Archon's current `Toolchain::load`
does not call that validator. Its current compatibility digest also uses the
old executable ABI projection documented in
[`toolchain-compatibility.md`](toolchain-compatibility.md).

The current command parses the version as SemVer but does not enforce the
proposed publication-class grammar. It records the Git revision but does not
detect dirty source state or calculate the specified dirty source fingerprint.
It also lacks channel promotion and dry-run support. Integrate this publisher
with the planned shared toolchain authority path; do not add a second durable
manifest schema or competing publisher.

---

## Ownership

Publication is split between:

```text
repository release orchestration
```

and:

```text
generic installed-toolchain publication
```

### Repository `xtask`

Owns:

```text
cargo/Rust workspace build
release profile selection
source revision capture
dirty-tree detection
Universe build/bootstrap invocation
test/canary orchestration
candidate component paths
```

### Shared toolchain library

Owns:

```text
candidate manifest construction
component hashing
Universe validation
compatibility derivation
generation derivation
staging layout
publication lock
atomic install
channel promotion primitive
publication receipt
```

The `xtask` MUST NOT manually copy into final toolchain directories using its own ad hoc layout.

---

## Proposed command surface

```bash
cargo xtask toolchain build --version <VERSION>
cargo xtask toolchain verify <CANDIDATE>
cargo xtask toolchain publish-local --version <VERSION>
cargo xtask toolchain publish-local --nightly
```

Options:

```text
--dry-run
--promote stable|nightly
--host <HOST>            # normally inferred; cross-publish only if supported
--allow-dirty            # local development only
```

Stable promotion rejects `--allow-dirty`.

---

## Candidate state machine

Use explicit state transitions.

```text
CandidateInputs
    ↓ assemble/build
UnverifiedCandidate
    ↓ verify
VerifiedCandidate
    ↓ publish
PublishedToolchainReceipt
```

Only `VerifiedCandidate` may be passed to the final publisher API.

This avoids APIs shaped like:

```rust
publish(path: &Path)
```

where callers can bypass mandatory validation accidentally.

---

## Candidate directory

Repository build output SHOULD remain separate from the durable toolchain store until verification.

Example:

```text
target/archon-toolchain/
└── <version>-<host>/
    ├── candidate.toml
    ├── bin/
    └── lib/
```

This is not installed authority.

The final publisher copies/materializes it into a staging directory under the durable store so the final rename stays within one filesystem.

---

## Cross-filesystem atomicity

A rename from repository `target/` into `~/.local/share/...` may cross filesystems and is not reliably atomic.

Therefore:

```text
candidate build output
    ↓
copy/materialize into
$ArchonDataDir/toolchains/.staging/<uuid>
    ↓
verify staged bytes again or verify during copy with final digest
    ↓
atomic rename inside $ArchonDataDir/toolchains
```

This is mandatory.

---

## Toolchain store API

Conceptually:

```rust
pub struct ToolchainStore {
    paths: ToolchainStorePaths,
}

impl ToolchainStore {
    pub fn list(&self) -> Result<Vec<InstalledToolchainSummary>, ToolchainStoreError>;

    pub fn load(
        &self,
        version: &ToolchainVersion,
        host: &HostTriple,
    ) -> Result<ValidatedInstalledToolchain, ToolchainStoreError>;

    pub fn publish(
        &self,
        candidate: VerifiedToolchainCandidate,
    ) -> Result<PublishedToolchainReceipt, ToolchainPublicationError>;
}
```

`publish` is idempotent only for identical generation identity.

---

## Toolchain manifest schema

Define a versioned durable schema.

Illustrative:

```toml
schema = 1

[toolchain]
version = "0.4.0"
host = "aarch64-apple-darwin"

[provenance]
revision = "a563731a..."
dirty = false
source_snapshot_digest = "blake3:..." # required when dirty

[components]
archon = "bin/archon"
telos = "bin/telos"
universe = "lib/telos/universe.telosc"

[digests]
archon = "blake3:..."
telos = "blake3:..."
universe = "blake3:..."
compatibility = "blake3:..."
generation = "blake3:..."

[compatibility]
schema = 1
container_schema = 2
minimum_reader_schema = 2
semantic_model_version =  ...
stable_identity_schema = 1
module_semantic_abi = ...
semantic_artifact_abi = ...
query_fingerprint_abi = 4
native_surface_schema_version = ...
native_catalog_fingerprint = "..."
type_metadata_schema_version = ...
executable_abi = ...
```

Whether compatibility fields are duplicated alongside the digest is an implementation choice. Keeping them aids diagnostics and offline inspection, but load must derive/verify them.

---

## Component digest algorithm

Select one strong content digest for toolchain components.

If BLAKE3 is adopted:

```text
BLAKE3(file bytes)
```

with canonical lowercase hex in textual manifests.

Do not reuse `.telosc` `ArtifactDigest` semantics for arbitrary executable files unless the type explicitly represents generic bytes. Keep type distinctions even if both are 32-byte digests.

---

## Candidate verification gates

Shared verifier:

### Manifest/layout

- required components present;
- component paths relative and confined;
- no duplicate component aliases;
- supported manifest schema.

### Binaries

At minimum:

- regular file;
- executable on Unix;
- digest computed;
- host architecture/format check if practical.

Repository publication additionally runs binaries for smoke checks.

### Universe

- read bounded bytes;
- parse `.telosc`;
- validate required Universe package identity;
- validate required compiler-image capabilities;
- compute artifact digest;
- derive compatibility inputs.

### Identity

- derive compatibility identity;
- derive generation identity;
- ensure candidate version/host matches manifest.

### Policy

Channel-specific publication policy is applied by release orchestration before promotion.

---

## Universe provenance

Do not merely copy whichever `universe.telosc` happens to be newest in `artifacts/`.

Repository release automation must explicitly name the candidate Universe produced/selected for this publication.

Stable publication should record:

```text
source revision
Universe artifact digest
```

and run source-free canaries against the candidate.

---

## Locking

Before final destination conflict check/publish:

```text
ToolchainPublishLock(version, host)
```

The lock protects:

```text
destination existence check
identical/conflict comparison
final rename
```

Different versions may publish concurrently.

---

## Staging

Under:

```text
$ArchonDataDir/toolchains/.staging/
```

Use a unique opaque directory name.

The staging manifest MAY include operation metadata for cleanup, but that metadata is not copied into canonical generation identity unless explicitly part of the final manifest.

Staging is never enumerated by normal toolchain selection.

---

## Final publication

Algorithm:

```text
acquire publish lock
    ↓
if destination exists:
    load/validate existing
    compare generation identity
      same -> idempotent receipt
      different -> VersionConflict
else:
    ensure parent <version> exists
    atomic rename staged host directory -> destination
    load destination through ordinary loader
    return receipt
```

If post-rename ordinary loading unexpectedly fails, mark this as a publication integrity incident. The implementation may quarantine/remove the just-created generation while holding the lock if it can prove no successful publication receipt escaped.

Prefer proving staged bytes with the same loader before rename to make post-rename failure unreachable except filesystem corruption/race.

---

## Channel promotion

`--promote` runs only after `publish` returns a successful exact receipt.

Algorithm:

```text
published exact generation
    ↓
validate channel policy
    ↓
acquire ToolchainChannelLock(channel)
    ↓
read current record
    ↓
atomic write replacement
    ↓
return promotion receipt
```

Promotion failure does not roll back a valid exact generation.

This preserves simple authority semantics.

---

## Nightly version generation

`--nightly` needs deterministic source-derived naming.

Inputs:

```text
base version from repository release metadata
UTC build date
Git revision
clean/dirty source state
dirty source-snapshot digest, when applicable
```

Recommended clean nightly:

```text
0.5.0-nightly.20261025.ra563731a
```

For an explicitly allowed dirty developer build:

```text
0.5.0-dev.20261025.ra563731a.dirty.h<fingerprint-prefix>
```

Do not publish a dirty build under the clean nightly exact version.

---

## Source state and dirty fingerprint

Conceptually:

```rust
pub enum RepositorySourceState {
    Clean { revision: GitRevision },
    Dirty {
        revision: GitRevision,
        tree_fingerprint: ContentDigest,
    },
}
```

For V1, calculate the dirty fingerprint from the complete candidate source
tree, not from the text output of `git status`. Walk the repository root
without following symlinks; reject symlinks and special files in the candidate
source tree. Exclude `.git`, `target`, and `.telos` directories at any depth.
The candidate output stays under `target/archon-toolchain/` as specified
above. Include all other regular files, including hidden files and untracked
files. This
conservative scope can make a documentation-only edit change a local dev
version; it cannot make two different candidate source trees share a dirty
version prefix by omission.

Normalize each relative path to UTF-8 with `/` separators, sort paths by
their UTF-8 bytes, then hash the domain tag and each path/content length as
unsigned 64-bit little-endian integers followed by the path and content bytes
using BLAKE3. The domain is
`telos.toolchain.source-snapshot.v1`. Store the full digest in the candidate
manifest and use its first twelve lowercase hexadecimal characters after
`h` in the version. The date is UTC. The source revision uses the `r` prefix
required by the product version grammar.

The source-snapshot digest identifies build inputs; the installed generation
digest remains the authority for the actual published component bytes.

Do not use absolute repository path.

---

## Publication receipt

Conceptual:

```rust
pub struct PublishedToolchainReceipt {
    pub version: ToolchainVersion,
    pub host: HostTriple,
    pub generation: ToolchainGenerationDigest,
    pub compatibility: ToolchainCompatibilityDigest,
    pub universe: ArtifactDigest,
    pub path: PathBuf,
    pub disposition: PublicationDisposition,
}

pub enum PublicationDisposition {
    Published,
    AlreadyPresent,
}
```

Promotion adds a separate structured receipt.

---

## Dry run

Dry run should execute all non-destructive discovery/derivation possible.

It may build/verify candidate components depending on command semantics, but it MUST NOT:

```text
write final installed generation
change stable/nightly
change user default
```

The output should state clearly whether expensive build steps were actually performed.

---

## Abandoned staging cleanup

A later publication may inspect `.staging`.

Cleanup requirements:

- never delete final generations;
- only delete recognized staging entries;
- avoid deleting staging currently owned by another live publisher;
- use age/lock ownership or operation marker as appropriate.

Provide a separate explicit repair/cleanup command if automatic cleanup cannot be made safe.

---

## Failure injection tests

Publication must have failpoint tests around:

```text
before staging copy
mid component copy
after staging manifest write
after verification
before final rename
after final rename before receipt
before channel update
mid channel temp write
before channel atomic replacement
```

At every point, readers see either:

```text
no new generation
```

or:

```text
complete valid generation
```

Never partial final authority.

---

## Installed-path canary

After candidate verification, test the installed layout—not only repository paths.

Suggested acceptance canary:

```text
select exact version through ToolchainStore
load Universe from manifest-relative path
invoke exact telos --version/verify
compile or load a minimal source-free package over the Universe
```

The precise canary should be cheap enough for local publication while still proving layout correctness.

---

## Future GitHub release integration

The eventual remote publisher produces an archive of a verified candidate plus release metadata.

The remote installer:

```text
download
verify transport/signature/digest
extract to local staging
run same candidate verifier
run same ToolchainStore::publish
```

No remote-only installed layout is permitted.
