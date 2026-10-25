# Telos / Archon Toolchain Documentation Program — Full Requirements Analysis

**Status:** planning analysis  
**Repository:** `aureat/phalcom-lang`  
**Prepared against:** `main` at `a563731a709c23dcf44e5f7a54221da5a7eff28c`  
**Target documentation roots:**

```text
docs/specs/toolchain/
docs/implementation-spec/
```

## Executive summary

The next documentation pass should establish a complete, coherent specification for the Telos developer toolchain rather than continue adding isolated CLI or artifact notes. The repository already has a strong product-level toolchain foundation under `docs/specs/toolchain/`, and it already has implementation-spec precedents under `docs/implementation-spec/artifact-compilation` and `docs/implementation-spec/executable-products`. The new work should preserve the useful separation between those two layers while changing the implementation-spec naming convention for this program to **independent unordered descriptive files**, matching the style of `docs/specs/toolchain/`: no `01-`, `02-`, or other ordering prefixes.

The product specification must define the stable developer-facing model: project/package semantics, installed toolchains, local publication, stable/nightly channels, default selection, package publication, registry authority, host storage, incremental compilation behavior, cache semantics, artifact inspection, diagnostics, and the Archon/Telos CLI contracts. The implementation specification must then define the exact algorithms, schemas, storage transactions, Rust ownership boundaries, cache keys, proxy resolution, compatibility identities, inspection report model, diagnostic rendering architecture, concurrency semantics, failure recovery, and verification gates needed to implement that product model.

A central architectural rule should govern the whole program:

> **Archon owns orchestration, resolution, storage policy, publication, version selection, and reuse policy. Telos owns compiler correctness, artifact structure, validation, semantic realization, runtime realization, and artifact introspection. Immutable authorities are published; mutable selectors only point to immutable authorities; caches accelerate but never become authority.**

The plan also needs two subsystems that should no longer remain incidental:

1. **Artifact introspection and rich extraction.** `telos inspect` currently parses the container and reports only header and section-directory information. The CLI already reserves `modules`, `semantic`, `queries`, and `metadata`, but those topics are explicitly unavailable. This should become a first-class typed introspection subsystem able to extract bounded, validated, structured information from `.telosc` artifacts without granting runtime or compiler authority.
2. **Unified pretty diagnostics and tool output.** The repository now has a shared `phalcom-diagnostics` crate with semantic rendering roles, glyphs, source snippets, `ReportSection`, and `RenderConfig`, plus an accepted decision that the renderer remains in-house. Toolchain, registry, artifact, cache, build, and inspection failures should be expressed as structured diagnostic data and rendered through this substrate in the same visual design direction as the runtime traceback and current compiler diagnostics. They should not develop a separate `println!`-based visual language.

The final documentation program should therefore cover the entire local developer ecosystem first, while deliberately leaving remote GitHub release downloads and remote package registries as later transports over the same local authorities and transactions.

---

# 1. Current repository baseline and implications

## 1.1 Existing product specification surface

`docs/specs/toolchain/` currently contains:

```text
README.md
archon-cli.md
builds-artifacts-and-caches.md
local-registry.md
package-model-and-manifest.md
registry.md
resolved-build-plan.md
telos-cli.md
```

These documents already establish several important principles:

- Archon is the package/build/resolution orchestrator.
- Telos realizes already-resolved compilation and execution requests.
- `.telosc` artifacts are immutable compiler products.
- registry storage is authority and is distinct from cache storage;
- package releases are immutable source authorities rather than permanent bindings to one compiler artifact;
- build keys and artifact digests answer different questions;
- development targets are overlays rather than replacements for the canonical production package generation;
- artifact import is fail-closed;
- normal builds use a toolchain-pinned Universe artifact.

The new documents should refine and complete this model rather than duplicate it inconsistently.

## 1.2 Existing implementation-spec precedent

Current implementation-spec programs use a strong normative style:

```text
architecture
decisions
narrow technical specifications
verification
implementation plan
open questions
incident notes
```

They also use stable rule identifiers so source code, tests, reviews, and incidents can cite individual requirements. That discipline should be retained.

For this new program, however, the files should be unordered and independently named. Reading order, where useful, should be expressed by links in `README.md`, not encoded into filenames.

## 1.3 Existing artifact inspection surface

The current `telos-cli/src/inspect.rs` is already designed around a useful principle:

> Build report data first, render it second.

It currently exposes:

```rust
HeaderReport
SectionReport
InspectReport
```

and supports human and JSON output. It parses with `TeloscContainerView` and `ValidationLimits`.

However, current inspection is restricted to:

```text
all
header
sections
```

and explicitly rejects:

```text
modules
semantic
queries
metadata
```

even though the CLI reserves those topics.

The implementation also currently uses presentation forms such as `format!("{:?}", ...)` and manually constructed JSON. Those are acceptable as a temporary vertical slice but should not become the durable introspection protocol.

The new specification should require:

- explicit stable names instead of `Debug` strings;
- a versioned structured output schema;
- typed report models;
- bounded section decoding;
- support for all durable artifact sections;
- composition-aware validation where explicitly requested;
- rich filtering and extraction without importing an artifact into a mutable semantic/runtime authority.

## 1.4 Existing diagnostic substrate

The repository has a standalone `phalcom-diagnostics` crate exporting:

```rust
Severity
ReportNote
ReportSection
ReportSectionKind
SourceSnippet
format_diagnostic
Label
LabelKind
Snippet
ColorMode
GlyphSet
RenderConfig
Role
Styler
```

The accepted diagnostics decision (`docs/decisions/accepted/0066-diagnostics-renderer-is-in-house.md`) explicitly rules that the renderer remains in-house and that rendering should use semantic roles rather than introduce another report-rendering framework.

The current renderer already supports:

- semantic severity roles;
- Unicode and ASCII glyph sets;
- `NO_COLOR`;
- TTY-aware color selection;
- source snippets and labels;
- explanation/guidance/context/trace sections;
- traceback-specific rendering in the same visual family.

Therefore all new Archon/Telos toolchain diagnostics should build on `phalcom-diagnostics`. A second visual/reporting substrate would violate current architectural direction.

---

# 2. Documentation layering

The new documentation should define a strict authority split.

## 2.1 `docs/specs/toolchain/` — product and behavioral semantics

These documents answer questions such as:

- What does a toolchain mean to a developer?
- Where is it installed?
- How are `stable`, `nightly`, exact versions, and `default` interpreted?
- What does `archon publish` promise?
- What does deleting the cache mean?
- What does `telos inspect` expose?
- Which output is stable machine-readable protocol?
- What happens when an artifact, cache object, registry release, or selected toolchain is corrupt?
- Which command owns a decision?
- What is reproducible and what is mutable?
- Which directories may safely be deleted?

They should avoid Rust-internal implementation commitments except where necessary to define externally meaningful compatibility.

## 2.2 `docs/implementation-spec/toolchain/` — implementation architecture

Create:

```text
docs/implementation-spec/toolchain/
```

Every file in it should be independently named and unordered.

These documents answer:

- What Rust type represents a toolchain selector?
- How is the selector resolution algorithm ordered?
- How is a toolchain candidate staged and atomically published?
- Which files contain channel state?
- How is a BuildKey canonically encoded?
- What exact fields enter a source or manifest fingerprint?
- How are CAS objects stored and committed?
- How is a local registry transaction locked and recovered?
- Which `.telosc` DTOs are decoded for inspection?
- Which data structure backs JSON inspection output?
- How are rich tool diagnostics built?
- Which implementation slices and tests close each requirement?

