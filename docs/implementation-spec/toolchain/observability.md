# Toolchain Observability

**Status:** Proposed implementation specification

Observability is a correctness aid, not optional polish.

A build/package/toolchain system that cannot explain its authority decisions is difficult to debug and unsafe to optimize.

The governing rule is:

> **Every important selection, reuse, invalidation, publication, and integrity decision must have a typed reason that can be rendered for humans and machines.**

---

## Structured result architecture

Domain functions return typed reports/results.

Rendering is separate.

Bad:

```rust
fn resolve_and_print(...)
```

Preferred:

```rust
fn resolve(...) -> Result<ResolutionReport, ResolutionError>;
fn render_human(report: &ResolutionReport, ...);
fn render_json(report: &ResolutionReport, ...);
```

The same applies to:

```text
doctor
paths
toolchain which
cache stats
registry verify
artifact inspect
build explain
publication dry-run
```

---

## `archon paths`

Report type conceptually:

```rust
pub struct PathsReport {
    pub workspace: Option<PathBuf>,
    pub project_state: Option<PathBuf>,
    pub bin: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
    pub toolchains: PathBuf,
    pub registries: PathBuf,
}
```

This is the single visible source for path diagnosis.

---

## Toolchain resolution trace

Conceptually:

```rust
pub struct ToolchainResolutionTrace {
    pub command_line: Option<ToolchainSelector>,
    pub environment: Option<ToolchainSelector>,
    pub project: Option<ProjectToolchainEvidence>,
    pub user_default: Option<ToolchainSelector>,
    pub stable_fallback: Option<ToolchainVersion>,
    pub selected_by: SelectionSource,
    pub requested: ToolchainSelector,
    pub exact_version: ToolchainVersion,
    pub generation: ToolchainGenerationDigest,
    pub path: PathBuf,
}
```

Used by:

```bash
archon toolchain which --explain
```

The normal resolution code and explain code MUST share the same decision function.

---

## Build disposition

Conceptually:

```rust
pub enum BuildDisposition {
    ReusedArtifact,
    Recompiled,
    CheckedIncrementally,
}

pub enum RebuildReason {
    NoBuildRecord,
    SourceChanged,
    SemanticManifestChanged,
    ToolchainGenerationChanged,
    UniverseChanged,
    DependencyChanged { dependency: PackageIdentity },
    CompilationConfigurationChanged,
    CacheObjectMissing,
    CacheObjectCorrupt,
    CachedArtifactRejected,
    Forced,
}
```

Do not derive rebuild reason after the fact by comparing logs.

The build engine records it at the decision point.

---

## Fine-grained incremental report

When available:

```rust
pub struct IncrementalReport {
    pub modules_unchanged: u64,
    pub modules_changed: u64,
    pub modules_added: u64,
    pub modules_retired: u64,

    pub products_reused: u64,
    pub products_recomputed: u64,
    pub products_retired: u64,

    pub queries_reused: u64,
    pub queries_invalidated: u64,
    pub queries_recomputed: u64,
}
```

Counts are informational, but they must correspond to real compiler events.

Do not count "cache hit" when an artifact was opened but later rejected.

---

## Phase timing

Optional timing report:

```text
resolution
toolchain load
registry materialization
cache lookup
artifact validation/import
source discovery
parse
semantic
artifact freeze
executable lowering
runtime
```

Timing is non-authoritative telemetry and must not enter BuildKey/artifact identity.

---

## `archon explain build`

Input defaults to current root package/request.

Potential flags:

```text
--package <NAME>
--target <...>
--format json
--verbose
```

Output should explain:

```text
resolved package authority
toolchain generation
Universe
dependency authorities
BuildKey
cache record/object
disposition
rebuild reason
incremental summary
```

It should not execute a build merely to manufacture a reason unless the command is explicitly defined as "plan/explain next build."

Recommended modes:

