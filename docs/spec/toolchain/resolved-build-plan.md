# Resolved Build Plan

**Status:** Proposed consolidated specification

`ResolvedBuildPlan` is the normalized authority contract between Archon and Telos.

The governing rule is:

> **Everything ambiguous or policy-driven has already been decided before a plan is valid.**

A valid plan contains exact authority only:

```text
no version requirements
no registry search
no target ambiguity
no "artifact or source" fallback
no channel selector
no default-toolchain selector
no cache search policy
```

---

## Position in the architecture

```text
Archon.toml
Archon.lock
toolchain selectors
registry state
workspace state
cache/index state
CLI target selection
        │
        ▼
      ARCHON
        │
        ▼
ResolvedBuildPlan
        │
        ▼
ValidatedBuildPlan
        │
        ▼
       TELOS
```

The plan is resolved input authority, not compiler database state.

---

## Toolchain authority

The plan MUST identify one exact installed toolchain generation.

The target architecture replaces string-only toolchain authority with typed values equivalent to:

```text
exact toolchain version/generation id
ToolchainGenerationDigest
ToolchainCompatibilityDigest
```

The plan does not contain:

```text
stable
nightly
default
```

because those selectors have already been resolved.

The selected Telos executor validates that it belongs to/accepts the plan's toolchain authority.

---

## Universe authority

Normal plan:

```text
UniverseAuthority::Artifact
```

contains:

```text
exact artifact path/object handle
ArtifactDigest
toolchain/compatibility authority
```

A Universe source bootstrap is a separate explicit plan mode.

Missing/corrupt Universe artifact MUST NOT cause implicit bootstrap.

---

## Package nodes

Every node contains exact persistent package identity and origin.

Conceptually:

```text
name
namespace
exact version
origin
```

Origin categories include:

```text
workspace/path source
registry release
builtin/special authority
```

For registry packages, origin contains:

```text
RegistryId
SourceDigest
```

The current core model already validates that registry origin is non-empty and source digest non-zero.

This remains required.

---

## Registry release authority

A resolved registry node identifies the exact immutable release selected by `Archon.lock`/resolution.

Conceptually:

```text
registry
package
version
SourceDigest
optional release metadata digest
```

A source materialization path is only an access handle.

It does not become persistent package identity.

---

## Input realization

Every project node explicitly chooses:

```text
Source
or
Artifact
```

The choice is exact.

### Source

Contains:

```text
source root/materialization handle
entry where needed
```

For registry source, the package origin proves immutable release authority.

For path/workspace source, host path is mutable development access authority.

### Artifact

Contains:

```text
artifact handle/path
ArtifactDigest
authorized package name/version
other authorization evidence
```

Artifact import failure fails that plan.

Archon may create a later source plan if policy permits.

---

## Dependency graph

The plan contains an exact graph.

Every edge records:

```text
alias
dependency kind
target PlanProjectId
```

`PlanProjectId` is plan-local only.

It MUST NOT enter persistent identities, fingerprints, or artifact/query authority.

Durable graph identity uses persistent package identities.

The current `NormalizedPlanGraph` direction is correct and should remain the basis for plan-numbering-independent comparisons.

---

## Development dependencies

Development dependencies are valid only for root development overlays.

A production plan must reject them.

Dependencies of dependencies do not contribute their development dependencies.

This prevents consumer builds from inheriting test/example/bench-only package graphs.

---

## Target request

The plan contains one exact selected target.

Examples:

```text
Package
Library
Binary("server")
Test("parser")
Example("basic")
Bench("throughput")
```

The owning package is the root.

Target entry is already resolved.

Fields such as:

```text
default-run
```

do not belong in the compiler plan once selection is complete.

---

## Build action

Exact actions include:

```text
Check
Build
Run
Test
Bench
```

The action/target combination is validated before execution.

No runtime target selection remains inside Telos.

---

## Compilation configuration

The plan contains normalized compiler-semantic settings.

Current example:

```text
CompileMode
```

Future settings belong here only when they can affect compiler/runtime products.

Archon UI/output preferences do not belong here.

---

## Output request

Output placement remains an access/placement concern.

Current conceptual forms:

```text
CheckOnly
FreezePackageArtifact
EmitExecutable
FreezeArtifactAndEmitExecutable
```

Destination path MUST NOT enter durable artifact identity merely because output is written there.

---

## Build identity projection

The BuildKey implementation derives from a canonical normalized projection of plan inputs plus source/dependency/toolchain authority.

It MUST NOT hash the Rust `Debug` representation of `ResolvedBuildPlan`.

It MUST NOT include:

```text
PlanProjectId numbering
absolute artifact cache location
output destination
temporary materialization path
hash-map iteration order
```

unless a particular field is intentionally workspace-local rather than portable.

---

## Validation boundary

`ValidatedBuildPlan::new` performs structural/authority consistency validation.

Execution accepts only the validated wrapper.

This pattern remains normative.

Plan validation should evolve to check typed generation/compatibility identities rather than string emptiness once Slice 1 identities are implemented.

It still does not read files, registries, or cache.

Byte-level authority validation happens during execution/import.

---

## Archon responsibility before plan construction

Archon must already have:

```text
resolved toolchain selector
validated installed generation
selected Universe
resolved registry graph
validated Archon.lock policy
chosen source/artifact realization for each node
selected target
selected compile configuration
chosen output request
```

The plan is not a request for Archon-like policy to be performed by Telos.

---

## Telos responsibility after plan validation

Telos:

```text
opens exact source/artifact handles
checks artifact digests
validates artifact compatibility/composition
builds/imports module worlds
performs semantic analysis
freezes artifacts
lowers executable
runs when requested
```

It must not reinterpret package origins or query registries.

---

## Cache relationship

Cache lookup happens before a dependency node is expressed as:

```text
ProjectInputAuthority::Artifact
```

A cached artifact is selected because Archon has already proved/located a candidate for the exact package/build authority.

Telos still validates the artifact.

Cache miss/corruption handling is outside plan execution policy.

---

## Source fallback relationship

Explicit sequence:

```text
Plan A: dependency = Artifact(A)
    ↓ Telos rejects A

Archon receives typed failure
    ↓
Archon policy determines authoritative source exists
    ↓
Plan B: dependency = Source(S)
```

Telos never mutates Plan A into Plan B internally.

---

## Diagnostics

Plan validation errors should retain structured context.

Examples:

```text
toolchain generation mismatch
Universe compatibility mismatch
unresolved version
conflicting package authority
missing registry source digest
artifact authorization mismatch
development dependency in production plan
target/action mismatch
```

Human rendering belongs to the shared diagnostics layer.

---

## Verification requirements

Tests must prove:

```text
plan numbering independence
node order independence
registry source-digest authority
path-vs-registry distinction
artifact authorization
exact toolchain/Universe identity
source/artifact explicitness
dev-overlay restrictions
target/output consistency
```

A plan constructed from a lockfile/registry source and an equivalent plan constructed after cache deletion must normalize to the same persistent authority even if physical source/artifact paths differ.