The implementation-spec may be changed when implementation architecture changes without redefining user-facing product semantics, provided the product contracts remain intact.

## 2.3 Rule IDs

Use stable domain prefixes, for example:

```text
HOST-*      host filesystem and installation
TOOL-*      toolchain identity and installed generations
CHAN-*      stable/nightly/default selectors
PROXY-*     proxy dispatch
TCOMP-*     compatibility identity
PUBTC-*     toolchain publication
REG-*       registry semantics
PUBPKG-*    package publication
BUILD-*     build identity
CACHE-*     cache/CAS
INC-*       incremental compilation
INSP-*      artifact inspection
DIAG-*      diagnostics/rendering
OBS-*       observability
VERIFY-*    verification
```

Tests and source comments should cite these IDs when they encode durable behavior.

---

# 3. Proposed `docs/specs/toolchain/` file set

The existing files should remain. Add or substantially revise the following independent files.

```text
docs/specs/toolchain/
├── README.md
├── archon-cli.md
├── artifact-inspection.md
├── builds-artifacts-and-caches.md
├── diagnostics-and-output.md
├── host-storage-and-installation.md
├── incremental-compilation.md
├── local-registry.md
├── package-model-and-manifest.md
├── package-publication.md
├── registry.md
├── resolved-build-plan.md
├── telos-cli.md
├── toolchain-compatibility.md
├── toolchain-publication.md
└── toolchain-selection-and-channels.md
```

Not every topic must be implemented immediately, but the semantic boundaries should be specified before implementation begins.

## 3.1 `README.md`

Revise the toolchain README into the map of the complete subsystem.

It should define the top-level identities:

```text
PackageRelease
ToolchainGeneration
ToolchainChannel
ToolchainSelection
ResolvedBuildPlan
PackageGeneration
PackageArtifact
BuildKey
ArtifactDigest
ProjectIncrementalState
GlobalImmutableCacheObject
RegistryAuthority
```

It should explicitly distinguish:

```text
authority
selection
mutable workspace state
disposable cache
presentation/diagnostics
```

It should link to all independent specifications but should not prescribe a numbered reading order.

## 3.2 `host-storage-and-installation.md`

This file should close host filesystem and installation semantics.

### Required default model

For macOS and Linux developer installations, use the same logical user-scoped model:

```text
~/.local/bin/
    archon
    telos

~/.local/share/archon/
    toolchains/
    registries/
    metadata/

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

~/.config/archon/
    config.toml
```

Workspace state:

```text
<workspace>/.archon/
```

No default global:

```text
~/.archon/
```

should exist.

The specification should explain that `.archon` means **workspace-local generated state** everywhere. That is a valuable developer-facing naming invariant.

### Environment overrides

Honor XDG-style roots when present and define Archon-specific overrides only where needed:

```text
XDG_CONFIG_HOME
XDG_DATA_HOME
XDG_STATE_HOME
XDG_CACHE_HOME

ARCHON_CONFIG_HOME
ARCHON_DATA_HOME
ARCHON_STATE_HOME
ARCHON_CACHE_HOME
```

A hermetic umbrella override may be supported:

```text
ARCHON_HOME=/tmp/archon-test
```

but it should derive lifecycle-specific subdirectories rather than collapse their semantics.

### Required deletion invariant

Deleting:

```text
~/.cache/archon
```

must not remove or invalidate:

```text
installed toolchains
Universe authority
local registry releases
project source
Archon.lock
project toolchain pins
```

Deleting:

```text
<workspace>/.archon
```

must mean:

> discard workspace-generated build/incremental state and rebuild from authoritative inputs.

## 3.3 `toolchain-selection-and-channels.md`

This should define exact immutable versions, mutable channels, default selection, and project selection.

### Identity model

The following are different concepts:

| Concept | Mutable | Example |
|---|---:|---|
| Exact toolchain generation | No | `0.4.0-aarch64-apple-darwin` |
| Exact nightly generation | No | `0.5.0-nightly.2026-10-25+c08adcae` |
| `stable` channel | Yes | points to exact generation |
| `nightly` channel | Yes | points to exact generation |
| user `default` | Yes | points to selector |
| project exact pin | No | `0.4.0` |
| project channel selection | follows channel | `stable` |

`default` is **not** another channel. It is a user selection preference.

Valid examples:

```text
default -> stable -> 0.4.0
default -> nightly -> 0.5.0-nightly....
default -> 0.4.0
```

### Selection precedence

Specify:

```text
1. explicit command selector
2. explicit environment override
3. project toolchain selection
4. user default
5. configured stable fallback
6. error
```

Examples:

```bash
archon +nightly build
archon +0.4.0 build
telos +0.4.0 inspect foo.telosc
```

### Project pin file

A dedicated file is preferable to overloading package publication semantics:

```text
Archon.toolchain.toml
```

Example:

```toml
[toolchain]
channel = "stable"
```

or:

```toml
[toolchain]
version = "0.4.0"
```

The specification should prohibit specifying both.

This file is developer/workspace selection policy. A registry consumer does not inherit the dependency's development-toolchain pin.

### Missing versions

Initially, missing exact versions should fail explicitly rather than trigger network installation:

```text
error: required toolchain 0.4.0 is not installed
```

Remote auto-install policy belongs to a future distribution specification.

## 3.4 `toolchain-compatibility.md`

Define compatibility independently from human version numbers.

A compiler version label alone is not enough to decide artifact reuse.

The compatibility identity should cover at minimum:

```text
container schema compatibility
semantic model version
stable identity schema
module semantic ABI
semantic artifact ABI
query fingerprint ABI
native surface schema
native catalog fingerprint
type metadata schema
portable executable/runtime ABI
other compiler-generation schema versions that affect durable meaning
```

The specification should distinguish:

```text
ToolchainVersion
ToolchainCompatibilityIdentity
ToolchainCompatibilityDigest
```

The compatibility digest is useful for indexing and early rejection. Telos remains the final artifact compatibility validator.

## 3.5 `toolchain-publication.md`

This file should define local toolchain release engineering.

A critical distinction should be made between:

```text
building/publishing a toolchain from the Telos source repository
```

and:

```text
installing/selecting an already-built toolchain
```

### Recommended contributor workflow

Do not require an already-installed Archon generation to build a new Archon/Telos generation from Rust source. That creates an unnecessary bootstrap ambiguity.

Use repository release automation, preferably an `xtask`:

```bash
cargo xtask toolchain publish-local --version 0.4.0-dev.1
```

Convenience variants:

```bash
cargo xtask toolchain publish-local --nightly
cargo xtask toolchain publish-local --version 0.4.0 --promote stable
cargo xtask toolchain publish-local --nightly --promote nightly
```

The xtask should call shared library code for toolchain assembly/validation/installation rather than implement a separate storage protocol.

### Publication phases

The product contract should be:

```text
build candidate
validate candidate
assemble immutable toolchain generation
publish locally atomically
optionally move a channel
```

Promotion must remain observable and separable.

### Immutable publication

If the exact version already exists:

- identical authority → report already installed/published;
- different authority → fail;
- never overwrite.

### Stable/nightly constraints

Recommended semantics:

- `stable` may only point to release-grade versions;
- `nightly` may point to a nightly generation;
- arbitrary development versions may be selected exactly or set as user default;
- moving a channel never mutates the underlying generation.

## 3.6 `package-publication.md`

Define `archon publish`.

Initial behavior:

```bash
archon publish
```

means:

```text
publish current package to registry "local"
```

with optional explicit spelling:

```bash
archon publish --registry local
```

### Preparation

Archon should:

