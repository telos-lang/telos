# ARTF006.C1 — Archon Project & Dependency Management Closure Report

**Document type:** implementation requirements + integrated implementation specification + patch-grade execution guidance
**Scope:** `archon new`, `archon init`, `archon add`, `archon remove`, `archon fetch`, `archon update`, dependency resolution, `Archon.lock`, registry materialization/cache authority, project graph construction, build integration, tree/metadata inspection, transactional project state
**Repository baseline:** current `main` inspected on 2026-10-29
**Compatibility policy:** no backwards-compatibility constraint; prefer the clean long-term architecture
**Primary objective:** close the remaining structural correctness gaps after the ARTF006.C1 command-surface implementation

---

## 1. Executive decision

The remaining Archon work is not primarily a command-surface feature problem. The command surface is sufficiently developed. The closure work is architectural:

> **Archon must have exactly one dependency-resolution authority, and the exact graph produced by that authority must be the graph passed into build planning, inspection, lockfile persistence, and all mutation commands.**

The current implementation already contains most of the required pieces, but they are split across competing paths:

```text
archon/src/resolve.rs
    resolve_project_graph(...)
        understands lockfiles
        understands registry releases/cache
        enforces one-version-per-package
        understands --locked / --offline

archon/src/build.rs
    ProjectGraph::load(...)
    ProjectGraph::visit(...)
    ProjectGraph::resolve_dependencies(...)
        independently constructs the graph used by Builder

archon/src/cli.rs
    Session::open(...)
    Session::open_project(...)
        may run resolve_project_graph(...)
        discards its ProjectGraph
        then calls ProjectGraph::load(...)
```

That split must be removed before ARTF006.C1 can be considered structurally complete.

The target architecture is:

```text
project discovery
      │
      ▼
manifest + existing lock snapshot
      │
      ▼
one pure DependencyResolver
      │
      ├── path authority
      ├── exact registry authority
      ├── authenticated materialized source cache
      ├── single-version invariant
      ├── --locked / --offline / unlock policy
      └── dev-dependency root policy
      │
      ▼
ResolutionResult
      ├── exact ProjectGraph
      ├── candidate Archon.lock
      ├── resolution-change report
      └── typed provenance
      │
      ├──────────────► Builder / ResolvedBuildPlan
      │
      ├──────────────► tree / metadata
      │
      └──────────────► transactional persistence
```

The governing implementation rule for the patch is:

> **Resolve once. Retain that graph. Build that exact graph. Persist that exact graph transactionally.**

---

# 2. Current implementation baseline

The implementation already has useful foundations that should be preserved.

## 2.1 Existing useful ownership boundaries

### `archon/src/resolve.rs`

Current responsibilities include:

```rust
ResolveOptions
ResolveError
resolve_project_graph(...)
visit_node(...)
resolve_dependency_edge(...)
find_cached_registry_package(...)
```

It already has:

- lockfile loading;
- `--locked`;
- `--offline`;
- registry source selection;
- cache fallback;
- highest matching non-yanked release selection;
- root-only development-dependency traversal;
- package-version conflict detection;
- lockfile construction.

### `archon/src/build.rs`

Current graph/build types include:

```rust
GraphNode
ProjectGraph
Builder
BuiltPackage
RootRequest
RootOutcome
```

The `Builder` boundary is conceptually correct: it consumes a resolved graph and translates it to a compiler-owned `ResolvedBuildPlan`.

The problem is not `Builder`. The problem is that `ProjectGraph` also owns an independent resolver.

### `telos-modules/src/manifest_edit.rs`

The existing:

```rust
ManifestDocument
MutationOutcome
ManifestDocument::upsert_dependency(...)
ManifestDocument::remove_dependency(...)
```

is the correct source-preserving ownership boundary for `Archon.toml` edits. Keep it.

### `archon/src/tx.rs`

Existing primitives:

```rust
PackageLock
atomic_write(...)
```

are the beginnings of the correct transaction layer. They need to become cross-platform and project-state-aware.

### `telos-core/src/toolchain/plan.rs`

The compiler build-plan model is already ahead of the current Archon resolver. It has:

```rust
pub enum PackageOrigin {
    Workspace,
    Path,
    Registry {
        registry: String,
        source_digest: [u8; 32],
    },
}
```

Therefore Archon must preserve registry provenance instead of flattening every dependency to `PackageOrigin::Path`.

### Existing registry architecture specification

`docs/implementation-spec/toolchain/registry-backend.md` already defines the correct target direction:

```rust
RegistryId
PackageReleaseCoordinate
ExactPackageRelease
ReleaseMetadataV1
PackageRegistry
RegistryManager
```

and explicitly requires exact registry source digest authority.

The implementation patch should converge on that model rather than adding another intermediate identity system.

---

# 3. Normative invariants

These invariants are mandatory completion criteria.

## INV-R1 — one graph authority

For any command operating on dependencies:

```text
Archon.toml
+
Archon.lock
+
resolution policy
+
registry/cache state
```

must produce exactly one `ProjectGraph`.

No second graph walk may reinterpret requirements after the resolver returns.

---

## INV-R2 — exact locked graph

When `--locked` is active:

```text
graph used by Builder == graph authorized by Archon.lock
```

for all relevant observable fields:

```text
package identity
version
source class
registry id
source digest
dependency edges
root package identity
```

A requirement merely matching the locked version is not sufficient.

---

## INV-R3 — graph/build provenance preservation

A graph node must preserve whether it came from:

```text
workspace root
path dependency
registry release
```

A registry node must retain:

```text
RegistryId
exact Version
SourceDigest
materialized source location
```

`Builder` must map that to:

```rust
PackageOrigin::Registry {
    registry,
    source_digest,
}
```

and never report it as `PackageOrigin::Path`.

---

## INV-R4 — pure resolution

Dependency resolution must not persist `Archon.lock` or mutate `Archon.toml`.

The resolver computes:

```text
candidate graph
candidate lock
candidate resolution report
```

Persistence is owned by the transaction/command layer.

This makes:

```text
--dry-run
candidate validation
read-only tree
metadata
transaction rollback
failure injection
```

correct by construction.

---

## INV-T1 — mutation atomicity

A failed:

```text
archon add
archon remove
archon update
```

must not leave a partially committed manifest/lock pair.

At minimum, synchronous failure must restore the pre-operation state.

Crash recovery must have a deterministic policy and must not silently treat a mixed manifest/lock generation as valid.

---

## INV-T2 — dry run means zero durable mutation

`archon update --dry-run` must never temporarily remove, replace, or rewrite `Archon.lock`.

No restore-after-write strategy is acceptable.

---

## INV-L1 — authoritative writes never fail silently

The following operations must propagate failures:

```text
save Archon.lock
remove Archon.lock
write Archon.toml
publish cache entry
restore transaction state
```

No authoritative state write may use:

```rust
let _ = ...
.ok()
if let Ok(...)
```

unless the operation is explicitly classified as best-effort.

