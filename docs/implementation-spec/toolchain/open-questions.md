# Toolchain Open Questions and Deferred Decisions

**Status:** Active decision register

This document records questions that should remain explicit rather than becoming accidental implementation behavior.

Items may be closed by accepted specification amendments. Deferred remote features do not block the local-first architecture unless stated.

---

## Project toolchain selection filename

Candidate:

```text
Archon.toolchain.toml
```

Alternatives:

```text
toolchain.toml
toolchain field in Archon.toml
```

Current recommendation remains a dedicated project-level selector file so package publication metadata does not inherit development toolchain selection.

Decision required before proxy implementation stabilizes.

---

## macOS path convention

Slice 1 recommends consistent Unix-style developer paths:

```text
~/.local/share/archon
~/.cache/archon
~/.config/archon
~/.local/state/archon
```

Earlier repository docs used:

```text
~/Library/Application Support/Archon
```

for macOS durable data.

A final policy must be consciously ratified.

Criteria:

```text
cross-platform developer consistency
native platform convention
package-manager interaction
backup behavior
support/documentation simplicity
```

Do not ship two silent defaults.

---

## Toolchain version syntax

Need exact grammar for:

```text
stable release
development build
nightly
dirty local build
```

Recommended forms exist in the specs, but parser/canonical form must be frozen before persistence.

---

## Dirty local toolchain generations

Should local development publication allow dirty source?

Recommendation:

```text
yes for explicit dev publication
no for stable
nightly clean by default
```

If allowed, define deterministic dirty-tree fingerprint.

---

## Compatibility executable dimension

Current `.telosc` header has versioned compiler/artifact dimensions, but executable compatibility must be tied to the canonical executable schema/ABI.

Close by identifying the exact current executable authority field rather than inventing a duplicate number.

---

## BuildKey dependency granularity

Initial recommendation:

```text
exact dependency artifact digest
```

for correctness.

Later possibility:

```text
interface digest
semantic digest
query dependency evidence
```

depending on consumer need.

Narrowing requires differential proof.

---

## Global cache index design

Options:

```text
single versioned database
sharded files
embedded KV store
SQLite
```

Product semantics require:

```text
portable BuildKey -> ArtifactDigest
transactional updates
reconstructability
```

Physical format remains implementation decision.

---

## Workspace incremental persistence format

Do not serialize mutable `SemanticDb` wholesale.

Open question is which stable receipts/products are necessary for:

```text
process restart
watch/daemon
artifact-seeded reuse
```

The previous-generation artifact path should be favored over dumping live internal state.

---

## Artifact-seeded query eligibility

Need explicit allowlist of query/product families safe to restore from previous generation.

Do not implement:

```text
if query fingerprint matches then reuse arbitrary serialized product
```

without family-specific wire authority and dependency proof.

---

## Module source receipts in `.telosc`

Likely needed:

```text
stable module identity
source digest
interface digest
semantic surface digest
```

Decision:

```text
new artifact section
vs
extension of existing module-world data
```

Choose based on ownership and compatibility, not convenience.

---

## Registry development dependencies

V1 publication spec recommends rejecting path dev-dependencies.

Future alternatives:

```text
exclude dev dependency metadata entirely
allow registry-only dev deps
support path+published requirement dual form
```

Need product decision before loosening V1.

---

## Publish include/exclude rules

V1 intentionally keeps source selection conservative.

Future manifest syntax needs exact:

```text
pattern grammar
precedence
default roots
ignored files
portable path/case semantics
```

Do not inherit `.gitignore` semantics implicitly.

---

## `Archon.lock` application mode

Ordinary library package publication excludes root lockfile.

Potential future application release mode might publish a locked graph.

If needed, define a separate explicit artifact/application release concept rather than silently changing package-release semantics.

---

## `archon publish` test policy

Should initial V1 always run tests?

Recommendation:

```text
build/check mandatory
tests mandatory once harness coverage is reliable
no bypass initially for stable remote publication
local dev policy may be configurable later
```

The implementation must accurately report which gates ran.

---

## Registry repair

How much automatic repair should `archon registry repair` perform?

Safe initial scope:

```text
rebuild derived index from valid immutable releases
remove dangling derived index entries
```

Unsafe without explicit admin action:

```text
rewrite immutable release metadata
replace corrupt source from cache
choose among conflicting same-coordinate authorities
```

---

## Package release deletion/yanking

Initial local registry has no ordinary deletion.

Future:

```text
yank
administrative delete
```

requires explicit effects on existing lockfiles and cache authorization.

---

## Inspection JSON lifecycle

Recommendation:

```text
independent inspection_schema field
```

rather than tying schema directly to Telos CLI semantic version.

Need exact compatibility policy for consumers.

---

## Artifact diff command

Useful future:

```bash
telos artifact diff old.telosc new.telosc
```

or:

```bash
telos inspect --diff ...
```

Need decide command shape after inspection report model is implemented.

Report architecture should remain diff-friendly now.

---

## Diagnostics structured protocol

Human diagnostic codes are specified.

Open question:

```text
one JSON envelope for all commands
vs
command-specific result + shared diagnostic schema
```

Recommendation: command-specific result schema embedding/referencing common diagnostic objects.

---

## Exit-code taxonomy

Current CLI commonly uses 0/1/2.

A richer stable taxonomy might distinguish:

```text
usage
compilation diagnostic failure
toolchain/configuration
artifact integrity
runtime program exit
```

Do not proliferate codes unless automation benefit is clear.

Structured diagnostics are the stronger API.

---

## Daemon/watch transport

Retained semantic sessions need a lifecycle, but not necessarily a daemon initially.

Options:

```text
same-process watch command
language-server-owned session
Archon daemon
desktop Work integration
```

Specify session key/lifecycle before choosing transport.

---

## Fine-grained executable caching

Defer until semantic incremental correctness is certified.

Potential boundary:

```text
per callable/prototype
per target executable graph
```

Do not let backend caching complicate the first semantic/cold parity program.

---

## Remote toolchain distribution

Deferred:

```text
GitHub release bundles
download manifest
signature/checksum
channel feed
installer update
```

Must feed the same local ToolchainStore publication path.

---

## Remote registry

Deferred:

```text
network API
authentication
ownership
search
upload
yanking
signing
mirrors
```

Must implement same immutable `ExactPackageRelease` authority model.

---

## Remote build cache

Deferred until local BuildKey/CAS semantics and security model are stable.

Questions:

```text
trust/authentication
poisoning
tenant isolation
encryption/privacy
upload authorization
```

Local cache correctness must not depend on future remote cache.

---

## Cryptographic signing

Local hashes provide integrity, not publisher authenticity.

Remote distribution likely needs signatures.

Choose signing model only when release transport is designed.

Do not conflate:

```text
content digest
signature
registry authority
toolchain compatibility
```

---

## Package/toolchain provenance attestations

Potential future:

```text
source revision
builder identity
CI workflow
SBOM
reproducibility attestation
```

These should be optional/provenance layers, not redefine core package source identity.

---

## Windows support

Current path design is Unix/macOS-focused.

Before Windows support, specify:

```text
host roots
executable proxies
atomic rename semantics
file locks
path Unicode/case rules
symlink policy
archive portability
```

Canonical source paths are intentionally `/`-based to leave room for this.

---

## Closure policy

An open question is closed only when:

1. product semantics are amended if externally visible;
2. implementation-spec records exact mechanism;
3. migration impact is documented;
4. verification gate is added where correctness-relevant.

Implementation convenience alone is not a ruling.