```text
validate Archon.toml
validate package identity/version
resolve publication-relevant dependencies
reject or normalize unsupported mutable path authority
construct canonical source snapshot
compute source digest
perform required build/check/test gates
construct PublishCandidate
publish transactionally to registry backend
optionally populate compatible artifact cache
```

### Dry run

Specify:

```bash
archon publish --dry-run
```

showing:

```text
package coordinate
registry
included files
excluded files
source digest
manifest digest
normalized dependencies
validation/build/test results
whether the coordinate already exists
```

### Immutability

Republishing an identical release may be idempotent. Republishing the same `(registry, package, version)` with different immutable authority must fail.

## 3.7 `local-registry.md`

Retain the existing conceptual work but harmonize it with the new host-storage specification.

The local registry should live under:

```text
~/.local/share/archon/registries/local/
```

under the proposed cross-platform user layout.

Conceptual layout:

```text
registry.toml
index/
releases/
    <package>/
        <version>/
            release.toml
            source.tar
.staging/
```

The registry remains source/release authority. Compatible `.telosc` objects remain cache objects.

The specification should define:

- canonical source-tree digest;
- regular-files-only initial policy;
- no symlink traversal;
- deterministic snapshot;
- transaction lock;
- atomic release publication;
- atomic index update;
- conflict detection;
- corruption behavior;
- registry verification;
- no cache dependence.

## 3.8 `builds-artifacts-and-caches.md`

Keep this file as the broad product-level build/cache specification.

Revise it to reference the dedicated incremental-compilation specification and the host-storage layout.

It should retain the distinction:

```text
BuildKey -> ArtifactDigest
```

and explicitly state:

```text
project-local incremental state != global immutable cache
```

## 3.9 `incremental-compilation.md`

Give incrementality its own product-level contract.

Three mechanisms must remain distinct:

### Whole-package artifact reuse

Question:

> Can this package compilation be skipped entirely?

Persistence:

```text
cross-process
```

Mechanism:

```text
BuildKey -> validated .telosc artifact
```

### Retained live compiler session

Question:

> If a package must be recompiled, can only affected semantic products be recomputed?

Persistence:

```text
workspace/process lifecycle
```

Mechanism:

```text
SemanticWorkspaceSession / ProgramCompilationSession
```

### Artifact-seeded fine-grained reuse

Question:

> Can a fresh process reuse eligible compiler products from the previous immutable generation of the same package?

Persistence:

```text
cross-process compiler-product reuse
```

Mechanism:

```text
previous generation .telosc + stable receipts/fingerprints
```

The specification should explicitly state that these are complementary and must not be merged into one ambiguous “incremental cache.”

## 3.10 `artifact-inspection.md`

This should be a substantial new specification and first-class tooling subsystem.

See section 7 of this analysis for detailed requirements.

## 3.11 `diagnostics-and-output.md`

Define one visual and structured output direction for:

```text
compiler diagnostics
runtime tracebacks
toolchain-selection failures
build failures
cache integrity errors
registry errors
package publication failures
artifact verification failures
artifact inspection warnings
doctor/verification output
```

See section 8.

## 3.12 `archon-cli.md`

Extend it with exact command families for:

```text
archon toolchain ...
archon registry ...
archon package ...
archon artifact ...
archon cache ...
archon paths
archon doctor
archon explain ...
archon publish
```

Do not let this file duplicate the semantics of the dedicated subsystem specs; it should define CLI grammar, command ownership, selectors, exit behavior, and links.

## 3.13 `telos-cli.md`

Expand `telos inspect` and `telos verify` semantics and make output rules consistent with `diagnostics-and-output.md`.

Telos must remain low-level:

```text
no package resolution
no channel selection policy beyond proxy dispatch
no registry search
no cache policy
```

---

# 4. Proposed `docs/implementation-spec/toolchain/` file set

Create unordered independent files:

```text
docs/implementation-spec/toolchain/
├── README.md
├── architecture.md
├── artifact-inspection.md
├── build-identity-and-cache.md
├── diagnostics-and-rendering.md
├── host-paths.md
├── incremental-compilation.md
├── local-registry.md
├── observability.md
├── package-publication.md
├── proxy-and-selection.md
├── toolchain-compatibility.md
├── toolchain-publication.md
├── verification.md
├── implementation-plan.md
├── open-questions.md
└── current-tree-baseline.md
```

The files are not numbered and are individually citeable.

---

# 5. Implementation architecture requirements

## 5.1 `architecture.md`

This file should establish the system ownership model.

### Authorities

```text
SOURCE / RELEASE AUTHORITY
    Archon.toml
    immutable registry release
    mutable path source authority

TOOLCHAIN AUTHORITY
    exact installed toolchain generation
    exact Universe artifact
    compatibility identity

RESOLUTION AUTHORITY
    Archon resolution
    Archon.lock
    ResolvedBuildPlan

LIVE COMPILER AUTHORITY
    SemanticWorkspaceSession
    ProgramCompilationSession

IMMUTABLE COMPILER AUTHORITY
    package.telosc

CACHE INDEX
    BuildKey -> ArtifactDigest

PRESENTATION
    inspection reports
    diagnostics
    JSON output
```

### Core implementation invariants

Suggested rules:

**ARCH-I1 — Archon owns orchestration.**  
Telos does not discover registries, choose versions, choose channels, or choose cache objects.

**ARCH-I2 — Telos validates exact compiler authority.**  
No Archon cache decision bypasses artifact validation.

**ARCH-I3 — Cache is disposable.**  
Deleting cache cannot erase installed toolchain or package-release authority.

**ARCH-I4 — Installed generations are immutable.**  
An exact toolchain version is never modified in place.

**ARCH-I5 — Mutable names are references.**  
`stable`, `nightly`, and `default` resolve to immutable exact generations.

**ARCH-I6 — `.telosc` is an immutable completed generation.**  
It is not mutable workspace state.

**ARCH-I7 — Fine-grained workspace state is local.**  
Mutable compiler/session state stays under `<workspace>/.archon` initially.

**ARCH-I8 — Publication is transactional.**

**ARCH-I9 — Inspection is read-only.**  
Inspection must not publish compiler/runtime authority as a side effect.

**ARCH-I10 — Diagnostics are data first.**  
Domain layers return structured errors/reports; only CLI/rendering layers produce terminal presentation.

---

# 6. Toolchain publication implementation requirements

## 6.1 Build/release automation boundary

Implement repository-maintainer publication through an `xtask` or equivalent repository-owned release tool:

```text
xtask/
    toolchain build
    toolchain verify
    toolchain publish-local
```

The reason is architectural:

- an installed `archon` proxy selects an already-existing toolchain;
- building Archon/Telos from their Rust source tree is release-engineering/bootstrap work;
- end-user toolchain management should not require the installed version to understand Rust workspace build internals.

The xtask should delegate final installation to a shared library used by Archon tooling where possible.

## 6.2 Candidate model

Conceptually:

```rust
pub struct ToolchainCandidate {
    pub version: ToolchainVersion,
    pub host: HostTriple,
    pub revision: RevisionId,
    pub source_state: SourceStateIdentity,
    pub archon_binary: PathBuf,
    pub telos_binary: PathBuf,
    pub universe_artifact: PathBuf,
    pub compatibility: ToolchainCompatibilityIdentity,
    pub component_digests: ComponentDigests,
}
```

No exact public Rust spelling is required by the product spec, but the implementation-spec should define one canonical domain object.

## 6.3 Candidate pipeline