---

## INV-C1 — cache hit means authenticated exact release

A registry cache hit must be authorized by:

```text
RegistryId
PackageName
Version
SourceDigest
```

Existence of `Archon.toml` is not sufficient.

---

## INV-C2 — materialized release publication is atomic

The final cache path must not become visible until:

```text
source materialization complete
release structure validated
manifest validated
package/version validated
source digest validated
```

Partial copies must never be reusable cache hits.

---

## INV-C3 — registry logical identity is not a filesystem path

Follow the existing registry spec:

```text
RegistryId::local() == "local"
```

Do not encode a local registry root path into durable registry identity.

Different source contents at the same logical coordinate are distinguished by `SourceDigest`; a conflicting immutable release is an integrity failure.

---

## INV-P1 — path normalization is lossless

A path written into `Archon.toml` must round-trip to the exact dependency directory.

If the manifest path format is UTF-8, reject non-UTF-8 paths rather than using `to_string_lossy()`.

---

## INV-S1 — successful scaffolding is runnable/checkable by construction

`archon new` and `archon init` must either:

- create a structurally valid package matching the selected template; or
- fail without leaving a misleading partial initialization.

Explicit `--bin` may not declare a missing `<namespace>.main`.

Library smoke tests may not assume scaffold-owned APIs that do not exist when initializing pre-existing source.

---

# 4. Target module structure

The patch should separate graph representation, resolution, persistence, and compilation orchestration.

Recommended structure:

```text
archon/src/
├── graph.rs             # resolved graph data only
├── resolve.rs           # pure graph solving
├── registry.rs          # registry backend / exact release authority
├── cache.rs             # authenticated materialized-source cache
├── lockfile.rs          # lock DTO + exact-lock validation/projection
├── tx.rs                # project lock, atomic files, mutation transaction
├── dep_spec.rs          # CLI dependency intent parsing
├── scaffold.rs          # new/init planning + commit
├── build.rs             # graph -> ResolvedBuildPlan -> compiler
└── cli.rs               # parse intent; no package-solving logic
```

A separate `graph.rs` is strongly recommended because the current ownership in `build.rs` encourages the wrong dependency direction:

```text
resolve.rs -> build::{GraphNode, ProjectGraph}
```

The desired layering is:

```text
graph.rs
   ▲      ▲
   │      │
resolve   build
```

Neither resolver nor graph representation should depend on build execution.

---

# 5. Patch P2.1 — extract the resolved graph model

## 5.1 Create `archon/src/graph.rs`

Move:

```rust
GraphNode
ProjectGraph
```

out of `archon/src/build.rs`.

Replace the current path-only conceptual model with explicit provenance.

Recommended shape:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedPackageSource {
    Workspace,

    Path {
        canonical_root: PathBuf,
        lock_source: String,
    },

    Registry {
        registry: RegistryId,
        version: semver::Version,
        source_digest: SourceDigest,
        materialized_root: PathBuf,
    },
}

#[derive(Clone, Debug)]
pub struct GraphNode {
    pub root_dir: PathBuf,
    pub manifest: Manifest,
    pub source: ResolvedPackageSource,
    pub dependencies: Vec<(ModuleComponent, usize)>,
    pub dev_dependencies: Vec<(ModuleComponent, usize)>,
}

#[derive(Clone, Debug)]
pub struct ProjectGraph {
    pub nodes: Vec<GraphNode>,
}

impl ProjectGraph {
    pub fn root(&self) -> usize {
        self.nodes.len() - 1
    }
}
```

### Required properties

`GraphNode::source` is mandatory.

Do not infer provenance later from:

```text
root_dir shape
cache path
whether a lock entry exists
```

Resolver authority must become data.

---

## 5.2 Delete graph resolution from `build.rs`

Remove after call-site migration:

```rust
ProjectGraph::load(...)
ProjectGraph::validate_candidate(...)
ProjectGraph::visit(...)
ProjectGraph::resolve_dependencies(...)
```

`build.rs` must not parse dependency requirements or scan registry caches.

After this patch, importing `DependencySpec` inside `build.rs` for graph traversal should no longer be necessary.

A useful review gate:

```text
grep -n "DependencySpec" archon/src/build.rs
```

should produce no package-solving use.

---

# 6. Patch P2.2 — make resolution pure

The current `resolve_project_graph` both solves and persists `Archon.lock`.

That coupling is the source of the `--dry-run` and mutation rollback problems.

## 6.1 Replace `ResolveOptions::read_only`

`read_only` should disappear from the resolver.

A pure resolver is always read-only with respect to project state.

Recommended policy:

```rust
#[derive(Clone, Debug, Default)]
pub struct ResolvePolicy {
    pub locked: bool,
    pub offline: bool,

    /// Exact package identities allowed to leave their current lock selection.
    pub unlock: BTreeSet<PackageName>,
}
```

Registry/cache handles remain input dependencies rather than persistence switches.

---

## 6.2 Add `ResolveRequest`

Recommended shape:

```rust
pub struct ResolveRequest<'a> {
    pub root_dir: &'a Path,
    pub manifest_path: &'a Path,

    /// Optional in-memory candidate used by add/remove before disk commit.
    pub root_manifest: &'a Manifest,

    pub existing_lock: Option<&'a Lockfile>,
    pub policy: &'a ResolvePolicy,
    pub registries: &'a RegistryManager,
    pub cache: &'a PackageSourceCache,
}
```

For a normal on-disk command, load the root manifest once and pass it.

For `add`/`remove`, pass:

```rust
doc.manifest()
```

without first writing `Archon.toml`.

---

## 6.3 Add `ResolutionResult`

Recommended shape:

```rust
pub struct ResolutionResult {
    pub graph: ProjectGraph,
    pub lockfile: Option<Lockfile>,
    pub changes: ResolutionChanges,
}

#[derive(Default)]
pub struct ResolutionChanges {
    pub selected: Vec<SelectedReleaseChange>,
    pub removed: Vec<LockedPackageIdentity>,
    pub lockfile_changed: bool,
}
```

`resolve_project_graph` becomes:

```rust
pub fn resolve_project_graph(
    request: &ResolveRequest<'_>,
) -> Result<ResolutionResult, ResolveError>
```

and performs **no filesystem writes except registry/cache materialization explicitly owned by the cache layer**.

Even registry/cache writes should be isolated behind `PackageSourceCache`, not arbitrary resolver filesystem operations.

---

# 7. Patch P2.3 — exact lockfile model and lock policy

## 7.1 Build a lock index once

The current resolver repeatedly performs linear:

```rust
lock.packages.iter().find(...)
```

Build:

```rust
struct LockIndex<'a> {
    by_package: HashMap<PackageIdentity, &'a LockedPackage>,
}
```

at resolver startup.

If lock schema guarantees one package name under the single-version rule, keying by normalized package identity is sufficient for V1.

Validate duplicate package identities while constructing the index.

---

## 7.2 Exact `--locked` validation

Locked mode must validate:

### Root

```text
name
namespace
version
```

### Every resolved non-root package

```text
package identity
namespace
version
source
checksum/source digest
dependency edges
```

### Package set

The lockfile must contain exactly the packages reachable under the current root manifest and root development policy.

Reject:

```text
missing package
extra stale package
changed source
changed version
changed dependency closure
changed root namespace
```

with:

```text
ARCHON-LOCKFILE-OUTDATED
```

Use more specific notes internally, but retain a stable user-facing class if desired.

---

## 7.3 Do not remove lock entries to implement update

Current `dispatch_update` mutates `Archon.lock` first and uses absence as an unlock signal.

Delete this mechanism.

Instead:

```rust
ResolvePolicy {
    unlock: ...
}
```

causes resolver selection to ignore the existing exact locked release only for those package identities.

The existing lock stays an immutable input snapshot until a successful candidate lock is produced.

---

## 7.4 Alias resolution for selective update

For:

```toml
[dependencies]
parser = { package = "parse-tools", version = "^2" }
```

the command:

```bash
archon update parser
```

must first resolve the direct binding alias:

```text
parser
  ↓
