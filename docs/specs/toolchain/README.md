# Telos Toolchain

**Status:** Proposed consolidated specification

This directory defines the complete local-first architecture of the Telos developer toolchain.

The two principal command surfaces remain deliberately distinct:

- **Archon** owns project/package discovery, dependency resolution, lock authority, installed-toolchain selection, registry access, cache policy, build orchestration, publication, testing, benchmarking, and developer observability.
- **Telos** owns language realization: source parsing, module/world realization, semantic analysis, compiler-artifact import/export/validation, executable lowering, artifact inspection, verification, and runtime execution.

The governing boundary is:

> **Archon decides the exact world that should exist. Telos validates and realizes that exact world.**

Neither side may recover from missing authority by silently performing the other's job.

---

## Core authority model

The toolchain distinguishes the following durable and disposable concepts.

| Concept | Meaning | Mutable? | Authority? |
|---|---|---:|---:|
| `Archon.toml` | package requirements and target declarations | Yes | Yes |
| `Archon.lock` | exact resolved registry-release graph | Yes, transactionally | Yes |
| exact toolchain generation | Archon + Telos + Universe + compatibility | No | Yes |
| `stable` / `nightly` | selectors to exact toolchain generations | Yes | Selection authority |
| user default | selector used absent stronger choice | Yes | Selection authority |
| registry release | immutable published package source | No | Yes |
| `.telosc` package artifact | immutable completed compiler generation | No | Compiler authority |
| BuildKey index | request → immutable result lookup | Yes | No |
| global content-addressed cache | reconstructable immutable objects | No after publication | No |
| package `.telos/` | package build/incremental state (workspace root: workspace-wide state) | Yes | No |
| artifact inspection report | extracted/read-only information | No | No |
| diagnostic rendering | human/machine presentation | No | No |

A critical invariant follows:

> **Caches and selectors can locate authority; they do not become authority themselves.**

---

## Host storage model

The default local developer model is lifecycle-specific:

```text
~/.local/bin/
    archon
    telos

~/.config/archon/
    config.toml

~/.local/share/archon/
    toolchains/
    registries/

~/.local/state/archon/
    channels/
    default-toolchain
    locks/
    logs/

~/.cache/archon/
    objects/
    sources/
    downloads/
    indexes/

<package>/.telos/
    generations/
    objects/
    build/

<workspace>/.telos/
    state/
```

The toolchain MUST NOT use one default global `~/.telos` directory for unrelated lifetimes.

`.telos/` means disposable generated state of the package (or workspace root) that contains it. See [host-storage-and-installation.md](host-storage-and-installation.md) HOST-I1 and [incremental-compilation.md](incremental-compilation.md).

Installed toolchains and registry releases are persistent data.

Global cached objects are reconstructable and disposable.

---

## Toolchain generations and selectors

An exact installed toolchain generation is immutable.

It includes, at minimum:

```text
Archon driver
Telos compiler/runtime
Universe artifact
toolchain manifest
component digests
compatibility identity
generation identity
```

Initial selectors:

```text
exact version
stable
nightly
user default
project selector
environment override
command-line +selector
```

`stable` and `nightly` are mutable references.

`default` is a user preference, not another channel.

The final selection always resolves to one exact installed generation before normal package orchestration begins.

Archon and Telos proxies MUST resolve the same exact generation in the same invocation context.

---

## Package model

A package remains the persistent semantic/artifact boundary.

```text
Package
├── lib       0..1
├── bin       0..N
├── test      0..N
├── example   0..N
└── bench     0..N
```

Production package semantic authority is target-independent where practical.

Tests, examples, and benchmarks are development overlays.

The package's canonical compiler artifact is one atomic `.telosc` per completed production package generation, not one public artifact per module/source file.

[`package-layout.md`](package-layout.md) defines how package source roots, `.telos` source files, and physical paths map to namespaces.

---

## Registry releases

A registry release is immutable source authority.

Conceptually:

```text
RegistryId
PackageName
PackageVersion
SourceDigest
PublishedManifestDigest
normalized dependency requirements
canonical source snapshot
```

The first registry is:

```text
local
```

The local registry is persistent data, not cache.

A release is not defined by one `.telosc` because a single immutable source release may be compiled under multiple toolchain generations.

---

## Build and cache model

Archon resolves exact input authority and constructs `ResolvedBuildPlan`.

Telos consumes that plan.

```text
Archon.toml + Archon.lock
        │
        ├── exact toolchain generation
        ├── exact Universe
        ├── exact registry/path authorities
        ├── target selection
        ├── build/cache policy
        ▼
ResolvedBuildPlan
        ▼
ValidatedBuildPlan
        ▼
Telos
```

The build system distinguishes:

```text
BuildKey
    input identity

ArtifactDigest
    exact immutable output bytes
```

Normal package-level cache reuse uses exact toolchain-generation identity.

Artifact compatibility is separately validated by Telos.

---

## Three kinds of incrementality

The toolchain deliberately separates:

### Whole-package artifact reuse

Question:

> Can Archon skip compiling this package entirely?

Mechanism:

```text
BuildKey -> ArtifactDigest
```