```text
workspace
    ↓
build release binaries
    ↓
obtain/build Universe
    ↓
validate compiler + Universe
    ↓
run publication gates
    ↓
derive compatibility
    ↓
assemble staging directory
    ↓
generate toolchain descriptor/manifest
    ↓
hash components
    ↓
self-verify candidate
    ↓
atomic publication into toolchain store
```

## 6.4 Installed layout

Conceptual exact generation:

```text
~/.local/share/archon/toolchains/
└── 0.4.0-aarch64-apple-darwin/
    ├── toolchain.toml
    ├── manifest.json
    ├── bin/
    │   ├── archon
    │   └── telos
    └── lib/
        └── telos/
            └── universe.telosc
```

A developer version may include more provenance in its exact generation key.

## 6.5 Manifest authority

Generated manifest should contain:

```text
schema version
exact toolchain version
host target
source revision
dirty/source-tree identity if applicable
component relative paths
component digests
Universe artifact digest
compatibility digest
capability information
```

Do not make a free-form `compatibility = "foo"` string the authority.

## 6.6 Local publication transaction

```text
toolchains/.staging/<unique>/
    ↓ complete + verify
atomic rename
    ↓
toolchains/<exact-generation>/
```

If the destination exists, compare immutable authority.

No overwrite.

## 6.7 Channel promotion transaction

Channel updates occur only after the generation exists and validates.

Represent channels as metadata rather than mutable toolchain directories.

For example:

```text
~/.local/state/archon/channels/stable
~/.local/state/archon/channels/nightly
```

or a versioned channels file.

Update by atomic replacement.

Block states in which a channel references a missing generation.

## 6.8 Version derivation

Nightly exact identity should include enough information to avoid same-day collision:

```text
base semantic version
nightly date
source revision
possibly source-tree digest for dirty local development builds
host target
```

Do not use `nightly` itself as the exact version.

---

# 7. Artifact inspection and rich extraction subsystem

This is a major new requirement.

## 7.1 Goals

The subsystem must support:

1. human inspection of an artifact;
2. machine-readable extraction;
3. forensic analysis of corrupt/incompatible artifacts;
4. compiler-developer visibility into persisted semantic/query products;
5. verification of provenance, compatibility, and cross-section relationships;
6. tooling integrations without requiring the caller to import the artifact as live compiler/runtime authority.

## 7.2 Architectural separation

Define layers:

```text
bytes
  ↓
ContainerInspection
  ↓
DecodedArtifactInspection
  ↓
ResolvedArtifactInspection (optional external composition)
  ↓
InspectionReport
  ↓
HumanRenderer / JsonRenderer
```

### Container inspection

Safe for structurally parseable artifacts and reports:

```text
header
section directory
section sizes
schemas
digests
capabilities
```

### Decoded artifact inspection

Bounded decoding of individual sections:

```text
module world
semantic world
query image
metadata
executable
presentation/source-map sections if present
```

This is still read-only DTO inspection.

### Resolved/composed inspection

Optional mode with explicit Universe/dependency artifacts:

```text
resolve external module/declaration identities
verify package composition
resolve imported ownership
validate executable against composed authority
```

This mode must never silently search for dependencies.

## 7.3 Report data model

Replace the small monolithic `InspectReport` with a structured versioned model.

Conceptually:

```rust
pub struct ArtifactInspectionV1 {
    pub summary: ArtifactSummaryV1,
    pub header: HeaderInspectionV1,
    pub sections: Vec<SectionInspectionV1>,
    pub modules: Option<ModuleWorldInspectionV1>,
    pub semantic: Option<SemanticInspectionV1>,
    pub queries: Option<QueryInspectionV1>,
    pub metadata: Option<MetadataInspectionV1>,
    pub executable: Option<ExecutableInspectionV1>,
    pub validation: InspectionValidationV1,
}
```

The human renderer may omit detail. JSON should expose the typed model.

## 7.4 Summary topic

Default:

```bash
telos inspect foo.telosc
```

should answer quickly:

```text
package/version
artifact digest
source/interface/semantic/query/metadata digests
container schema
semantic model
compatibility vector summary
capabilities
module count
external package/project count
declaration/type/conformance counts
query count
metadata counts
executable availability
entry point
section sizes
validation status
```

## 7.5 Header topic

Expose every compatibility field with explicit names.

Never use Rust `Debug` output as stable protocol.

## 7.6 Section topic

For each section:

```text
kind
schema version
flags
encoded bytes
decoded bytes
digest
presence requirement
capability relationship
validation status
```

## 7.7 Module inspection

Support:

```text
owned modules
stable module identities
module kinds
parents/children
exposed children
imports/links
external modules
external projects/packages
entry module
initialization order
topology fingerprints
interface fingerprints
dependency fingerprints
```

Filters:

```bash
telos inspect foo.telosc modules
telos inspect foo.telosc modules --module foo.bar
```

## 7.8 Semantic inspection

Do not dump opaque Rust internals. Define user/compiler-developer concepts.

At minimum:

```text
declarations by kind
callables
classes
traits
data/enums
aliases
generic parameters
constraints
impls/conformances
witnesses
static constants
runtime requirements
stable declaration identities
semantic roots
type graph summary
```

Detailed selection should be possible by stable identity.

## 7.9 Query image inspection

Expose:

```text
query count by kind
persisted product count
dependency evidence count
product fingerprints
dependency fingerprints
owner
status/disposition
root classification
query ABI version
```

Detailed query dependency graphs should be opt-in because they can be large.

Useful forms:

```bash
telos inspect foo.telosc queries --summary
telos inspect foo.telosc queries --kind callable-body
telos inspect foo.telosc queries --owner foo.Widget.run
```

## 7.10 Metadata inspection

Expose durable metadata semantically:

```text
type nodes
kind nodes
scoped types
runtime roots
callable descriptors
fields
static constants
source references
extension records
pool counts
package digest
metadata schema
```

The output must distinguish compiler semantic authority from runtime metadata representation.

## 7.11 Executable inspection

When `PORTABLE_EXECUTABLE` is present, expose:

```text
entry
module initializer map
prototype count
prototype stable identities
frame/max-slot information
constants
captures/upvalues
field-layout requirements
control-flow summary
native/runtime requirements
source spans/source maps where available
```

A detailed mode may provide disassembly, but disassembly should be a distinct structured view, not an unbounded default dump.

## 7.12 Provenance and compatibility inspection

Add an explicit compatibility/provenance view:

```bash
telos inspect foo.telosc compatibility
```

show:

```text
package identity
source digest
artifact digest
semantic model version
stable identity schema
module ABI
semantic ABI
query ABI
native schema/fingerprint
type metadata schema
executable ABI
capabilities
```

When supplied an explicit toolchain:

```bash
telos verify foo.telosc --toolchain ...
```

or equivalent resolved authority, report exactly which compatibility dimension mismatches.

## 7.13 Rich extraction and structured output

JSON should be a real serialization model, not hand-built strings.

Require:

```text
inspection schema version
stable enum spellings
explicit optional fields
integer/string representations defined
no ANSI
no Debug formatting
no absolute host paths unless the artifact actually contains them
```

Potential output:

```bash
telos inspect foo.telosc semantic --format json
```

Machine output goes to stdout. Diagnostics go to stderr.

## 7.14 Inspection safety

Artifacts are untrusted input.

All inspection decoding must:

```text
use ValidationLimits
use cumulative AllocationBudget where applicable
reject unsupported schema
bound counts and decoded bytes
avoid runtime initialization
avoid code execution
avoid source fallback
avoid registry/cache lookup unless explicitly requested by higher-level orchestration
```

A corrupt semantic section should produce a structured artifact diagnostic, not panic.