DependencySpec::Registry(package = parse-tools)
  ↓
PackageName(parse-tools)
```

and unlock `parse-tools`.

Rules:

1. direct dependency aliases are resolved first;
2. a canonical package name may identify a transitive package;
3. ambiguous/unknown requests fail explicitly;
4. do not compare raw CLI text directly to `LockedPackage.name`.

---

# 8. Patch P2.4 — make `Session` consume the resolver graph

This is the highest-priority integration patch.

## 8.1 Replace current `Session::open`

Current behavior effectively does:

```rust
if resolution_flags_present {
    let _ = resolve_project_graph(...)?;
}

let graph = ProjectGraph::load(&manifest_path)?;
```

Replace it with:

```rust
let project = locate_project(...)?;
let manifest = Manifest::load_file(&project.manifest_path)?;
let lock = Lockfile::load_from_dir(&project.root_dir)?;

let result = resolve_project_graph(&ResolveRequest {
    root_dir: &project.root_dir,
    manifest_path: &project.manifest_path,
    root_manifest: &manifest,
    existing_lock: lock.as_ref(),
    policy: &policy,
    registries: &registries,
    cache: &cache,
})?;

let graph = result.graph;
```

There must be no subsequent `ProjectGraph::load`.

Apply the same change to:

```rust
Session::open_project(...)
```

Then share a common private constructor so these two methods do not duplicate registry selection logic.

---

## 8.2 Persist candidate locks at the session boundary

Commands that permit lockfile updates may persist:

```rust
result.lockfile
```

after successful resolution.

Commands classified as read-only, including:

```text
tree
metadata
update --dry-run
```

must not persist it.

Prefer a caller-owned mode:

```rust
enum LockPersistence {
    ReadOnly,
    UpdateIfChanged,
}
```

rather than putting persistence back into the resolver.

---

## 8.3 Builder provenance fix

Current dependency plan construction uses:

```rust
PackageOrigin::Path
```

for every non-root dependency.

Replace this with provenance derived from `GraphNode::source`.

Conceptually:

```rust
fn package_origin(node: &GraphNode) -> PackageOrigin {
    match &node.source {
        ResolvedPackageSource::Workspace => PackageOrigin::Workspace,
        ResolvedPackageSource::Path { .. } => PackageOrigin::Path,
        ResolvedPackageSource::Registry {
            registry,
            source_digest,
            ..
        } => PackageOrigin::Registry {
            registry: registry.as_str().to_owned(),
            source_digest: source_digest.into_bytes(),
        },
    }
}
```

Use this everywhere a dependency identity is created.

This is mandatory because `telos-core` already treats registry authority as semantically distinct from mutable path source.

---

# 9. Patch P2.5 — typed registry authority

Do not grow the current stringly `RegistrySource` API indefinitely.

Converge on the already-written registry backend implementation spec.

## 9.1 Required types

Implement or promote:

```rust
RegistryId
PackageReleaseCoordinate
SourceDigest
ExactPackageRelease
ReleaseMetadataV1
RegistryManager
```

Initial built-in logical identity:

```text
local
```

The durable logical ID is not the selected host path.

---

## 9.2 Replace `LocalRegistry { id: "default" }`

The current universal:

```rust
id = "default"
```

must be removed.

Use:

```rust
RegistryId::local()
```

and carry configuration separately:

```rust
pub struct LocalRegistry {
    root: PathBuf,
    id: RegistryId,
}
```

where:

```text
id = local
root = configured durable/local registry path
```

An explicit `--registry <DIR>` may override where the `local` registry backend is read from for development/testing, but it does not redefine durable logical identity.

---

## 9.3 Do not swallow invalid registry configuration

Replace patterns such as:

```rust
LocalRegistry::new(path).ok()
```

with typed propagation.

For an explicit user path:

```text
ARCHON-REGISTRY-INVALID
registry root `<path>` does not exist or is invalid
```

is preferable to later:

```text
registry resolution unavailable
```

The configuration boundary must distinguish:

```text
no registry configured
configured registry invalid
registry unavailable
package absent
release absent
release corrupt
```

---

# 10. Patch P2.6 — authenticated package source cache

The current cache accepts an existing directory when `Archon.toml` exists and materializes directly into the final path.

Replace this with an exact-release cache.

## 10.1 Cache key

Use:

```text
RegistryId
PackageName
Version
SourceDigest
```

Conceptual path:

```text
<cache-root>/registry/src/
    local/
        slotmap/
            0.1.1/
                <source-digest>/
                    ...
