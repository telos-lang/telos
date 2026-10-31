# Toolchain Implementation Architecture

**Status:** Proposed implementation specification  
**Program:** Toolchain / build-system control plane  
**Current-tree reference:** [`current-tree-baseline.md`](current-tree-baseline.md), refreshed against revision `323ca97ac` on 2026-10-31.

This document defines the implementation architecture shared by toolchain storage, exact generation identity, selection, proxy dispatch, compatibility, and local publication.

It does not define package registry publication, artifact inspection, build cache internals, or fine-grained incremental compilation except where those systems depend on the authority model established here.

---

## Architectural layers

The control plane is divided into six layers.

```text
┌─────────────────────────────────────────────┐
│ Stable proxies                              │
│ ~/.local/bin/{archon,telos}                 │
└──────────────────────┬──────────────────────┘
                       │ selector resolution
                       ▼
┌─────────────────────────────────────────────┐
│ Toolchain selection                         │
│ CLI / env / project / default / channel     │
└──────────────────────┬──────────────────────┘
                       │ exact generation
                       ▼
┌─────────────────────────────────────────────┐
│ Installed toolchain authority               │
│ manifest + components + Universe            │
└──────────────────────┬──────────────────────┘
                       │ exact compiler authority
                       ▼
┌─────────────────────────────────────────────┐
│ Archon project orchestration                │
│ graph / build plan / cache policy           │
└──────────────────────┬──────────────────────┘
                       │ ResolvedBuildPlan
                       ▼
┌─────────────────────────────────────────────┐
│ Telos compiler/runtime                      │
│ validate / compile / import / execute       │
└─────────────────────────────────────────────┘
```

Release engineering is adjacent:

```text
repository source
    ↓
toolchain candidate builder
    ↓
candidate verifier
    ↓
installed toolchain publisher
    ↓
exact generation store
```

---

## Authority categories

### Installed authority

Persistent and intentionally managed:

```text
toolchain generations
Universe artifacts owned by generations
registry releases
channel/default selection state
```

### Workspace state

Mutable and checkout-local:

```text
<workspace>/.telos
```

### Cache state

Reconstructable:

```text
global CAS
downloads
materializations
cache indexes
```

### Presentation

Non-authoritative:

```text
human diagnostics
JSON reports
explain output
logs
```

---

## Core invariants

### ARCH-I1 — selectors never become compiler authority

Values such as:

```text
stable
nightly
default
```

are references only.

Compiler invocation always receives an exact installed generation.

### ARCH-I2 — exact generations are immutable

An installed exact version/host pair is never updated in place.

A different candidate requires a different version or fails as a conflict.

### ARCH-I3 — installation and cache are separate

Toolchain components MUST NOT depend on the continued existence of global cache objects unless the toolchain installation itself holds durable authority/reference that makes deletion impossible through cache cleanup.

Initial implementation stores toolchain-owned bytes directly under the toolchain generation.

### ARCH-I4 — Universe is part of the exact generation

The Universe is not discovered independently after toolchain selection.

The exact generation manifest identifies the exact Universe bytes.

### ARCH-I5 — compatibility is derived and validated

A manifest may record compatibility, but the loader verifies it against compiler/Universe authority.

### ARCH-I6 — exact generation identity and compatibility identity differ

Compatibility permits interpretation/import.

Exact generation identity identifies which compiler generation produced a build result.

### ARCH-I7 — proxies do minimal work

The proxy performs:

```text
selector parsing
host-path discovery
project toolchain selector discovery
generation resolution
generation verification sufficient for dispatch
exec
```

It does not perform package dependency resolution or build planning.

### ARCH-I8 — domain logic does not print

Toolchain loading, selection, and publication return typed results/errors.

CLI/release-tool boundaries render diagnostics.

### ARCH-I9 — publication is transactional

Staging state is not installed authority.

### ARCH-I10 — source repository publication is release engineering

A repository `xtask` or equivalent builds new Archon/Telos components.

The already-installed Archon command manages installed generations but need not know Rust workspace build internals.

---

## Proposed crate/module ownership

The exact crate split may be refined, but responsibilities should follow these boundaries.

### Shared toolchain domain library

A library crate/module should own:

```text
HostPaths
ToolchainVersion
ToolchainSelector
ToolchainChannel
ToolchainManifest
ToolchainGenerationId
ToolchainCompatibilityIdentity
InstalledToolchain
ToolchainStore
ToolchainSelectionResolver
ToolchainInstaller/Publisher
```

This logic should be reusable from:

```text
archon proxy
telos proxy
archon toolchain commands
xtask publisher
tests
future remote installer
```