## 7.15 Inspection versus verification

Keep distinct semantics:

```text
inspect:
    extract and present facts
    perform required local structural validity checks

verify:
    answer whether the artifact is valid for a specified authority/context
```

`inspect` may include validation status, but must not imply that a package composes with a particular Universe/dependency set unless those were explicitly supplied.

## 7.16 Future artifact diff

Reserve design room for:

```bash
telos inspect --diff old.telosc new.telosc
```

or:

```bash
telos artifact diff old.telosc new.telosc
```

Important dimensions:

```text
header/compatibility changes
module changes
interface changes
semantic surface changes
query/product changes
metadata changes
executable changes
```

Do not make this a first milestone requirement, but design report types so comparison is possible.

---

# 8. Diagnostics and rendering subsystem

## 8.1 Governing rule

> **Errors and reports are structured data first. Human terminal output and JSON are renderings of the same semantic event.**

## 8.2 Reuse `phalcom-diagnostics`

Do not create a separate Archon renderer.

Use/extend:

```text
Severity
Role
RenderConfig
GlyphSet
Styler
SourceSnippet
ReportSection
ReportNote
format_diagnostic
```

The visual direction should remain consistent with runtime tracebacks:

```text
semantic color roles
blue locations
bold identifiers
red primary error/span
cyan help
dim rails
Unicode box drawing with ASCII fallback
```

Toolchain diagnostics need not literally look like stack tracebacks, but they should clearly belong to the same product family.

## 8.3 Structured diagnostic model

The current `format_diagnostic` API can remain a renderer, but toolchain layers should own protocol-neutral diagnostic values.

Conceptually:

```rust
pub struct DiagnosticDocument {
    pub code: DiagnosticCode,
    pub severity: Severity,
    pub title: String,
    pub labels: Vec<DiagnosticSourceLabel>,
    pub sections: Vec<DiagnosticSection>,
    pub notes: Vec<DiagnosticNote>,
    pub causes: Vec<DiagnosticCause>,
}
```

Potential section forms should include:

```text
paragraph
key/value facts
list
table
source snippet
trace
cause
```

The current `ReportSection { lines }` may initially render these after formatting, but the domain model should not require callers to precompose terminal layout.

## 8.4 Stable diagnostic codes

Examples:

```text
toolchain.selection.not_installed
toolchain.install.version_conflict
toolchain.compatibility.mismatch
registry.publish.version_conflict
registry.integrity.source_digest_mismatch
package.publish.path_dependency
artifact.validation.section_digest_mismatch
artifact.validation.unsupported_schema
artifact.composition.missing_dependency
cache.object.corrupt
build.cache.miss
build.plan.invalid
```

The human title may evolve; the code is the stable automation/documentation reference.

## 8.5 Example: toolchain selection

Desired direction:

```text
error[toolchain.selection.not_installed]: required toolchain `0.4.0` is not installed

  context:
    requested by: project toolchain file
    project: /work/foo
    selector: 0.4.0

  available:
    stable   -> 0.3.2
    nightly  -> 0.4.0-nightly.2026-10-25+c08adcae

  help: run `archon toolchain list`
```

## 8.6 Example: artifact integrity

```text
error[artifact.validation.section_digest_mismatch]: query image failed integrity validation

  context:
    artifact: foo.telosc
    package: foo@1.2.0
    section: query_image
    schema: 4

  expected: 7ea2…
  observed: 2b41…

  help: rebuild the artifact from authoritative source; do not reuse this cached object
```

This should use the same severity, identifier, rail, context, and help roles as compiler/runtime diagnostics.

## 8.7 Example: package publication conflict

```text
error[registry.publish.version_conflict]: `slotmap@0.1.1` already exists in registry `local`

  existing source: blake3:…
  candidate source: blake3:…

  note: published package versions are immutable
  help: publish the changed package under a new version
```

## 8.8 Output routing

Specify globally:

```text
primary command data -> stdout
diagnostics -> stderr
JSON primary data -> stdout, no ANSI
JSON diagnostic stream -> explicitly versioned mode, no ANSI
```

`telos inspect --format json` must not interleave human diagnostics on stdout.

## 8.9 Color/plain flags

Both Archon and Telos should converge on:

```text
--color auto|always|never
--plain
NO_COLOR
```

with one `RenderConfig` construction path.

## 8.10 Width and non-TTY behavior

Use the shared diagnostic width model. No command should invent its own raw ANSI or box characters.

## 8.11 Error ownership

Domain errors should preserve structured context until the CLI boundary.

Avoid broad `.to_string()` collapse for errors that need:

```text
package identity
artifact digest
section kind
registry
toolchain selector
expected/observed compatibility
source path/span
```

Implement conversions:

```text
domain error -> DiagnosticDocument
```

near CLI/tooling boundaries.

## 8.12 Tracebacks remain specialized

Runtime tracebacks remain a specialized report surface with frame ordering, source caret, core-frame elision, fiber boundaries, and JSON frame sequence.

The toolchain specification should require visual composition with the same renderer substrate, not force every build/toolchain error into traceback semantics.

---

# 9. Host path implementation requirements

`host-paths.md` should define one canonical resolver.

Conceptually:

```rust
pub struct ArchonHostPaths {
    pub bin: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
}
```

Derived paths:

```text
toolchains
registries
channels
logs
objects
downloads
sources
```

All commands must use this resolver.

No subsystem should independently construct:

```text
$HOME/.cache/archon
```

or other host locations.

Required command:

```bash
archon paths
```

with human and JSON forms.

---

# 10. Proxy and version-selection implementation requirements

## 10.1 Stable proxies

Install only stable proxy/launcher executables in:

```text
~/.local/bin/archon
~/.local/bin/telos
```

They resolve the toolchain and dispatch to:

```text
~/.local/share/archon/toolchains/<exact>/bin/...
```

They are not overwritten whenever a channel moves.

## 10.2 Proxy algorithm

```text
parse +selector without interpreting command semantics
    ↓
locate project selection
    ↓
load user default/channel state
    ↓
resolve selector to exact generation
    ↓
validate generation existence/manifest
    ↓
prevent proxy recursion
    ↓
exec exact toolchain binary
```

## 10.3 `archon toolchain which --explain`

Must report the decision chain:

```text
CLI override
environment
project pin
user default
channel resolution
exact path
```

This is essential instrumentation for proxies.

## 10.4 Proxy recursion prevention

The implementation-spec must define how an exact generation's `archon` binary is distinguished from the proxy and how child invocations avoid redispatch loops.

Possible approaches include:

```text
dedicated binary name inside generation
resolved-generation environment marker
direct exec path that bypasses proxy
```

The exact choice should be normative at implementation level.

---

# 11. Toolchain compatibility implementation

Define a canonical compatibility record and digest.

Conceptually:

```rust
pub struct ToolchainCompatibilityIdentityV1 {
    pub semantic_model_version: u32,
    pub stable_identity_schema: u32,
    pub module_semantic_abi: u32,
    pub semantic_artifact_abi: u32,
    pub query_fingerprint_abi: u32,
    pub native_surface_schema: u32,
    pub native_catalog_fingerprint: [u8; 16],
    pub type_metadata_schema: u32,
    pub executable_abi: u32,
}
```

Encoding must be:

```text
versioned
canonical
ordered
length-delimited where variable-width data exists
stable across process/platform
independent of Debug formatting
```

The installed toolchain manifest may contain the computed digest, but load must verify it against actual component authority.

---

# 12. Package publication and registry implementation

## 12.1 Registry abstraction