```

The precise on-disk sharding is implementation-owned.

Do not depend on directory enumeration order.

---

## 10.2 Cache metadata marker

Each completed entry should carry an Archon-owned validation record, e.g.:

```text
.archon-source.json
```

or an equivalent compact binary record containing:

```text
cache schema
registry id
package
version
source digest
manifest digest, when available
```

A cache hit validates this record before returning the directory.

Do not infer cache validity from user package files.

---

## 10.3 Atomic materialization protocol

Required algorithm:

```text
1. compute exact ReleaseKey
2. check verified final cache entry
3. allocate staging directory in same cache filesystem
4. materialize release source into staging
5. reject special files / unsafe paths according to registry policy
6. validate Archon.toml
7. verify package name
8. verify version
9. verify normalized dependency metadata
10. compute canonical source digest
11. compare exact release digest
12. write cache validation marker
13. fsync files/metadata as required by the cache durability policy
14. atomic rename staging -> final
15. return final path
```

If final already exists after a race, validate it and discard the staging entry.

---

## 10.4 Corruption behavior

A present-but-invalid cache entry must never silently fall back to using its source.

Options:

```text
delete and rematerialize under exclusive cache lock
```

or:

```text
fail with cache corruption diagnostic
```

For local deterministic registry materialization, automatic discard/rematerialization is acceptable only if the exact registry release remains available and authenticated.

Never compile corrupt cached source.

---

# 11. Patch P2.7 — registry index/release validation

The current local registry parser silently skips malformed JSON entries and can fall back to synthesizing release metadata from directories.

That is not authoritative enough for the target architecture.

## 11.1 Typed metadata parsing

Replace generic:

```rust
serde_json::Value
```

parsing with a typed schema.

Malformed authoritative records must return a typed registry error.

Do not turn corruption into “package not found.”

---

## 11.2 Release metadata is authoritative

The materialized package manifest must agree with release metadata for:

```text
package name
namespace
version
normal dependency declarations
registry package names
version requirements
```

If development dependencies are not release-semantic, define that explicitly and exclude them from the equality check.

---

## 11.3 Source digest verification

The current `RegistryError::ChecksumMismatch` is not enough if no code computes/verifies the digest.

Implement canonical source digest verification using the digest scheme defined by the local-registry specification.

The exact release returned to the resolver must contain the typed digest used later by:

```rust
PackageOrigin::Registry
```

---

# 12. Patch P2.8 — project-state transaction layer

`add`, `remove`, and `update` currently implement different persistence/rollback strategies.

Replace them with one transaction primitive.

## 12.1 Expand `archon/src/tx.rs`

Recommended API:

```rust
pub struct ProjectStateSnapshot {
    pub manifest_bytes: Vec<u8>,
    pub lockfile_bytes: Option<Vec<u8>>,
}

pub struct ProjectMutation {
    root: PathBuf,
    manifest_path: PathBuf,
    lockfile_path: PathBuf,
    _lock: PackageLock,
    original: ProjectStateSnapshot,
}

impl ProjectMutation {
    pub fn begin(project: &DiscoveredProject) -> Result<Self, TxError>;

    pub fn commit(
        self,
        manifest: ManifestCommit<'_>,
        lockfile: LockfileCommit<'_>,
    ) -> Result<(), TxError>;
}
```

For update-only transactions, the manifest commit may be `Unchanged`.

---

## 12.2 Use existing cross-platform locking support

Do not keep hand-written Unix-only `flock`.

The repository already uses:

```rust
fs2::FileExt
```

inside `telos-core/src/incremental/state.rs`.

Use the same library/pattern in `archon/src/tx.rs`.

Required behavior:

```text
Unix   -> exclusive/shared file lock
Windows -> equivalent fs2-backed lock
```

If shared read locks are not required in the first closure patch, at minimum every project-state mutator must have a true cross-platform exclusive lock.

---

## 12.3 Commit protocol

A practical V1 transaction must handle two project files:

```text
Archon.toml
Archon.lock
```

Single-file `atomic_write` is insufficient for crash-consistent pair replacement.

Recommended journal protocol:

```text
1. acquire package mutation lock
2. read original state
3. prepare validated candidate manifest bytes
4. prepare deterministic candidate lock bytes / delete intent
5. write both candidates to same-directory staging files
6. fsync staging files
7. atomically write transaction journal under .telos/transactions/current
8. rename candidate Archon.toml into place if changed
9. rename/delete candidate Archon.lock according to intent
10. fsync containing directory where supported/required
11. remove journal
12. clean staging
```

The journal contains sufficient information to finish or restore deterministically.

Recommended policy:

> A transaction with a durable commit-intent journal is completed on recovery.

This avoids ambiguous partial rollback after one file has already become visible.

---

## 12.4 Recovery

Before starting another mutation while holding the package lock:

```text
detect pending journal
validate journal
complete idempotent commit
remove journal
```

If journal or staged state is corrupt:

```text
ARCHON-MUTATION-RECOVERY-FAILED
```

with exact paths and no further mutation.

---

# 13. Patch P2.9 — rewrite `archon add`

## 13.1 New flow

`dispatch_add` becomes:

```text
discover project
acquire ProjectMutation
load ManifestDocument from transaction snapshot
parse all DependencyRequest values
query registry metadata as necessary
edit ManifestDocument in memory
resolve candidate manifest with existing lock
if resolution fails -> no project files changed
commit candidate manifest + candidate lock
print report
```

There is no need for:

```rust
ProjectGraph::validate_candidate(...)
```

because candidate validation and final resolution use the same resolver.

Delete that duplicate authority.

---

## 13.2 CLI grammar constraints

Enforce in Clap or an immediately following argument-validation step:

```text
--rename   requires exactly one dependency request
--path     accepts zero or one positional alias, not multiple specs
```

Reject:

```bash
archon add foo bar --rename util
archon add a b --path ../dep
```

before any filesystem mutation.

---

## 13.3 Registry add without configured registry

Do not invent:

```text
^1.0.0
```

for an unversioned bare dependency when no registry can be queried.

A package manager cannot safely guess the current compatible major.

Required behavior for:

```bash
archon add collections
```

without an available registry:

```text
ARCHON-REGISTRY-UNAVAILABLE
cannot select a version requirement for `collections`
```

with the existing local-directory hint when applicable.

If the user supplies:

```bash
archon add collections@^1.4
```

the manifest intent is known, but final resolution still requires either:

```text
matching authenticated cache
or configured registry
```

unless an explicit manifest-only mode is later specified.

---

# 14. Patch P2.10 — rewrite `archon remove`

Current bug:

```rust
let _ = resolve_project_graph(...)
```

is forbidden.

New flow:

```text
discover project
begin ProjectMutation
load ManifestDocument
resolve requested direct bindings
edit in memory
resolve candidate graph
commit candidate manifest + candidate lock
print success
```

If an undeclared dependency name is supplied and a transitive diagnostic is desired, use the already-authoritative current graph from the same resolver.

Do not call legacy `ProjectGraph::load`.

A resolution failure leaves both files byte-identical to the original state.

---

# 15. Patch P2.11 — rewrite `archon update`

This command requires the most important behavioral correction.

## 15.1 Full update

Do not delete `Archon.lock`.

Instead:

```rust
ResolvePolicy {
    locked: false,
    unlock: all_registry_packages,
    ...
}
```

or equivalently a dedicated:

```rust
UpdatePolicy::All
```

The existing lock remains available as preference/history input until the candidate graph succeeds.

---

## 15.2 Selective update

Map requested aliases/package names to canonical package identities, then:

```rust
ResolvePolicy {
    unlock: selected,
    ...
}
```

All other eligible registry packages continue to prefer the exact locked version.

---

## 15.3 Dry run

Use the exact same resolution function.

Difference:

```text
normal update -> commit candidate lock
dry-run       -> render ResolutionChanges only
```

There must be no save/delete/restore cycle.

---

## 15.4 Update failure

If:

```text
registry unavailable
version conflict
cache corruption
lock write failure
```

occurs, the previous `Archon.lock` remains intact.

---

# 16. Patch P2.12 — `fetch`, normal build, and lock persistence policy

## 16.1 `fetch`

`archon fetch` should:

1. resolve exact graph;
2. ensure every exact registry source is materialized/authenticated;
3. persist candidate lock if policy permits;
4. never invoke compiler build execution.

With `--locked`, it must not change the lock.

---

## 16.2 Normal `check/build/run/test/bench/doc`

Every project-opening command uses the unified resolver.

Recommended lock behavior:

```text
--locked
    exact existing lock required
    no lock mutation

