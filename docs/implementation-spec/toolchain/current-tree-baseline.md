# Current Tree Baseline — Toolchain Program

**Status:** Audited baseline  
**Repository:** `aureat/phalcom-lang`  
**Remote branch:** `main`  
**Revision inspected:** `a563731a709c23dcf44e5f7a54221da5a7eff28c`  
**Date:** 2026-10-25

This document records the implementation state observed before the full toolchain-program specifications are implemented.

It is descriptive, not normative.

---

## Executive baseline

The repository already has a substantial compiler/artifact foundation and an initial Archon vertical slice.

The biggest control-plane gaps are not "no architecture"; they are missing integration layers around an already strong compiler authority model.

Current state:

```text
Archon:
    path dependency graphs
    check/build/run/test/bench
    explicit toolchain directory
    Universe artifact loading
    .telosc dependency/build orchestration

Core:
    typed ResolvedBuildPlan
    fail-closed ValidatedBuildPlan
    explicit source vs artifact authority
    registry-origin representation
    exact dependency graph
    package artifact architecture

Telos CLI:
    compile/check/run/repl/inspect/verify
    explicit resolved inputs
    limited inspect implementation

Missing:
    installed multi-version toolchain manager/proxies
    channels/default/project selectors
    local registry resolution
    Archon.lock implementation
    package publication
    global BuildKey/CAS reuse
    persistent/fine-grained incremental control plane
    rich artifact inspection topics
    unified Archon structured diagnostics
    doctor/paths/explain surfaces
```

---

## Archon current CLI

`archon/src/cli.rs` currently exposes:

```text
check
build
run
test
bench
```

Shared options include:

```text
--manifest-path
--toolchain <DIR>
--target-dir
--bin
--test
--example
--bench
```

`archon test` additionally exposes:

```text
FILTER
--no-run
```

Missing from production command enum at this baseline:

```text
publish
toolchain
registry
package
cache
paths
doctor
explain
add/remove/update/fetch/tree
```

---

## Current toolchain selection

Current Archon selection is explicit directory authority:

```text
--toolchain <DIR>
ARCHON_TOOLCHAIN=<DIR>
```

`Session::open` calls:

```text
Toolchain::select(...)
Toolchain::load(...)
```

There is no current production implementation of:

```text
stable
nightly
user default
project toolchain selector
+selector proxy dispatch
multi-version installed generation store
```

This is the principal Slice 1 implementation gap.

---

## Current error rendering

`archon/src/cli.rs` currently renders general failures as:

```text
archon: {error}
```

through `eprintln!`.

Some test/harness output uses direct `println!`.

This is a vertical-slice implementation, not the target diagnostic architecture.

The repository already has `phalcom-diagnostics`; future Archon surfaces should convert typed domain errors into that shared diagnostic representation.

---

## Current graph resolution

`archon/src/build.rs`:

```text
ProjectGraph::load
```

recursively resolves path dependencies.

Registry dependencies are deliberately rejected with:

```text
BuildError::RegistryUnavailable
```

rather than being reinterpreted as paths.

This is a strong existing authority boundary.

The registry implementation should replace the unavailable branch with actual Archon resolver/registry integration, not weaken the distinction.

---

## Existing manifest dependency model

`phalcom-modules/src/manifest.rs` already has:

```rust
pub enum DependencySpec {
    Path { ... },
    Registry { package, requirement },
}
```

and a `DependencyProvider` acquisition seam.

Package names and SemVer requirements are already validated domain objects.

This is usable substrate for local registry implementation.

---

## Current build behavior

Archon builds path dependencies first and freezes them to artifacts.

`Builder` currently maintains invocation-local:

```text
built: BTreeMap<usize, BuiltPackage>
```

This prevents duplicate work only within one builder invocation.

There is no persistent `BuildKey -> ArtifactDigest` index yet.

Default output remains under a project target directory.

---

## Current registry representation in core

`phalcom-core` already represents registry origin.

`PackageOrigin::Registry` carries:

```text
registry
source_digest
```

`ValidatedBuildPlan` rejects registry package origin when:

```text
registry empty
source_digest zero
```

This is important: core plan validation already expects real immutable registry release authority even though Archon cannot yet resolve it.

---

## Current `ResolvedBuildPlan`

`phalcom-core/src/toolchain/plan.rs` already models:

```text
ResolvedToolchainAuthority
UniverseAuthority
ResolvedProjectNode
ProjectInputAuthority
ResolvedDependencyEdge
BuildRequest
ResolvedCompilationConfiguration
OutputRequest
```

It explicitly documents:

```text
no unresolved version requirement
no search path
no artifact-or-source fallback
no target ambiguity
```

This is aligned with the target architecture.

---

## Current toolchain authority weakness

`ResolvedToolchainAuthority` currently uses:

```rust
id: String
compatibility: String
```