The local registry should be a real implementation of a registry interface, not special code embedded in `archon publish`.

Conceptually:

```rust
trait PackageRegistry {
    fn versions(&self, package: &PackageName) -> Result<Vec<ReleaseSummary>, RegistryError>;
    fn release(&self, coordinate: &ExactPackageCoordinate) -> Result<ReleaseMetadata, RegistryError>;
    fn materialize_source(&self, release: &ExactRelease) -> Result<SourceSnapshot, RegistryError>;
    fn publish(&self, candidate: PublishCandidate) -> Result<PublishedPackageReceipt, RegistryError>;
}
```

Remote registries can later implement the same semantics.

## 12.2 `PublishCandidate`

Must contain normalized immutable authority:

```text
package identity
version
canonical source snapshot
source digest
manifest digest
normalized dependency requirements
publication schema
optional derived-artifact evidence/hints
```

No live checkout path belongs to release identity.

## 12.3 Path dependencies

A publishable registry release should not depend on mutable path authority.

Initial policy should fail with a clear diagnostic unless a future normalization rule deliberately converts those dependencies to registry requirements.

## 12.4 Publication transaction

```text
acquire coordinate/package publication lock
verify no conflicting release
write staging release
verify metadata
verify source digest
atomically publish release directory
atomically update index
release lock
```

No reader may observe an index entry before the release is complete.

## 12.5 Cache prepopulation

After successful publication, Archon may build/cache a compatible `.telosc` for the current toolchain.

That artifact is still cache, not registry release authority.

---

# 13. Build identity and cache implementation

## 13.1 Package BuildKey

Define an exact V1 schema.

Conceptually:

```rust
pub struct PackageBuildKeyV1 {
    pub schema: u32,
    pub package: StablePackageBuildIdentity,
    pub world: PackageWorldIdentity,
    pub toolchain: ToolchainCompatibilityDigest,
    pub universe: ArtifactDigest,
    pub semantic_manifest: Digest256,
    pub source: ArtifactDigest,
    pub dependencies: Box<[PackageDependencyBuildInputV1]>,
    pub configuration: CompilerConfigurationFingerprint,
}
```

Initial dependency invalidation may conservatively use exact dependency artifact digests.

Do not prematurely treat narrow interface invalidation as correctness-proven.

## 13.2 Manifest partitions

Explicitly partition:

### Semantic package inputs

```text
package identity
namespace
production target/module declarations that affect compilation
normal dependency graph
language/compiler configuration
features when introduced
```

### Target-product inputs

```text
target kind
target name
entry
lowering/runtime configuration
```

### Orchestration-only settings

```text
default-run
presentation settings
output color
progress rendering
```

A `default-run` change must not invalidate package semantic products.

## 13.3 Global object store

Under:

```text
~/.cache/archon/objects/
```

content addressed by strong digest.

Publication:

```text
write temp
compute/verify digest
validate object
atomic publish
```

A digest path must never be overwritten with different bytes.

## 13.4 Build indexes

Separate:

```text
<workspace>/.archon/... project-local build index
```

from:

```text
~/.cache/archon/indexes/... global reusable-object index
```

The project index answers what this workspace used. The global index answers which immutable object is known for a portable build identity.

---

# 14. Incremental compilation implementation

## 14.1 Stage A — whole-package artifact reuse

This should land first.

Algorithm:

```text
resolve exact graph
    ↓
compute BuildKey
    ↓
lookup record
    ↓
locate artifact object
    ↓
parse + validate artifact
    ↓
verify package/toolchain/Universe/build record
    ↓
reuse or rebuild
```

Archon owns the lookup/rebuild policy. Telos receives an exact artifact or exact source request.

## 14.2 Stage B — retained workspace compiler sessions

Use existing semantic infrastructure:

```text
SemanticWorkspaceSession
ProgramCompilationSession
```

A retained session must be keyed by enough authority to avoid cross-world reuse:

```text
workspace identity
package identity
toolchain compatibility
Universe digest
dependency generation set
compiler configuration
```

When external dependency generation changes, initial implementation should discard/reseed the session rather than hot-swap external authority unless such replacement is separately proven.

## 14.3 Stage C — artifact-seeded fine-grained reuse

A previous package generation is a **baseline**, not a dependency.

Conceptual authority:

```text
PreviousGenerationBaseline
```

Required durable receipts likely include:

```text
stable module identity
module source digest
interface digest
semantic surface digest
query/product dependency evidence
```

Reconciliation:

```text
prior generation
+ current source discovery
    ↓
unchanged / changed / added / removed
    ↓
seed eligible prior products
retire deleted authority
invalidate reverse dependencies
recompute
publish new generation transactionally
```

## 14.4 Deletion correctness

The spec must explicitly test:

```text
module deletion
declaration deletion
impl/conformance deletion
callable deletion
static constant deletion
metadata root deletion
```

Incremental result must equal cold result.

## 14.5 Differential certification

For every incremental mechanism:

```text
incremental result == cold result
```

for:

```text
diagnostics
semantic snapshot
query fingerprints
metadata
artifact bytes/digests where deterministic
runtime behavior
```

---

# 15. Observability and instrumentation

`observability.md` should make toolchain internals understandable without debug builds.

## 15.1 Required commands

```text
archon paths
archon doctor

archon toolchain list
archon toolchain show <selector>
archon toolchain which
archon toolchain which --explain
archon toolchain verify <selector>

archon registry list
archon registry show local
archon registry verify local

archon package list
archon package show <package[@version]>

archon cache path
archon cache stats
archon cache verify
archon cache clean

archon explain build
```

## 15.2 Build disposition model

Use typed reasons:

```rust
enum BuildDisposition {
    ReusedArtifact,
    Recompiled,
}

enum RebuildReason {
    NoBuildRecord,
    SourceChanged,
    SemanticManifestChanged,
    ToolchainChanged,
    UniverseChanged,
    DependencyChanged,
    ConfigurationChanged,
    CacheObjectMissing,
    CacheObjectCorrupt,
    CachedArtifactIncompatible,
}
```

The implementation may evolve, but rebuild reasons must not be inferred from rendered strings.

## 15.3 Incremental metrics

Expose, where available:

```text
modules discovered
modules unchanged
modules changed
modules added
modules retired
queries reused
queries invalidated
queries recomputed
semantic products reused
artifact cache hits/misses
bytes read/written
major phase timings
```

This should be available in verbose/explain output and eventually structured JSON.

## 15.4 `archon doctor`

Inspect:

```text
proxy paths
PATH precedence
host paths
selected/default toolchain
stable/nightly markers
toolchain manifest integrity
Telos binary
Universe artifact
compatibility identity
registry integrity
cache writability
workspace state when inside project
```

Doctor should diagnose; it should not silently mutate substantial authority unless explicitly asked to repair.

## 15.5 Structured output

Administrative and inspection commands should be designed around structured domain results so `--json` can be added consistently.

Avoid architecture where command functions directly print every intermediate fact.

---

# 16. Concurrency and crash recovery

These requirements should be explicit because publication/cache systems otherwise become subtly unsafe.

## 16.1 Logical locks

At minimum:

```text
ToolchainGenerationPublishLock(exact-generation)
ToolchainChannelUpdateLock(channel)
RegistryPublishLock(package, version)
CacheObjectPublishLock(digest)
WorkspaceStateLock(workspace)
```

The exact OS locking primitive is implementation detail.

## 16.2 Atomic state updates

Use temporary files + atomic replacement for:

```text
channel state
default-toolchain state
registry index
BuildKey index
toolchain manifests where generated
```

## 16.3 Abandoned staging