### Retained workspace-session incrementality

Question:

> If recompilation is needed, can Telos recompute only affected compiler products while the workspace session remains live?

Mechanism:

```text
SemanticWorkspaceSession
ProgramCompilationSession
```

### Previous-generation artifact-seeded reuse

Question:

> Can a fresh process reuse eligible fine-grained compiler products from the previous immutable generation of the same package?

Mechanism:

```text
PreviousGenerationBaseline
stable source/module receipts
query dependency fingerprints
retirement/invalidation
```

These mechanisms MUST NOT be collapsed into an unspecified "incremental cache."

---

## Artifact inspection

`.telosc` is inspectable compiler authority.

`telos inspect` must ultimately expose bounded, structured views for:

```text
summary
header
sections
compatibility
modules
semantic
queries
metadata
executable
```

Inspection is read-only.

It MUST NOT initialize runtime code, perform implicit registry resolution, or silently import the artifact as mutable compiler authority.

Machine-readable inspection is a versioned structured protocol, not serialized Rust `Debug`.

---

## Diagnostics and output

The toolchain uses one diagnostic design direction.

Compiler, runtime, toolchain, registry, cache, build, publication, verification, and artifact-inspection failures are structured data rendered through the common `telos-diagnostics` substrate.

The current runtime traceback design remains specialized for stacks/fibers, but its semantic styling direction is shared:

```text
severity roles
identifier roles
location roles
source snippets
context
explanation
guidance/help
Unicode + ASCII fallback
TTY-aware color
NO_COLOR
```

No new subsystem should invent a second independent report renderer.

---

## Command ownership

### Archon

Owns:

```text
check
build
run
test
bench

publish

toolchain ...
registry ...
package ...
cache ...

paths
doctor
explain ...
```

Future package mutation commands such as:

```text
add
remove
update
fetch
tree
```

also belong to Archon.

### Telos

Owns:

```text
compile
check
run
repl
inspect
verify
```

Telos does not:

```text
solve package versions
read/update Archon.lock
choose a registry
publish packages
choose cache entries
move stable/nightly
install toolchains
```

---

## Fail-closed authority

Several operations MUST never hide errors by changing authority.

Examples:

```text
corrupt dependency artifact
    != silently compile nearby source inside Telos

missing installed toolchain
    != silently download unknown latest version

registry release corruption
    != use mutable same-name checkout

invalid selected Universe
    != compile Universe source implicitly

cache corruption
    -> evict/rebuild only when authoritative source exists
```

Recovery is an explicit higher-level Archon action.

---

## Publication

### Toolchain publication

Repository release engineering builds a complete candidate and atomically publishes one exact local toolchain generation.

The exact generation may then be promoted to:

```text
stable
nightly
```

Promotion never mutates the generation.

### Package publication

`archon publish` freezes one package source release into the selected registry.

A same registry/package/version coordinate cannot be overwritten with different authority.

A compatible package `.telosc` may be populated into cache afterward.

---

## Observability

The complete local toolchain must explain its own decisions.

Required surfaces include:

```text
archon paths
archon doctor
archon toolchain which --explain
archon explain build
archon cache stats
archon cache verify
archon registry verify local
telos inspect ...
telos verify ...
```

A developer must be able to answer:

```text
Which toolchain ran?
Why was it selected?
Which Universe was used?
Which registry release was selected?
Why did this package rebuild?
Which artifact was reused?
Why was an artifact rejected?
What can I delete safely?
```

without attaching a debugger.

---

## Local-first scope

The complete initial architecture is intentionally local-first.

It should fully support:

```text
multiple local toolchain generations
stable/nightly/default switching
local immutable package publication
registry dependency resolution
Archon.lock
content-addressed package artifacts
workspace incrementality
rich artifact inspection
structured diagnostics
```

before introducing:

```text
GitHub toolchain downloads
remote package registry
remote build cache
accounts/authentication
distributed compilation
self-update
```

Future remote transports must terminate in the same local immutable authority model.

---

## Specification map

Independent files in this directory own focused product semantics:

```text
package-model-and-manifest.md
package-layout.md
host-storage-and-installation.md
toolchain-selection-and-channels.md
toolchain-compatibility.md
toolchain-publication.md
registry.md
local-registry.md
package-publication.md
resolved-build-plan.md
builds-artifacts-and-caches.md
incremental-compilation.md
artifact-inspection.md
diagnostics-and-output.md
archon-cli.md
telos-cli.md
```

Implementation details belong under:

```text
docs/implementation-spec/toolchain/
```

The implementation-spec may choose Rust types, schemas, algorithms, transactions, and storage representations, but it may not silently redefine these product-level authority contracts.

---

## Completion criterion

The local toolchain architecture is complete when a clean user-scoped installation can:

```text
publish/select multiple toolchain versions
publish immutable local packages
resolve registry dependencies through a lockfile
build/check/run/test packages
reuse compatible whole-package artifacts
perform incremental recompilation
inspect artifacts richly
explain rebuild/selection decisions
survive cache deletion
survive interrupted publication
diagnose corrupt authority precisely
```

with all source/artifact and cold/incremental results preserving semantic parity.
