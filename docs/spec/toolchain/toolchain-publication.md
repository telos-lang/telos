# Toolchain Publication

**Status:** Proposed specification

This specification defines how a Telos compiler repository build becomes an immutable locally installed toolchain generation and how that generation may subsequently be promoted to `stable` or `nightly`.

The initial scope is intentionally local:

> **Build and publish a new Archon/Telos/Universe toolchain on the developer's own computer. Remote GitHub releases and downloads are a later transport over the same immutable generation format.**

---

## Publication versus selection

Two workflows must remain separate.

### Toolchain publication

Release-engineering operation:

```text
Telos repository source
    ↓
build Archon/Telos
    ↓
build/select canonical Universe
    ↓
validate candidate
    ↓
publish immutable local generation
```

### Toolchain selection

Developer/end-user operation:

```text
exact version / stable / nightly / default
    ↓
proxy resolution
    ↓
execute already-installed generation
```

An installed Archon toolchain does not need to know how to compile its own Rust workspace in order to select and use another installed generation.

---

## Primary local contributor workflow

The Telos repository SHOULD expose repository-owned release automation.

Recommended interface:

```bash
cargo xtask toolchain publish-local --version 0.4.0-dev.1
```

Nightly convenience:

```bash
cargo xtask toolchain publish-local --nightly
```

Stable release candidate:

```bash
cargo xtask toolchain publish-local --version 0.4.0
```

Optional explicit promotion:

```bash
cargo xtask toolchain publish-local --version 0.4.0 --promote stable
cargo xtask toolchain publish-local --nightly --promote nightly
```

The exact executable may be named differently if the repository standardizes another release-engineering mechanism, but publication MUST NOT require manually copying binaries or editing channel files.

---

## Why publication is repository automation

The local publisher needs repository-specific authority:

```text
Rust workspace
pinned Rust compiler
Archon crate
Telos CLI/runtime/compiler crates
Universe source/artifact production
repository verification gates
source revision
dirty-tree state
```

That belongs to release engineering, not normal package/project orchestration.

The installed `archon` proxy owns use and selection of published generations.

---

## Publication phases

Publication has distinct phases:

```text
build
verify
assemble
publish
promote (optional)
```

A one-shot command may orchestrate all phases, but failures must identify which phase failed.

### Build

Produce candidate components.

### Verify

Prove that the candidate is self-consistent and meets the publication policy.

### Assemble

Construct a complete candidate directory and generated manifest.

### Publish

Atomically make the exact generation visible in the local toolchain store.

### Promote

Optionally move a channel to the now-published exact generation.

---

## Candidate components

An initial complete toolchain generation contains:

```text
Archon driver
Telos compiler/runtime CLI
Universe .telosc artifact
toolchain manifest
component manifest/digests
```

Additional runtime/library resources may be added later.

The Universe used by the generation MUST be exact immutable authority, not a path to mutable repository source.

---

## Exact version forms

Toolchain versions use SemVer syntax with one canonical form per publication
class. The exact version is immutable after publication.

### Stable release

```text
0.4.0
```

Stable versions contain only the `MAJOR.MINOR.PATCH` release form and MUST be
built from a clean source tree.

### Development build

Clean local development builds use:

```text
MAJOR.MINOR.PATCH-dev.YYYYMMDD.r<revision>
```

For example: `0.4.1-dev.20261031.r323ca97a`.

### Nightly

Nightly builds use:

```text
MAJOR.MINOR.PATCH-nightly.YYYYMMDD.r<revision>
```

A nightly version MUST be exact and immutable. The `nightly` channel is the moving reference.

`MAJOR`, `MINOR`, and `PATCH` are SemVer numeric components without leading
zeros except for the value `0`. `YYYYMMDD` is the UTC build date. The source
revision is a lowercase hexadecimal revision of at least eight characters,
prefixed with `r` so every SemVer prerelease identifier is unambiguous. It
MUST identify the source revision uniquely within the toolchain publication
set.

### Dirty source trees

Local development publication MAY permit a dirty working tree. Its version
adds a source-snapshot fingerprint:

```text
MAJOR.MINOR.PATCH-dev.YYYYMMDD.r<revision>.dirty.h<fingerprint>
```

The fingerprint is a lowercase hexadecimal prefix of a domain-separated
digest over the exact source inputs used to produce the candidate, including
tracked modifications and included untracked source files. The version uses
at least the first twelve lowercase hexadecimal characters, prefixed with
`h`; the complete digest is recorded in generation metadata. The version
prefix is a human selector, not the integrity authority.

A stable publication MUST reject a dirty repository.

Nightly publication MUST use a clean source tree. A local-only experiment
from dirty sources uses the development form, not the `nightly` form.