Next invocation may detect and remove/quarantine abandoned:

```text
.staging/
.tmp/
```

state.

It must never treat incomplete staging state as published authority.

---

# 17. Verification program

`verification.md` should define product-level acceptance, not only unit tests.

## 17.1 Toolchain publication

Prove:

```text
publish local exact version
run through proxy by exact version
promote nightly
select nightly
publish second immutable version
move nightly
old exact generation remains runnable
conflicting republish fails
identical republish is idempotent or explicitly reports existing
```

## 17.2 Stable/default semantics

Prove:

```text
default -> stable -> V1
stable moves -> V2
default following stable now resolves V2

default -> exact V1
stable moves -> V2
default remains V1
```

## 17.3 Project selection

Prove explicit precedence:

```text
CLI selector > env > project > user default
```

and `archon` and `telos` proxies resolve identically.

## 17.4 Local registry publication

Prove:

```text
publish A@1.0.0
consume from B
edit original A checkout
A@1.0.0 unchanged
republish changed A@1.0.0 fails
publish A@1.0.1 succeeds
delete global cache
rebuild A@1.0.0 from immutable registry source
```

## 17.5 Cache deletion

Prove cache deletion does not remove:

```text
toolchains
registry releases
channel/default state
project source
```

## 17.6 Artifact inspection

Golden/structural tests for every topic:

```text
summary
header
sections
modules
semantic
queries
metadata
executable
compatibility
```

Test:

```text
human rendering
JSON rendering
unsupported schema
truncated section
hostile counts
allocation limits
corrupt digest
optional section absence
package artifact
Universe artifact
executable package
```

JSON should be parsed as JSON in tests, not string-searched only.

## 17.7 Diagnostic rendering

Test:

```text
color always
color never
NO_COLOR
plain/ASCII
Unicode
non-TTY
width constraints
structured sections
source snippets
toolchain errors
registry errors
artifact errors
JSON/no-ANSI
stdout/stderr separation
```

Do not assert ANSI byte layout as a permanent semantic API unless specifically intended. Assert semantic fields and stable plain render where appropriate.

## 17.8 Incremental parity

Adversarial edit matrix:

| Edit | Required result |
|---|---|
| body-only change | local invalidation only where safe |
| public signature change | dependent invalidation |
| add declaration | new authority visible |
| delete declaration | prior authority retired |
| rename declaration | delete + add semantics |
| import edge change | link/topology invalidation |
| alias target change | alias dependents invalidate |
| generic constraint change | generic/header dependents invalidate |
| conformance change | dispatch/conformance dependents invalidate |
| field layout change | runtime/layout consumers invalidate |
| static constant change | dependent products invalidate |
| module deletion | all owned products retire |
| dependency generation change | external authority updates |
| dev-only edit | production package key remains valid |
| default-run edit | semantic package generation unchanged |
| toolchain compatibility change | artifact reuse rejected |
| cancellation/failure | prior generation remains authoritative |

---

# 18. Implementation plan

`implementation-plan.md` should order implementation internally even though filenames remain unordered.

Recommended slices:

## Slice A — Documentation and domain boundaries

- adopt host path model;
- freeze toolchain/version/channel vocabulary;
- freeze package-publication/local-registry vocabulary;
- define artifact-inspection topics;
- define diagnostics/output contract.

## Slice B — Shared host paths and diagnostics

- `ArchonHostPaths`;
- path overrides;
- `archon paths`;
- structured CLI diagnostic adapter around `phalcom-diagnostics`;
- shared color/plain config.

## Slice C — Local immutable toolchain store

- exact generation manifest;
- compatibility identity;
- staging + atomic install;
- local verify;
- list/show.

## Slice D — Proxies and selectors

- stable `archon`/`telos` proxy;
- exact/channel/default selectors;
- project toolchain file;
- `which --explain`.

## Slice E — Repository local toolchain publisher

- `xtask`;
- candidate build;
- Universe gate;
- component hashing;
- local publication;
- optional channel promotion.

## Slice F — Local registry backend

- registry schema;
- canonical source snapshot;
- release/index transaction;
- verification.

## Slice G — `archon publish`

- dry run;
- publish candidate;
- build/test gates;
- local registry;
- artifact cache prepopulation.

## Slice H — Artifact introspection

- typed inspection schema;
- stable names;
- JSON serialization;
- module/semantic/query/metadata decoding;
- executable inspection;
- pretty rendering;
- validation diagnostics.

## Slice I — Package artifact cache

- canonical BuildKey;
- global CAS;
- project/global indexes;
- hit/miss validation;
- explain output.

## Slice J — Retained workspace incrementality

- session lifecycle;
- invalidation metrics;
- parity tests.

## Slice K — Artifact-seeded incrementality

- per-module receipts;
- previous-generation baseline;
- deletion/retirement;
- query reuse;
- differential certification.

## Slice L — Release hardening

- doctor;
- concurrency/crash tests;
- schema migration rules;
- JSON administrative output;
- final clean-install developer acceptance.

Remote GitHub toolchain release/download and remote package registry transport come after these local authorities are stable.

---

# 19. Required cross-document decisions

The documentation program should explicitly close these questions rather than leave them implicit.

## Decision: no global `~/.archon`

`.archon` is workspace-local generated state only.

## Decision: no default `/usr/local` installation

Official installation is user-scoped. System package managers may choose their own prefixes.

## Decision: proxies on PATH

`~/.local/bin/archon` and `~/.local/bin/telos` are stable dispatchers, not the mutable selected compiler copies.

## Decision: toolchains are persistent data, not cache

Installed generations live under the persistent Archon data root.

## Decision: local registry is persistent authority, not cache

Cache deletion must not remove package releases.

## Decision: `stable` and `nightly` are mutable references

Exact generations are immutable.

## Decision: `default` is user selection, not a channel

It may point to a channel or exact generation.

## Decision: local compiler publication is release engineering

Build new Archon/Telos generations from the repository through `xtask`/shared publication code rather than assuming an old installed Archon can compile its replacement.

## Decision: `archon publish` means package publication

This avoids ambiguity with toolchain release engineering.

## Decision: inspection is data-first and read-only

No runtime initialization or semantic publication is required to inspect artifact facts.

## Decision: toolchain diagnostics use `phalcom-diagnostics`

No second renderer.

## Decision: JSON is a structured protocol

No manual `Debug`/string rendering as the durable machine format.

## Decision: package-level cache precedes fine-grained persistent query caching

Correctness and observability first.

---

# 20. Documentation amendments to existing files

The new files are not enough; existing documents should be reconciled.

## `docs/specs/toolchain/README.md`

Add:

```text
toolchain generations/channels/default
host storage roots
artifact inspection
diagnostic/output model
incremental compilation taxonomy
```

## `archon-cli.md`

Add/normalize:

```text
toolchain list/show/which/default/channel/verify
paths
doctor
publish --dry-run
registry verify
cache stats/verify
artifact inspect delegation
explain build
```

## `telos-cli.md`

Expand:

```text
inspect topics
structured inspection JSON
verify diagnostics
proxy selector behavior as a launcher concern
stdout/stderr discipline
color/plain behavior
```

## `builds-artifacts-and-caches.md`

Cross-reference:

```text
host-storage-and-installation
incremental-compilation
toolchain-compatibility
```

and distinguish project build index from global portable index.

## `local-registry.md`

Harmonize its storage path with the chosen host-path model. The current documentation contains platform-native Application Support language for macOS; this must be deliberately reconciled if the program adopts a uniform Unix-like `~/.local/...` model for macOS and Linux.

## `registry.md`