Do not duplicate manifest or selection parsing in proxy binaries.

### Archon project layer

Owns:

```text
project discovery
project toolchain selection integration
package graph
build plan
registry/cache policy
```

### Telos

Owns:

```text
compiler/artifact validation
runtime
artifact compatibility enforcement
```

### xtask/release tooling

Owns:

```text
Rust workspace build orchestration
source revision/dirty-state capture
publication gate execution
candidate assembly inputs
```

It delegates final installed-generation validation/publication to shared toolchain-domain code.

---

## Current-tree migration notes

Current `archon/src/toolchain.rs` already establishes several useful properties:

- toolchain selection is explicit through `--toolchain` or `ARCHON_TOOLCHAIN`;
- a toolchain directory contains `toolchain.toml`;
- Universe loading validates the `.telosc`;
- normal loading does not bootstrap Universe source.

The repository also has an early local-generation publisher in
`tools/xtask/src/main.rs`. `cargo xtask toolchain publish-local` stages
Archon, Telos, and a validated Universe, writes a generation manifest through
`telos-toolchain-info`, and renames the candidate into a version/host
directory. It does not yet provide installed-generation selection, channel
promotion, dirty-source identity, or a stable proxy.

`telos-toolchain-info` validates `manifest.json`, but the current explicit
`Toolchain::load` path does not consume that manifest. Integrate generation
validation into the installed-toolchain loader before treating a published
directory as selected authority.

The new architecture generalizes the selector from "directory path" into:

```text
channel
exact version
project selector
explicit path (advanced/development override)
```

while preserving fail-closed loading.

The implementation should avoid preserving a compatibility string merely because the current vertical slice has one. Compatibility becomes derived typed identity.

---

## Data-flow contracts

### Selection

```text
InvocationContext
    cli_selector?
    environment_selector?
    cwd
    host_paths
        ↓
ToolchainSelectionResolver
        ↓
ResolvedToolchainSelection
    requested selector
    selection source
    exact version
    host
    generation path
        ↓
ToolchainStore::load
        ↓
ValidatedInstalledToolchain
```

### Publication

```text
ToolchainCandidateInputs
        ↓
CandidateAssembler
        ↓
ToolchainCandidate
        ↓
CandidateVerifier
        ↓
VerifiedToolchainCandidate
        ↓
ToolchainStore::publish
        ↓
PublishedToolchainReceipt
```

The type transition from candidate to verified candidate is intentional. Publication should not accept arbitrary paths/bytes and hope to validate later.

---

## Failure model

Typed failures should preserve enough context to produce stable diagnostics.

Families:

```text
HostPathError
ToolchainSelectionError
ToolchainManifestError
ToolchainIntegrityError
ToolchainCompatibilityError
ToolchainPublicationError
ToolchainChannelError
ToolchainLockError
```

Do not collapse them early into `String`.

Examples of required structured fields:

```text
selector
selection source
exact version
host
manifest path
component
expected digest
observed digest
compatibility dimension
channel
staging path
destination
```

---

## Trust model

Neither file location nor channel selection grants trust.

Validation boundaries:

```text
channel/default metadata
    -> syntactic/semantic selector validation

installed manifest
    -> schema + path + digest validation

Universe
    -> .telosc container/artifact validation

compiler component
    -> expected component digest

artifact imported during build
    -> Telos artifact validation
```

The proxy may cache validated installation metadata only if invalidation is correctness-safe. Initial implementation should favor simple validation over clever long-lived trust caches.

---

## Concurrency model

The architecture needs named lock scopes rather than one global Archon lock.

At minimum:

```text
ToolchainPublishLock(version, host)
ToolchainChannelLock(channel)
ToolchainDefaultLock
```

A channel read should not require the heavyweight publication lock.

An exact generation, once published, is immutable and can be read concurrently without a mutation lock.

---

## Crash model

All mutations follow:

```text
prepare
fsync/close as required
atomic replace/rename
```

Abandoned staging is not authority.

Channel/default state files are individually recoverable.

A crash during promotion must leave either:

```text
old valid channel value
```

or:

```text
new valid channel value
```

never a partially written selector.

---

## Cross-program dependencies

This architecture is prerequisite for later specifications:

```text
package publication
global artifact cache
BuildKey
incremental compilation
artifact inspection against selected toolchain
toolchain-aware diagnostics
doctor
```

Those systems should depend on:

```text
ValidatedInstalledToolchain
ToolchainGenerationId
ToolchainCompatibilityIdentity
ArchonHostPaths
```

rather than rediscovering paths or parsing toolchain files independently.