ordinary invocation with dependencies
    use existing valid selections when allowed
    solve missing/outdated requirements
    commit changed candidate lock before compilation

read-only administrative inspection
    compute candidate if necessary
    no lock mutation
```

The precise ordinary build lock policy should match the existing Archon CLI spec, but it must be centralized rather than command-specific.

---

# 17. Patch P2.13 — tree and metadata use graph projections

The tree implementation should operate on a logical model rather than independently traversing for each renderer.

## 17.1 Reverse adjacency

Build once:

```rust
pub struct GraphIndex {
    pub parents: Vec<Vec<ReverseDependencyEdge>>,
}
```

Then:

```text
tree --invert
```

is `O(V + E)` preprocessing plus output traversal.

Do not scan every node for every rendered parent.

---

## 17.2 JSON format

Avoid recursively duplicating shared DAG subtrees.

Recommended machine representation:

```json
{
  "root": 5,
  "nodes": [
    {
      "id": 0,
      "name": "keys",
      "version": "1.0.0",
      "source": {
        "kind": "registry",
        "registry": "local",
        "sourceDigest": "blake3:..."
      }
    }
  ],
  "edges": [
    {
      "from": 5,
      "to": 0,
      "alias": "keys",
      "kind": "normal"
    }
  ]
}
```

This representation naturally supports:

```text
--invert
--depth
duplicates
machine graph tooling
```

without exponential duplication.

Text rendering may remain tree-shaped.

---

# 18. Patch P2.14 — scaffolding correctness and transactionality

## 18.1 `archon init --lib` with existing source

Current smoke generation imports:

```telos
from <namespace>.lib import VERSION
```

even when `src/lib.telos` was deliberately not generated because user `.telos` files already exist.

Fix policy:

### Fresh library template

Generate:

```text
src/lib.telos
tests/smoke.telos
```

and allow smoke test to inspect scaffold-owned `VERSION`.

### Existing-source initialization

Generate a smoke test that does not assume a `.lib.VERSION` API.

For example, a harness-only pass marker:

```telos
System.print("##archon-test\tpass\tsmoke\tpackage\t")
```

or equivalent valid Telos test semantics.

Do not infer arbitrary user API.

---

## 18.2 `archon init --bin`

If explicit `--bin` is selected and `src/main.telos` is absent:

- create `src/main.telos` unless doing so would overwrite an existing file; or
- fail with an explicit entry diagnostic.

Do not create an `Archon.toml` whose declared entry does not exist.

---

## 18.3 Template inference

Align implementation with the CLI spec.

Audit support for:

```text
src/main.telos
main.telos
src/lib.telos
lib.telos
src/<namespace>.telos
```

If the chosen project layout only permits `src/`, update the normative CLI spec accordingly rather than silently diverging.

---

## 18.4 Make `init` transactional

`new` already stages a fresh directory.

`init` needs a rollback/staging plan for:

```text
Archon.toml
src/.telos
generated main/lib source
tests/.telos
tests/smoke.telos
.gitignore modifications
```

Before writing:

```text
compute intended writes
capture bytes for files that will be modified
validate generated manifest
validate generated package/module descriptors
```

Then commit.

An I/O failure must not leave a newly created `Archon.toml` that blocks retry.

---

## 18.5 Harden `new` staging

Replace `create_dir_all` on predictable:

```text
.archon-new.<pid>.<counter>
```

with exclusive staging-directory creation and retry on collision.

A stale directory must never be reused.

---

# 19. Patch P2.15 — Git initialization semantics

Current `--git` and default behavior collapse to the same `GitMode::Auto`.

Define:

```rust
pub enum GitMode {
    Auto,
    Force,
    Disable,
}
```

Semantics:

```text
Auto
    initialize when not already inside a repository and git is available
    git absence may be a non-fatal note

Force
    explicit --git
    must attempt initialization
    failure is an Archon error

Disable
    --no-git
    never execute git