Make `PublishCandidate` semantics and registry backend boundary explicit.

## `resolved-build-plan.md`

Include exact resolved toolchain generation/compatibility and clarify that channel/default resolution is complete before the plan reaches Telos.

---

# 21. Current-tree implementation anchors for the implementation-spec

The implementation documents should cite greppable symbols rather than line numbers.

## Archon

```text
archon/src/cli.rs
archon/src/toolchain.rs
archon/src/build.rs
archon/tests/vertical.rs
```

Important anchors:

```text
Toolchain::select
Toolchain::load
ProjectGraph
Builder
Builder::built
```

## Telos CLI

```text
telos-cli/src/cli.rs
telos-cli/src/inspect.rs
```

Important anchors:

```text
InspectArgs
Topic
Format
InspectReport
report
render_human
render_json
```

## Artifact container

```text
phalcom-compiler-artifact/src/container.rs
phalcom-compiler-artifact/src/header.rs
phalcom-compiler-artifact/src/module_world*.rs
phalcom-compiler-artifact/src/query.rs
phalcom-compiler-artifact/src/metadata.rs
phalcom-compiler-artifact/src/executable/
```

Important anchors:

```text
TeloscContainerView
TeloscHeaderV2
ModuleWorldV5
SemanticWorldV4
QueryImageV4
MetadataSectionV1
ExecutableImageV1
ValidationLimits
```

## Compiler artifact loading

```text
phalcom-core/src/modules/telosc_staging.rs
phalcom-core/src/modules/telosc_compiler_wire.rs
phalcom-core/src/modules/canonical_artifact.rs
phalcom-core/src/modules/package_artifact.rs
phalcom-core/src/modules/package_image.rs
```

## Incremental compiler

```text
phalcom-semantic/src/session.rs
phalcom-semantic/src/db/
phalcom-semantic/src/canonical_image.rs
```

Important anchors:

```text
SemanticWorkspaceSession
ProgramCompilationSession
dependency_fingerprint
CanonicalSemanticQueryImage
```

## Diagnostics

```text
phalcom-diagnostics/src/lib.rs
phalcom-diagnostics/src/report.rs
phalcom-diagnostics/src/snippet.rs
phalcom-diagnostics/src/style.rs

phalcom-core/src/diagnostics/traceback.rs
```

Important anchors:

```text
format_diagnostic
ReportSection
SourceSnippet
RenderConfig
Role
Styler
render_traceback
```

---

# 22. Open questions that should remain explicit

These should go into `docs/implementation-spec/toolchain/open-questions.md` until ruled.

## Cache dependency granularity

Should V1 BuildKey use exact dependency artifact digests or narrower semantic/interface digests?

Recommendation: exact artifact digest first; narrow only after differential proof.

## Project toolchain selection file

Recommendation in this analysis:

```text
Archon.toolchain.toml
```

but this should be ratified before implementation.

## macOS host-path convention

This analysis recommends one cross-platform developer CLI layout under `~/.local`, with XDG-style overrides. Existing local-registry documentation currently includes macOS Application Support paths. Resolve this explicitly; do not leave two competing conventions.

## Artifact inspection schema lifecycle

Decide whether inspection JSON schema version follows Telos CLI version or has an independent version. Recommendation: independent schema field inside output.

## Inspection detail selectors

Define how stable declaration/query identities are selected without exposing Rust-internal debug notation.

## Toolchain publisher gates

Define which checks are mandatory for:

```text
development exact version
nightly promotion
stable promotion
```

Stable should have the strongest gates.

## Dirty source publication

A local development toolchain may be built from a dirty tree, but its immutable identity must include sufficient source-state provenance. Stable publication should reject dirty trees.

## Registry package test gate

Decide whether `archon publish` always runs tests initially or supports an explicit bypass. Recommendation: strict by default; defer bypass until publication policy is mature.

## Global cache GC

Correctness semantics should be defined now; GC policy can remain deferred.

## Fine-grained executable caching

Defer until semantic incrementality is certified.

---

# 23. Definition of success

The documentation program is complete when a new implementer can answer, from the specs alone:

1. Where does Archon install its proxies?
2. Where are exact Telos toolchain generations stored?
3. What is safe to delete?
4. What does `.archon/` mean?
5. How does a new compiler build become a locally installed exact toolchain?
6. How does `nightly` move without mutating an exact generation?
7. How does `default` differ from `stable`?
8. How do `archon` and `telos` select the same exact toolchain?
9. How does a package become an immutable local registry release?
10. What does the registry retain versus the cache?
11. How can a cache be deleted and reconstructed?
12. What exactly enters a package BuildKey?
13. What are the three different forms of incremental compilation?
14. How is an artifact inspected without executing or importing it as mutable authority?
15. Which artifact facts can be extracted in JSON?
16. How are corrupt artifacts diagnosed?
17. How do toolchain/registry/build diagnostics visually relate to Telos runtime tracebacks?
18. Which structured error fields survive until rendering?
19. Which operations are atomic and which locks protect them?
20. How does the user discover why a toolchain or build was selected/rebuilt?
21. How are all of these behaviors verified against clean, hostile, corrupt, incremental, and crash/retry scenarios?

The implementation-spec is complete when it additionally answers:

- which Rust types own each identity;
- how every persistent schema is encoded and versioned;
- how every publication transaction commits;
- how every cache hit is validated;
- how every inspection topic is decoded;
- how every diagnostic becomes a renderable document;
- how cancellation and failure preserve prior authority;
- and which exact tests establish cold/incremental and source/artifact parity.

---

# 24. Final recommended documentation tree

The target should look approximately like:

```text
docs/
├── specs/
│   └── toolchain/
│       ├── README.md
│       ├── archon-cli.md
│       ├── artifact-inspection.md
│       ├── builds-artifacts-and-caches.md
│       ├── diagnostics-and-output.md
│       ├── host-storage-and-installation.md
│       ├── incremental-compilation.md
│       ├── local-registry.md
│       ├── package-model-and-manifest.md
│       ├── package-publication.md
│       ├── registry.md
│       ├── resolved-build-plan.md
│       ├── telos-cli.md
│       ├── toolchain-compatibility.md
│       ├── toolchain-publication.md
│       └── toolchain-selection-and-channels.md
│
└── implementation-spec/
    ├── artifact-compilation/
    ├── executable-products/
    └── toolchain/
        ├── README.md
        ├── architecture.md
        ├── artifact-inspection.md
        ├── build-identity-and-cache.md
        ├── current-tree-baseline.md
        ├── diagnostics-and-rendering.md
        ├── host-paths.md
        ├── implementation-plan.md
        ├── incremental-compilation.md
        ├── local-registry.md
        ├── observability.md
        ├── open-questions.md
        ├── package-publication.md
        ├── proxy-and-selection.md
        ├── toolchain-compatibility.md
        ├── toolchain-publication.md
        └── verification.md
```

This gives Telos a documentation architecture that matches the intended software architecture:

```text
product semantics
    ↓
implementation architecture
    ↓
typed domain APIs
    ↓
validated immutable authorities
    ↓
observable developer tooling
```

The highest-priority architectural work to specify before code changes is:

```text
host paths
toolchain exact-version/channel/default semantics
toolchain publication transaction
proxy dispatch
toolchain compatibility identity
package publication transaction
local registry authority
artifact inspection data model
shared diagnostics/output contract
BuildKey and cache ownership
incremental compilation taxonomy
observability and verification
```

Once those contracts are stable, the implementation can proceed in slices without forcing each implementer to rediscover storage, authority, versioning, rendering, or incremental semantics independently.
