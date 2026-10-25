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

### TBS-I8 — project `.archon` is disposable workspace state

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