```text
archon explain build
    explain last/current recorded disposition

archon build --explain
    perform build and emit explanation
```

Exact UI may be refined, but typed decision data is required.

---

## Cache stats

Conceptual:

```rust
pub struct CacheStats {
    pub object_count: u64,
    pub object_bytes: u64,
    pub artifact_count: u64,
    pub source_count: u64,
    pub download_count: u64,
    pub index_entries: u64,
}
```

Optional referenced/unreferenced estimates may be added.

Never claim exact reclaimable bytes unless reference analysis actually proves it.

---

## Cache verification

Return all independent findings where safe:

```text
object digest mismatch
missing indexed object
malformed index
invalid cached .telosc
orphaned object
unsupported cache schema
```

Cache corruption can be evicted/rebuilt because cache is not authority.

The report should distinguish:

```text
repaired/evicted
warning
error
```

if repair mode is added.

---

## Registry verification

Quick/full reports from Slice 2 integrate into common observability rendering.

Registry corruption is different from cache corruption.

Use different severity/actions:

```text
cache corrupt:
    delete/rebuild may be safe

registry release corrupt:
    durable authority is damaged
    do not silently reconstruct from arbitrary source
```

---

## `archon doctor`

Doctor aggregates subsystem checks.

Conceptual:

```rust
pub struct DoctorReport {
    pub checks: Vec<DoctorCheck>,
}

pub struct DoctorCheck {
    pub id: DoctorCheckId,
    pub status: DoctorStatus,
    pub summary: String,
    pub diagnostic: Option<DiagnosticDocument>,
}
```

Checks:

### Installation

```text
archon proxy found
telos proxy found
PATH ordering sane
proxy points to expected launcher architecture
```

### Host roots

```text
resolved paths
required directories readable/writable where needed
no obvious lifecycle-root aliasing
```

### Toolchain

```text
default resolves
stable/nightly records valid
selected generation exists
manifest valid
component digests valid
Universe valid
compatibility claim valid
```

### Registry

```text
local registry schema
quick integrity
```

### Cache

```text
root accessible
object/index schema readable
```

### Workspace

When inside a project:

```text
Archon.toml valid
Archon.lock consistency
project toolchain selector valid
workspace .archon writable
```

Doctor should be read-only by default.

---

## Stable diagnostic codes

Every operational error/finding should have a stable semantic code.

Examples:

```text
toolchain.selection.not_installed
toolchain.channel.dangling
toolchain.integrity.component_digest
toolchain.compatibility.query_abi

registry.release.version_conflict
registry.integrity.source_digest
registry.index.dangling

cache.object.digest_mismatch
cache.index.missing_object

build.cache.miss
build.cache.artifact_rejected
build.plan.invalid

artifact.validation.section_digest
artifact.compatibility.native_catalog

package.publish.path_dependency
package.publish.source_changed
```

Codes are for documentation/testing/automation.

Rendered wording may improve over time.

---

## JSON

Administrative report schemas should include:

```text
schema
command/report kind
structured fields
diagnostic code(s)
```

Do not expose internal Rust enum numeric discriminants.

Do not serialize `Debug`.

Absolute paths may appear in host/workspace reports when they are the actual user-facing local value; they must not be confused with persistent artifact identity.

---

## Logs versus reports

Operational logs are not a stable API.

Reports/diagnostics are.

Avoid making tests parse debug logs to prove build decisions.

---

## Privacy/locality

Observability output should not unnecessarily print:

```text
entire environment
unrelated home-directory contents
source code
registry credentials (future)
tokens/secrets
```

Verbose output may print explicit project/cache/toolchain paths because they are required for local diagnosis.

Structured bug-report export, if later added, needs deliberate redaction policy.

---

## Verification

Tests should assert:

```text
typed reason
structured report fields
plain rendering semantic content
JSON parseability/schema
stdout/stderr routing
```

Avoid brittle ANSI snapshots as sole correctness evidence.
