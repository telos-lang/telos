# Toolchain Implementation Specification

**Status:** Proposed program specification

This directory translates `docs/specs/toolchain/` into patch-grade implementation contracts.

Files are intentionally independent and unordered. Dependency/order is expressed in `implementation-plan.md`, not numeric filename prefixes.

---

## Scope

The program covers:

```text
host paths
toolchain installation/publication
toolchain exact identity and compatibility
stable/nightly/default selection
command proxies

local registry
package publication
source snapshots
lock/resolution integration

artifact inspection
diagnostics/rendering

BuildKey
global immutable CAS
package artifact reuse

retained workspace incrementality
previous-generation artifact-seeded reuse

observability
verification
release hardening
```

---

## Documentation authority

### Product semantics

```text
docs/specs/toolchain/
```

owns externally meaningful behavior.

### Implementation specification

```text
docs/implementation-spec/toolchain/
```

owns:

```text
Rust types
algorithms
schemas
storage transactions
lock scopes
failure handling
migration steps
test strategy
implementation sequencing
```

Implementation documents may choose how to realize product semantics but may not silently weaken them.

## Detail specifications

| Concern | Product contract | Implementation contract |
|---|---|---|
| Artifact inspection | [`artifact-inspection.md`](../../specs/toolchain/artifact-inspection.md) | [`artifact-inspection.md`](artifact-inspection.md) |
| Diagnostics and output | [`diagnostics-and-output.md`](../../specs/toolchain/diagnostics-and-output.md) | [`diagnostics-and-rendering.md`](diagnostics-and-rendering.md) |
| Build identity and global artifact reuse | [`builds-artifacts-and-caches.md`](../../specs/toolchain/builds-artifacts-and-caches.md) | [`build-identity-and-cache.md`](build-identity-and-cache.md) |
| Package-local and artifact-seeded incrementality | [`incremental-compilation.md`](../../specs/toolchain/incremental-compilation.md) | [`incremental-compilation.md`](incremental-compilation.md) |

The implementation documents record the live source boundary as well as the
target architecture. [`implementation-plan.md`](implementation-plan.md) owns
ordering and gates; [`current-tree-baseline.md`](current-tree-baseline.md)
owns the current status snapshot.

---

## Core architecture

The program uses this authority chain:

```text
source / immutable registry release
        ↓
Archon resolution authority
        ↓
ResolvedBuildPlan
        ↓
live Telos compiler authority
        ↓
immutable .telosc generation
```

Adjacent acceleration:

```text
BuildKey/index -> immutable cache object
workspace incremental state
```

Adjacent installed authority:

```text
exact toolchain generation
    Archon
    Telos
    Universe
```

Selectors such as `stable` resolve to exact installed authority before ordinary compilation.

---

## Core invariants

### TBS-I1 — Archon owns policy

Package/version/toolchain/cache/registry/target choices occur before Telos execution.

### TBS-I2 — Telos owns compiler correctness

No Archon cache/index assertion bypasses Telos artifact/compiler validation.

### TBS-I3 — cache is never durable package/toolchain authority

Deleting cache may cause recomputation, not loss of installed/published state.

### TBS-I4 — exact toolchain generations are immutable

Channels/defaults are references only.

### TBS-I5 — registry versions are immutable

Same registry/package/version cannot be rebound.

### TBS-I6 — artifact import is fail-closed

Source recovery is a new Archon action.

### TBS-I7 — `.telosc` is immutable completed compiler authority

It is not a serialized mutable workspace DB.

### TBS-I8 — project `.telos` is disposable workspace state

Persistent package/toolchain authority does not live there.

### TBS-I9 — publication is transactional

No reader observes partial final authority.

### TBS-I10 — incremental equals cold

Every promoted incremental path must be differentially equivalent to a cold realization.

### TBS-I11 — diagnostics are structured data first

Core/domain code does not define correctness through rendered strings.

### TBS-I12 — persistent identities avoid transient runtime representation

No durable identity from:

```text
raw TypeId
raw ModuleId where session-local
memory address
PID
Debug formatting
unordered hash iteration
absolute temporary path
```

---

## Cross-document interfaces

Important shared domain types should converge rather than proliferate.

Conceptual families:

```text
ArchonHostPaths

ToolchainVersion
ToolchainSelector
ToolchainGenerationDigest
ToolchainCompatibilityIdentity

RegistryId
ExactPackageRelease
SourceDigest
PublishedManifestDigest

ResolvedBuildPlan
ValidatedBuildPlan

PackageBuildKey
ArtifactDigest

ArtifactInspection
DiagnosticDocument
```

When equivalent types already exist in compiler crates, adapt/reuse them rather than duplicating ontology.

---

## Implementation sequencing

See:

```text
implementation-plan.md
```

The high-level order is:

```text
toolchain foundation
local registry/publication
artifact inspection/diagnostics
BuildKey/CAS/package reuse
fine-grained incrementality
integration/release hardening
```

## Live implementation snapshot

The source baseline in [`current-tree-baseline.md`](current-tree-baseline.md)
was refreshed against revision `323ca97ac` on 2026-10-31. It distinguishes
code present in the current tree from complete acceptance of the proposed
toolchain program; source presence alone is not a verification result.

| Slice | Current source state |
|---|---|
| Toolchain foundation and control plane | Explicit directory/environment selection, a generation-manifest validator, and `cargo xtask toolchain publish-local` exist. The manifest compatibility projection is stale against the current executable ABI, and Archon does not consume the manifest. Installed-generation management, shared selectors, proxies, channels/defaults, and Archon commands remain unimplemented. |
| Registry and package publication | Registry release reading/materialization, dependency resolution, lockfile support, and a package-source cache exist. Registry publication, package publication, and registry administration remain unimplemented. |
| Inspection and diagnostics | Typed inspection topics and `telos.artifact-inspection/v1` exist. A legacy inspection path still formats values with `Debug`; diagnostics share rendering primitives and some adapters, but do not yet use one versioned diagnostic document across Archon and Telos. |
| Build identity and global CAS | Package-local generations and content-addressed `.telosc` objects exist. The cross-project `PackageBuildKeyV1`, global artifact CAS/index, and cache/explain commands remain unimplemented. The registry source cache is a separate mechanism. |
| Fine-grained incrementality | The package-local previous-generation path and persisted semantic query evidence exist. A long-lived retained workspace session is not integrated into the normal Archon workflow; cross-workspace artifact reuse remains separate. |
| Observability and release hardening | Version/provenance reporting and focused diagnostic output exist. Toolchain paths/doctor/selection explanation, build/cache explanation, administrative reports, and full end-to-end release gates remain incomplete. |

These are implementation-status observations, not claims that the listed
subsystems passed their planned verification gates.

For a concise continuation brief, see
[`current-implementation-handoff.md`](current-implementation-handoff.md).

This ordering is about risk and proof, not file numbering.

---

## Completion bar

The implementation program is complete only when:

```text
clean install
multi-toolchain switching
local publication
registry resolution
lockfile realization
package build/run/test
whole-package cache reuse
incremental recompilation
artifact inspection
diagnostic consistency
crash/corruption recovery
cache deletion reconstruction
```

all pass the final verification matrix.