---

## Candidate verification

Before publication, the candidate MUST pass a defined promotion gate.

At minimum:

1. Archon binary exists and is runnable for the host;
2. Telos binary exists and is runnable for the host;
3. Universe artifact exists;
4. Universe artifact digest is computed;
5. Universe artifact parses and validates;
6. toolchain compatibility identity is derived;
7. component digests are computed;
8. generated manifest is internally consistent;
9. candidate can be loaded through the same installed-toolchain loader used after publication.

Additional channel-specific gates may be stronger.

---

## Stable publication gates

A generation promoted to `stable` SHOULD require the strongest local release gate, including:

```text
clean source tree
exact release version
required repository verification
deterministic/reproducibility checks where specified
Universe validation
source-free downstream canary
toolchain self-load
proxy smoke invocation
```

The exact command/test roster belongs to implementation and release verification documentation.

---

## Nightly publication gates

A nightly generation remains production-shaped immutable authority, but its promotion gate may be smaller than stable.

It MUST still:

```text
build completely
self-validate
contain a valid Universe
derive valid compatibility/generation identity
be atomically publishable
run basic source-free canaries
```

`nightly` does not mean partially assembled or mutable.

---

## Toolchain manifest

A locally installed generation includes a generated descriptor.

Conceptually:

```toml
schema = 1

[toolchain]
version = "0.4.0"
host = "aarch64-apple-darwin"
revision = "a563731a709c23dcf44e5f7a54221da5a7eff28c"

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
```

The precise encoding is implementation-owned.

The manifest MUST NOT use an arbitrary free-form compatibility string as compiler authority.

---

## Publication location

The exact generation is published beneath the durable toolchain root defined by the host-storage specification.

Conceptually:

```text
$ArchonDataDir/toolchains/<version>/<host>/
```

Publication MUST NOT place the sole installed copy in:

```text
$ArchonCacheDir
repository target/
temporary build output
/usr/local
```

---

## Transactional publication

### PUBTC-I1 — incomplete generations are invisible

Publication MUST stage the entire candidate before making it visible.

Conceptually:

```text
$ArchonDataDir/toolchains/.staging/<unique>/
    ↓
verify final candidate
    ↓
atomic publication
    ↓
$ArchonDataDir/toolchains/<version>/<host>/
```

A process crash before final publication leaves, at worst, abandoned staging state.

It MUST NOT create a partially valid exact generation.

---

## Version conflicts

When the exact version already exists for the host:

### Same authority

If the installed generation has the same generation identity:

```text
already published
```

may be treated as idempotent success.

### Different authority

If bytes/identity differ:

```text
error: toolchain version already exists with different contents
```

Publication MUST NOT overwrite the existing version.

The developer must choose a new version.

---

## Channel promotion

Publication and promotion are distinct.

Example:

```bash
cargo xtask toolchain publish-local --version 0.4.0
archon toolchain channel set stable 0.4.0
```

A convenience option may combine them:

```bash
cargo xtask toolchain publish-local --version 0.4.0 --promote stable
```

The combined operation MUST still publish the exact generation before the channel is moved.

If promotion fails, the exact generation remains validly installed.

---

## Verification after publication

The publication workflow SHOULD run an installed-path smoke test.

For example:

```text
load published manifest
validate component digests
select exact generation
invoke exact Telos binary
load exact Universe
perform minimal source-free canary
```

This catches path/layout errors that an in-repository build test cannot.

---

## Dry run

Publication SHOULD expose:

```bash
cargo xtask toolchain publish-local --version 0.4.0 --dry-run
```

It should report:

```text
version
host
source revision
dirty/clean status
candidate component paths
Universe digest
compatibility digest
generation digest
required verification gates
destination
requested channel promotion
```

It must not publish or mutate channel state.

---

## Publication receipt

A successful publication should produce a structured result containing at least:

```text
exact version
host
generation digest
compatibility digest
Universe digest
installed path
promotion result, if requested
```

Human and future machine-readable output should be renderings of this result.

---

## Future remote distribution

A later GitHub-release workflow should produce a portable bundle containing the same exact generation representation.

Future:

```text
CI/release build
    ↓
toolchain bundle
    ↓
GitHub Release
    ↓
archon toolchain install <version>
    ↓
verify
    ↓
same local publication transaction
```

Remote installation MUST terminate in the same local immutable toolchain model as local publication.

There must not be separate semantics for "locally built toolchain" and "downloaded toolchain" after installation.

---

## Non-goals

Initial local publication does not require:

- GitHub API integration;
- remote update checks;
- cryptographic release signatures;
- automatic proxy self-update;
- remote channel manifests.

Those features should extend, not replace, this local publication model.