```

Do not silently ignore an explicit `--git` failure.

---

# 20. Patch P2.16 — diagnostics

Keep the current structured diagnostic renderer, but eliminate suppressed authoritative failures.

Recommended additions/refinements:

| Code | Meaning |
|---|---|
| `ARCHON-LOCKFILE-WRITE` | candidate lock could not be persisted |
| `ARCHON-LOCKFILE-REMOVE` | obsolete lock could not be removed |
| `ARCHON-REGISTRY-INVALID` | configured registry root/schema invalid |
| `ARCHON-REGISTRY-CORRUPT-RELEASE` | exact release metadata/source is inconsistent |
| `ARCHON-DEP-CHECKSUM-MISMATCH` | source digest mismatch |
| `ARCHON-CACHE-CORRUPT` | authenticated cache metadata/content mismatch |
| `ARCHON-MUTATION-COMMIT-FAILED` | project transaction could not complete |
| `ARCHON-MUTATION-RECOVERY-FAILED` | pending project transaction cannot be recovered |
| `ARCHON-DEP-PATH-NON-UTF8` | path cannot be represented losslessly in manifest |
| `ARCHON-DEP-AMBIGUOUS-UPDATE` | update selector maps ambiguously |

Do not necessarily expose every internal subtype as a unique stable code if the diagnostic taxonomy prefers fewer public codes; however typed internal errors are still required.

---

# 21. Patch P2.17 — performance corrections

Correctness comes first. Once authority is unified, implement the following low-risk efficiency improvements.

## 21.1 Remove duplicate manifest graph parsing

After deleting `ProjectGraph::load`, a build must not parse the entire dependency graph twice.

Acceptance metric:

```text
one logical manifest load/parse per package per resolution
```

excluding explicit revalidation for security boundaries.

---

## 21.2 Cache lock lookups

Replace repeated:

```rust
lock.packages.iter().find(...)
```

with resolver-start indexes.

Target complexity:

```text
O(V + E)
```

for normal graph bookkeeping, excluding registry I/O/version candidate enumeration.

---

## 21.3 Avoid full cache scans per edge

Do not implement cache lookup as:

```text
for each dependency
    scan registry/src/*/*
```

With exact release coordinates, probe deterministic locations directly.

For non-locked highest-compatible selection, registry metadata chooses the version first; cache lookup then probes that exact release.

---

## 21.4 Remove full artifact reread for digest extraction

Current `Builder::freeze` writes an artifact, then:

```rust
std::fs::read(&destination)
TeloscContainerView::parse(...)
```

to obtain its digest.

Change the build/publication API to return:

```rust
BuiltArtifact {
    path,
    digest,
}
```

or add a header-only read path if the lower layer cannot yet expose the digest.

Do not allocate the complete artifact solely to retrieve metadata the producer already computed.

---

## 21.5 Typed/streamed registry metadata

For large release histories, prefer:

```text
BufRead
typed release summary
candidate selection
```

over loading an entire index into a `String` and parsing generic `serde_json::Value`.

This is P2/P3 after correctness closure.

---

# 22. Required code-change map

## `archon/src/build.rs`

### Remove

```text
ProjectGraph::load
ProjectGraph::validate_candidate
ProjectGraph::visit
ProjectGraph::resolve_dependencies
registry/cache scans
DependencySpec-based solving
```

### Change

- import graph types from `graph.rs`;
- derive `PackageOrigin` from `GraphNode::source`;
- use `PackageOrigin::Registry` for registry nodes;
- remove any remaining package-acquisition policy.

### Optional optimization

Change artifact build API consumption so digest does not require a full reread.

---

## `archon/src/resolve.rs`

### Rewrite around

```text
ResolveRequest
ResolvePolicy
ResolutionResult
ResolverState
LockIndex
PackageVersionIndex
```

### Remove

```text
lockfile save/remove side effects
ResolveOptions::read_only
filesystem mutation of root project state
```

### Keep/enhance

```text
cycle detection
single-version invariant
root-only dev traversal
exact registry selection
offline policy
locked policy
```

---

## `archon/src/lockfile.rs`

### Add

```text
typed index construction
exact graph comparison helpers
candidate lock projection from ProjectGraph
deterministic bytes API
```

Recommended:

```rust
impl Lockfile {
    pub fn from_graph(graph: &ProjectGraph) -> Result<Option<Self>, LockfileError>;
    pub fn deterministic_bytes(&self) -> Vec<u8>;
    pub fn verify_exact_graph(&self, graph: &ProjectGraph) -> Result<(), LockfileError>;
}
```

Do not make `Lockfile::save_to_dir` the normal resolver integration path; transaction code should own persistence.

---

## `archon/src/registry.rs`

### Upgrade

- `RegistryId`;
- exact release coordinate;
- typed release metadata;
- source digest;
- strict parse failures;
- exact materialization interface;
- no universal `"default"` string;
- no silent `.ok()` configuration collapse.

### Prefer alignment with

```text
docs/implementation-spec/toolchain/registry-backend.md
docs/specs/toolchain/local-registry.md
```

rather than creating a parallel API.

---

## `archon/src/cache.rs` — new

Own:

```text
PackageSourceCache
ReleaseCacheKey
CacheRecord
verified lookup
staging publication
cache entry validation
cache locking
```

Do not place cache-walking details in `resolve.rs`.

---

## `archon/src/tx.rs`

### Replace Unix-only lock implementation

Use the repository's existing `fs2::FileExt` approach.

### Add

```text
ProjectMutation
ProjectStateSnapshot
transaction journal
recovery
candidate file staging
```

Retain a reusable `atomic_write` helper for single-file cases.

---

## `archon/src/cli.rs`

### Reduce responsibilities

CLI should:

```text
parse command intent
discover project
construct registry/cache context
construct ResolvePolicy
call resolver/transaction
render results
```

It should not:

```text
manually delete lock entries
manually restore dry-run lockfiles
scan package graphs itself
silently suppress registry construction errors
```

### Rewrite

```text
dispatch_add
dispatch_remove
dispatch_update
dispatch_fetch
Session::open
Session::open_project
dispatch_tree
dispatch_metadata
```

---

## `archon/src/scaffold.rs`

### Add

```text
InitPlan
planned writes
rollback/commit
GitMode::Force
existing-source-safe smoke generation
explicit binary entry guarantee
exclusive staging allocation
```

---

## `telos-modules/src/manifest_edit.rs`

No architectural rewrite required.

Potential small additions:

```rust
pub fn into_parts(self) -> (String, Manifest)
```

or similar ownership helper if useful to avoid cloning.

Keep lossless editing semantics.

---

# 23. Suggested internal resolver implementation shape

Avoid the current long parameter list on `visit_node`.

Introduce state:

```rust
struct Resolver<'a> {
    request: ResolveRequest<'a>,

    nodes: Vec<GraphNode>,
    positions: HashMap<CanonicalPackageKey, usize>,
    visiting: Vec<CanonicalPackageKey>,

    versions: HashMap<PackageName, Version>,
    lock_index: LockIndex<'a>,
}
```

Then:

```rust
impl Resolver<'_> {
    fn resolve(self) -> Result<ResolutionResult, ResolveError>;

    fn visit_root(&mut self) -> Result<usize, ResolveError>;

    fn visit_manifest(
        &mut self,
        manifest: Manifest,
        root: PathBuf,
        source: ResolvedPackageSource,
        is_root: bool,
    ) -> Result<usize, ResolveError>;

    fn resolve_edge(
        &mut self,
        parent: &Manifest,
        parent_root: &Path,
        alias: &ModuleComponent,
        spec: &DependencySpec,
    ) -> Result<usize, ResolveError>;

    fn resolve_path_edge(...);

    fn resolve_registry_edge(...);
}
```

Benefits:

- removes `#[allow(clippy::too_many_arguments)]`;
- indexes become resolver-owned;
- candidate-manifest resolution becomes natural;
- graph provenance cannot be dropped accidentally.

---

# 24. Package identity and deduplication rules

The current `positions` map is path-based.

That is correct for detecting repeated visits to the same materialized source directory but insufficient as the only package identity rule.

Keep separate concepts:

```text
NodeLocationKey
    canonical materialized/package root
    used to deduplicate graph nodes

PackageIdentity
    normalized package name
    used for single-version rule

ExactReleaseIdentity
    registry + package + version + source digest
    used for immutable registry authority
```

Required checks:

1. same canonical root may only correspond to one parsed package;
2. one package identity may resolve to only one version in V1;
3. a registry coordinate whose source digest changes is corruption;
4. two distinct path roots may not silently masquerade as different releases of the same package when the single-version invariant forbids it.

---

# 25. Path dependency policy

For a path edge:

```text
parent manifest requirement
    ↓
canonical target directory
    ↓
Archon.toml
    ↓
validated library target
    ↓
GraphNode(source = Path)
```

Lock source should use a canonical project-relative persisted representation where representable.

Do not use lossy Unicode conversion.

If the target is outside the project root, `../` representation is acceptable.

If cross-volume Windows paths cannot be represented relatively, define one of:

```text
explicit absolute path prohibition
or typed absolute-path lock representation
```

Prefer a manifest policy that rejects non-portable absolute dependency persistence unless explicitly specified.

---

# 26. Registry selection algorithm

Under single-version V1, registry resolution can remain simpler than a full SAT solver.

For each package requirement set:

```text
collect constraints
apply locked preference unless package is unlocked
select exact version satisfying all active constraints
reject if no common version
```

However, the implementation must be prepared for a package to be encountered through multiple parents.

Do not commit the first encountered version before all constraints are known if that can make traversal order observable.

### Recommended strategy

For this closure patch, either:

1. maintain accumulated requirements per package and re-evaluate before finalization; or
2. perform a two-phase solve:
   - discover constraints/release metadata;
   - choose exact versions;
   - materialize/build graph.

If the current DFS is retained temporarily, add tests proving traversal order does not affect a graph with compatible overlapping requirements.

The long-term invariant is:

```text
resolution result independent of manifest/dependency enumeration order
```

---

# 27. Lockfile representation requirements

The current lock DTO contains:

```text
name
namespace
version
source
checksum
dependencies
```

That is enough for the closure patch if semantics become strict.

Normalize `source`:

```text
path+<normalized path>
registry+local
```

For registry packages, `checksum` must represent the canonical release source digest in a stable encoding such as:

```text
blake3:<hex>
```

If the current field name `checksum` is too generic, schema V1 can be changed now because compatibility is not required.

Preferred clean schema:

```toml
[[package]]
name = "slotmap"
namespace = "slotmap"
version = "0.1.1"
source = "registry+local"
source-digest = "blake3:..."
dependencies = [
  "keys 0.1.3",
]
```

For path dependencies, do not invent a source digest unless path snapshot identity is explicitly desired.

---

# 28. Error-suppression audit requirement

As part of this patch, search:

```bash
rg 'let _ =' archon/src
rg '\.ok\(\)' archon/src
rg 'if let Ok' archon/src
```

Classify every hit.

Allowed best-effort examples:

```text
cleanup of already-failed staging directory
optional Auto-mode Git initialization warning policy
drop-time temporary cleanup
```

Forbidden suppression examples:

```text
lockfile save
lockfile delete
registry configuration
resolver result
project rollback
cache publication
release validation
```

Record any intentionally retained suppression with a comment stating why failure is non-authoritative.

---

# 29. Focused verification plan

Do not begin with long full-workspace commands.

Use focused Archon/module tests while iterating.

## 29.1 Resolver authority tests

Add tests proving the graph handed to Builder is the resolver graph.

Required cases:

```text
locked_build_uses_exact_locked_release_when_multiple_versions_are_cached
normal_build_and_tree_use_same_resolved_versions
single_version_conflict_reaches_normal_build_path
registry_node_build_plan_uses_package_origin_registry
path_node_build_plan_uses_package_origin_path
```

A particularly important fixture:

```text
cache:
    foo 1.1.0
    foo 1.2.0
    foo 1.3.0

manifest:
    foo = "^1"

lock:
    foo = 1.2.0

command:
    archon build --locked

assert:
    graph foo == 1.2.0
    build-plan foo == 1.2.0
    origin == Registry
```

---

## 29.2 Mutation atomicity tests

Use failure injection where possible.

Required:

```text
add_resolution_failure_leaves_manifest_and_lock_unchanged
remove_resolution_failure_leaves_manifest_and_lock_unchanged
update_resolution_failure_preserves_original_lock
update_dry_run_is_byte_for_byte_non_mutating
lock_write_failure_causes_command_failure
manifest_commit_failure_does_not_report_success
pending_transaction_is_recovered_before_next_mutation
```

Compare raw bytes, not only parsed semantics.

---

## 29.3 Registry/cache tests

Required:

```text
cache_hit_requires_matching_registry_package_version_digest
partial_materialization_is_not_visible
source_digest_mismatch_is_rejected
cached_release_with_tampered_file_is_rejected
release_manifest_name_mismatch_is_rejected
release_manifest_version_mismatch_is_rejected
malformed_registry_metadata_is_corruption_not_not_found
```

If `--registry` can point at test fixture roots:

```text
two_fixture_roots_with_same_local_coordinate_but_different_digest
```

must produce an immutable-release conflict or digest mismatch, not silently reuse whichever cache was populated first.

---

## 29.4 Locked-mode tests

Required:

```text
locked_rejects_root_namespace_change
locked_rejects_missing_package
locked_rejects_extra_package
locked_rejects_changed_registry_source_digest
locked_rejects_changed_transitive_edge
locked_rejects_incompatible_requirement
locked_accepts_exact_unchanged_graph
```

---

## 29.5 CLI mutation grammar

Required:

```text
add_multiple_specs_with_rename_rejected
add_path_with_multiple_positional_aliases_rejected
update_direct_alias_unlocks_underlying_package
invalid_explicit_registry_path_reports_registry_error
remove_transitive_registry_package_reports_not_direct
```

---

## 29.6 Scaffolding tests

Required:

```text
new_bin_check_build_run
new_lib_check_build_test
init_existing_lib_source_generates_non_assumptive_smoke
init_bin_existing_source_without_main_creates_or_rejects_entry_consistently
init_io_failure_rolls_back_new_manifest
new_stale_staging_directory_not_reused
explicit_git_failure_is_reported
no_git_never_executes_git
```

---

# 30. Performance acceptance tests

Correctness is mandatory; the patch should also close obvious complexity regressions.

## PERF-A — no duplicate project resolution

For one command:

```bash
archon check --locked
```

instrument manifest loads.

Acceptance:

```text
dependency graph is not reconstructed by build.rs after resolve.rs succeeds
```

---

## PERF-B — cache lookup

With `E` registry edges and `C` unrelated cached releases:

```text
do not perform O(E × C) directory scans
```

Exact selected release lookup should be direct.

---

## PERF-C — inverted tree

Build reverse adjacency once.

Acceptance:

```text
parent-edge discovery O(V + E)
```

not full-node scan per recursive step.

---

## PERF-D — JSON graph output

Use node/edge representation or reference-aware traversal.

Acceptance:

```text
output and memory are O(V + E)
```

for a DAG with shared subgraphs.

---

## PERF-E — artifact digest extraction

A dependency artifact should not be fully reread into RAM only to retrieve its digest.

Acceptance target:

```text
additional bytes read for digest after successful artifact creation ≈ header-sized / zero
```

depending on lower-level API.

---

# 31. Implementation sequence

The ordering matters. Do not start with cache micro-optimizations.

## Phase 1 — graph ownership

1. create `graph.rs`;
2. move `GraphNode` / `ProjectGraph`;
3. add explicit node provenance;
4. adapt `Builder` to new graph types;
5. add registry-origin mapping.

**Gate:** existing path-dependency build tests still pass.

---

## Phase 2 — pure resolver

1. add `ResolveRequest`;
2. add `ResolvePolicy`;
3. add `ResolutionResult`;
4. build `LockIndex`;
5. remove lockfile writes from resolver;
6. return candidate lock;
7. support root manifest override.

**Gate:** resolver unit tests prove no root-state mutation.

---

## Phase 3 — session authority cutover

1. rewrite `Session::open`;
2. rewrite `Session::open_project`;
3. use `ResolutionResult.graph`;
4. delete call to `ProjectGraph::load`;
5. migrate tree/metadata to resolver graph;
6. remove legacy graph-resolution methods from `build.rs`.

**Gate:** no independent dependency resolver remains.

This is the critical architectural milestone.

---

## Phase 4 — transaction closure

1. replace Unix-only lock with `fs2`;
2. introduce `ProjectMutation`;
3. add candidate staging/journal;
4. add recovery;
5. rewrite `add`;
6. rewrite `remove`;
7. rewrite `update`;
8. make dry-run purely computational.

**Gate:** failure-injection tests show byte-identical rollback/non-mutation.

---

## Phase 5 — registry authority/cache

1. implement typed `RegistryId`;
2. implement exact release/source digest;
3. strict metadata parsing;
4. package/manifest metadata cross-check;
5. new authenticated cache;
6. atomic materialization;
7. direct exact-release lookup.

**Gate:** corrupt/partial/wrong-digest source cannot reach `Builder`.

---

## Phase 6 — scaffolding closure

1. fix existing-source library smoke;
2. fix explicit binary entry;
3. transactional `init`;
4. exclusive `new` staging;
5. `GitMode::Force`.

**Gate:** generated projects pass focused check/build/run/test cases.

---

## Phase 7 — inspection/performance cleanup

1. reverse graph index;
2. JSON node/edge output;
3. lock/cache indexing;
4. artifact digest-return optimization;
5. streamed registry index parsing if still relevant.

---

# 32. Removal checklist

By completion, the following patterns should no longer exist.

## Remove from `build.rs`

```rust
ProjectGraph::load
ProjectGraph::visit
ProjectGraph::resolve_dependencies
ProjectGraph::validate_candidate
```

## Remove from `resolve.rs`

```rust
ResolveOptions::read_only
new_lockfile.save_to_dir(...)
remove_lockfile(...)
```

## Remove from `dispatch_update`

```rust
lock.packages.retain(...)
lock.save_to_dir(...)
remove_lockfile(...)
restore original lock after dry run
```

before candidate resolution.

## Remove authoritative suppression

```rust
let _ = resolve_project_graph(...)
let _ = lock.save_to_dir(...)
let _ = remove_lockfile(...)
LocalRegistry::new(...).ok()
```

at authoritative boundaries.

## Remove registry-origin flattening

```rust
PackageOrigin::Path
```

for nodes resolved from registries.

---

# 33. Completion gates

ARTF006.C1 is complete only when all of the following are true.

## Architecture

- exactly one dependency resolver remains;
- `Builder` consumes its `ProjectGraph`;
- registry provenance survives into `ResolvedBuildPlan`;
- candidate manifest resolution uses the same resolver.

## Locking

- `--locked` means exact graph equality;
- update unlock is in-memory policy;
- dry-run writes nothing;
- lock write/delete failures propagate.

## Transactions

- add/remove/update share one transaction mechanism;
- failure does not leave mixed project state;
- cross-platform exclusive locking works;
- interrupted commit has deterministic recovery.

## Registry/cache

- registry ID is typed and aligned with the registry specification;
- exact registry releases have source digests;
- cache entries are exact-release-authenticated;
- cache publication is staged and atomic;
- corrupted release/cache state fails closed.

## Scaffolding

- existing-source init cannot generate references to nonexistent scaffold API;
- explicit bin always has a valid entry;
- init failure is recoverable;
- explicit Git behavior is meaningful.

## Performance

- graph parsing is not duplicated;
- exact cache lookups do not rescan all releases per dependency;
- inverted tree is indexed;
- JSON graph does not duplicate shared subtrees exponentially;
- artifact digest extraction avoids full-file reread.

---

# 34. Suggested focused commands for the implementation agent

Use narrow commands during development.

Examples:

```bash
cargo test -p archon resolve
cargo test -p archon lockfile
cargo test -p archon registry
cargo test -p archon tx
cargo test -p archon scaffold
cargo test -p archon --test vertical <focused-test-name>
cargo test -p telos-modules manifest_edit
```

Then:

```bash
RUSTFLAGS='' cargo clippy -p telos-modules -p archon --all-targets --no-deps -- -D warnings
cargo fmt --all -- --check
```

Avoid long unrelated workspace suites until focused gates pass.

The final vertical verification should include at least:

```text
new bin
new lib
init existing source
add path dependency
add registry dependency
remove dependency
selective update
full update
dry-run update
locked build
offline cached build
tree
tree --invert
metadata
build/run/test against registry dependency
```

---

# 35. Patch review checklist

A reviewer should ask the following concrete questions.

### Resolver

```text
Can any command construct a dependency graph without resolve.rs?
Can traversal order change version selection?
Does every GraphNode know its source authority?
Can a registry node reach Builder as PackageOrigin::Path?
```

### Lockfile

```text
Can --locked accept an extra/stale package?
Can --locked build a different cached version?
Can a lock write fail while the command exits 0?
Can update destroy the old lock before a candidate succeeds?
```

### Transactions

```text
Can remove succeed after resolution failed?
Can dry-run change lockfile bytes even temporarily?
Can two Windows processes mutate the project simultaneously?
Can a crash between manifest and lock replacement be recovered?
```

### Registry/cache

```text
Can existence of Archon.toml alone make a cache hit valid?
Can partial copy become reusable?
Is source digest verified before publication?
Does release metadata agree with the materialized manifest?
Does filesystem enumeration order affect selected version?
```

### Scaffolding

```text
Does init --lib import a generated .lib that may not exist?
Can init --bin declare a missing main?
Can failed init leave Archon.toml and block retry?
Does --git actually differ from default behavior?
```

### Performance

```text
Is the graph parsed twice?
Does each registry edge scan the full cache?
Does inverted tree scan all nodes at each level?
Can JSON output expand a shared DAG exponentially?
Does every artifact get reread in full for its digest?
```

---

# 36. Final implementation directive

Do not treat these remaining items as isolated bug fixes.

The patch should deliberately establish four stable ownership boundaries:

```text
DependencyResolver
    owns requirement -> exact graph

PackageSourceCache / PackageRegistry
    owns exact release -> authenticated source

ProjectMutation
    owns candidate project state -> durable commit

Builder
    owns exact graph -> ResolvedBuildPlan / compiler execution
```

`cli.rs` should only orchestrate those boundaries.

The architecture is complete when no layer has to “guess again” what another layer already resolved.

The desired final execution path is:

```text
Archon.toml
    +
Archon.lock
    +
ResolvePolicy
    +
RegistryManager
    +
PackageSourceCache
          │
          ▼
DependencyResolver
          │
          ▼
ResolutionResult
    ├── exact ProjectGraph
    └── candidate Lockfile
          │
          ├── transactional persistence
          │
          └── Builder
                 │
                 ▼
          ResolvedBuildPlan
                 │
                 ▼
              compiler
```

This should be treated as the architectural closure patch for ARTF006.C1.

Once this patch lands, the newer Archon commands stop being a collection of individually correct command handlers and become a coherent package-manager architecture with one authority model, transactional project state, exact release provenance, deterministic lock semantics, and scalable graph behavior.