`ResolvedUniverseArtifact` similarly records compatibility as `String`.

The target Slice 1 architecture replaces these stringly identities with typed:

```text
ToolchainGenerationDigest
ToolchainCompatibilityIdentity/Digest
```

while preserving the same resolved-plan ownership boundary.

---

## Current plan-local identity discipline

`PlanProjectId` is explicitly documented as plan-local only.

`NormalizedPlanGraph` projects the graph onto persistent package identities and sorted edges.

This is the correct direction for BuildKey/durable identity work.

Do not hash plan numbering.

---

## Current plan validation

`ValidatedBuildPlan::new` currently validates:

```text
toolchain fields
Universe authority/compatibility
node IDs
exact versions
registry source authority
duplicate/conflicting package authority
input authority
artifact authorization
graph reachability/cycles
dependency aliases
development dependency restrictions
target ownership/entry
action/target/output consistency
```

Execution accepts only `ValidatedBuildPlan`.

This fail-closed wrapper pattern should remain.

---

## Telos current CLI

`telos-cli/src/cli.rs` currently exposes:

```text
compile
check
run
repl
inspect
verify
```

This matches the proposed low-level ownership model well.

---

## Current Telos compile/check inputs

The direct CLI requires explicit:

```text
package root
name
version
namespace
entry
Universe artifact
direct dependency artifacts
transitive artifacts
dependency edges
```

This is intentionally already-resolved input.

Good architectural fit.

---

## Current `telos run`

Current CLI accepts:

```text
package artifact
--universe
--with-artifact
program args after --
```

The code comments state program arguments are not yet transported to runtime.

This remains a concrete closure gap.

---

## Current `telos inspect`

Current topics in CLI:

```text
all
header
sections
modules
semantic
queries
metadata
```

But comments explicitly say:

```text
modules: not yet available
semantic: not yet available
queries: not yet available
metadata: not yet available
```

Current inspect implementation is therefore a container/header vertical slice, not the required rich artifact-inspection subsystem.

Executable inspection/compatibility summary also needs explicit topic coverage in target docs.

---

## Current `telos verify`

Already supports:

```text
artifact-only verification
optional Universe
repeatable dependency artifacts
```

This is a useful base for the target distinction:

```text
inspect = extract/present
verify = validity in explicit context
```

---

## Artifact/semantic substrate

The artifact stack already contains versioned durable sections and validation infrastructure, including current forms of:

```text
TeloscHeaderV2
ModuleWorldV5
SemanticWorldV4
QueryImageV4
MetadataSectionV1
ExecutableImageV1
ValidationLimits
AllocationBudget
```

This means rich inspection should decode existing typed wire authority rather than invent a parallel reflection format.

---

## Diagnostic substrate

The repository already has:

```text
phalcom-diagnostics
```

with:

```text
Severity
ReportSection
SourceSnippet
RenderConfig
Role
Styler
```

and runtime traceback rendering built in the same design family.

Therefore the final toolchain program should integrate Archon/tooling errors with this substrate rather than add a second renderer.

---

## Current cache state

No production global Archon content-addressed package artifact cache/BuildKey lookup was found in the audited vertical slice.

`Builder::built` is in-memory only for one invocation.

`.cargo/config.toml`/compiler Universe artifact support is separate from the proposed Archon global package cache.

---

## Current incremental substrate

The compiler has significant in-process incremental semantic infrastructure, including `SemanticWorkspaceSession` and compiler product/query fingerprints.

What is missing at the Archon/toolchain layer is:

```text
persistent package artifact reuse
retained session lifecycle across user actions
previous-generation artifact baseline
persistent stable receipts/reuse policy
observable invalidation reasons
```

Do not infer absence of incremental compiler work from absence of Archon persistence.

---

## Current publication state

Toolchain publication commands and package `archon publish` are not production Archon CLI commands at this baseline.

The repository does contain artifact/Universe production machinery, but there is no complete user-local installed-generation publication workflow matching the new specs.

---

## Current lockfile state

The specs discuss `Archon.lock`, but production Archon vertical slice still resolves path dependencies directly and has no complete registry/lock resolver path.

This is a major integration requirement for the local registry slice.

---

## Baseline implementation priorities

The target order remains:

```text
1. typed host paths + toolchain generation/selector model
2. local toolchain publication/proxies
3. local registry + package publication + lock resolution
4. artifact inspection + diagnostic integration
5. BuildKey/CAS/package reuse
6. retained/artifact-seeded incrementality
7. final integration/release-hardening
```

Do not begin by serializing internal compiler DB state.

---

## Baseline success criterion

When the program is implemented, this document should be updated or replaced with a checkpoint showing that each "missing" item above has moved to:

```text
implemented
focused-tested
integration-tested
release-certified
```

Specifications alone are not implementation evidence.
