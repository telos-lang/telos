# Toolchain implementation status

- Status: Active continuation handoff
- Repository revision: `323ca97ac`
- Snapshot date: 2026-10-31
- Verification: Source-audited; no tests or release gates were run for this handoff

This handoff summarizes implementation work still needed to complete the
proposed local-first toolchain. The product specification set remains
**Proposed**. Treat its contracts as the intended design, not as ratified
language or platform authority.

## Current state

Several substantial foundations are already present:

- `tools/xtask/src/main.rs` builds Archon and Telos, stages a validated
  Universe, writes a toolchain descriptor and generation manifest, and
  publishes a version/host directory.
- `telos-toolchain-info` validates generation manifests and computes component,
  compatibility, and generation digests.
- Archon supports explicit `--toolchain <DIR>` and `ARCHON_TOOLCHAIN`, registry
  dependency resolution, lockfiles, and a verified registry-source cache.
- `telos-cli/src/inspect/` provides typed inspection topics and the
  `telos.artifact-inspection/v1` envelope.
- `telos-diagnostics` supplies shared presentation primitives; core and
  Archon have diagnostic adapters.
- `telos-core/src/incremental/` and `telos-semantic/src/incremental/` provide
  package-local generations, previous-artifact warm starts, and persisted
  semantic query evidence.

These mechanisms do not yet form the complete toolchain program. In
particular, the registry source cache is not a package-artifact cache, and the
package-local generation key is not the planned cross-project
`PackageBuildKeyV1`.

## Missing implementation

### 1. Make published toolchain authority verifiable

The current compatibility digest in `telos-toolchain-info` uses
`PORTABLE_BYTECODE_ABI_V1`, while the current
`ExecutableCompatibilityV1::current` emits V2. The digest also omits
`native_executable_abi_digest` and `compilation_profile`.

Implement the compatibility projection defined in
[`toolchain-compatibility.md`](toolchain-compatibility.md):

- derive executable compatibility from the validated executable record;
- include all compatibility dimensions in a versioned canonical digest;
- transition the compatibility schema and define how old generation manifests
  are rejected or republished;
- preserve the exact toolchain generation identity separately from artifact
  compatibility.

Then integrate `telos_toolchain_info::load_generation` with Archon's selected
toolchain loader. Validate component digests and ensure `toolchain.toml` agrees
with the generation manifest. A published directory must not become selected
authority through an unvalidated descriptor alone.

Relevant source: `telos-toolchain-info/src/generation.rs`,
`telos-compiler-artifact/src/executable/compatibility.rs`,
`archon/src/toolchain.rs`, and `tools/xtask/src/main.rs`.

### 2. Complete toolchain storage, selection, and proxies

The current loader selects only an explicit directory or
`ARCHON_TOOLCHAIN`. Implement the shared host-path and installed-generation
model, then connect both command proxies to it:

- resolve user-scoped data, state, configuration, and cache roots;
- add a typed installed-generation store and validated loader;
- implement exact-version, channel, user-default, project, environment, and
  command-line selectors with the specified common precedence;
- use `Archon.toolchain.toml` for project selection;
- make `archon` and `telos` select the same generation before dispatch;
- add toolchain list/show/install/default/channel/uninstall and
  `toolchain which --explain` commands;
- keep missing or invalid generations fail-closed and avoid implicit network
  downloads.

The existing explicit path remains a development override. Selection state
must point to immutable generations rather than copy or mutate them.

### 3. Finish toolchain publication policy

Extend the existing `xtask publish-local` path. It currently accepts any
SemVer string and records the Git revision, but it does not enforce the
proposed publication-class grammar or detect dirty source trees.

Implement the UTC date/revision version forms and the dirty development
fingerprint in [`toolchain-publication.md`](toolchain-publication.md). Add
clean-tree enforcement for stable/nightly publication, explicit dev handling
for dirty sources, channel promotion, dry-run/verification operations, and
transaction safety around concurrent publication. Reuse the existing
generation manifest and route final validation/publication through the shared
toolchain authority layer.

### 4. Add package and registry publication

The local registry currently reads releases and materializes source. It has no
production write path or registry administration command. Archon has no
`publish` or `registry` command family.

Implement:

- deterministic source snapshot planning and publication eligibility checks;
- a typed `PublishCandidate` with source and manifest digests;
- immutable local release storage and atomic index publication;
- `archon publish` and dry-run behavior;
- registry list/show/verify operations and corruption diagnostics;
- same-coordinate immutability and crash recovery.

Keep package releases as source authority. A compiled artifact may be cached,
but it must not define the release. The exact current source and target plan
are in `package-publication.md`, `local-registry.md`, and
`registry-backend.md`.

### 5. Finish inspection and unify diagnostics

Inspection is substantially implemented, but the legacy `InspectReport` path
in `telos-cli/src/inspect/mod.rs` still formats values with Rust `Debug` and
emits JSON outside the V1 envelope. Audit all routes, contain or migrate that
path, and verify topic bounds, absent-section behavior, and explicit
composition inputs.

Diagnostics have shared rendering primitives but no shared versioned document
across frontends. Implement `telos.diagnostic/v1` NDJSON, migrate core and
Archon adapters, preserve typed causes and details, and keep successful
inspection data under its separate inspection schema. Do not build a second
Archon renderer.

See [`artifact-inspection.md`](artifact-inspection.md) and
[`diagnostics-and-rendering.md`](diagnostics-and-rendering.md).

### 6. Implement global package-artifact reuse

The registry-source cache and package-local `.telos` object store do not
provide cross-project package-artifact reuse. Implement the Archon-owned
`PackageBuildKeyV1`, global immutable CAS and lookup index, typed hit/miss
reasons, corruption recovery, and concurrent atomic publication.

The key must bind exact toolchain generation, Universe, package source and
manifest, compile-affecting target/profile options, and exact dependency
artifact/interface identities. Every cache hit must still pass artifact and
composition validation. Add cache stats/verify/clean and build explanation
commands after lookup decisions are represented as typed data.

See [`build-identity-and-cache.md`](build-identity-and-cache.md).

### 7. Complete incremental and release acceptance

Previous-generation package-local reuse and persisted query evidence exist.
Do not report that as a retained workspace-session service. The proposed
program still needs a retained session workflow if that contract is accepted,
plus the full artifact-seeded invalidation and parity evidence.

Complete source edit/add/delete/rename/move, dependency change, producer
invalidation, corrupt-state recovery, interrupted publication, and cold-versus
incremental parity coverage. Preserve prior known-good generations on failed
publication. Then run the release plan's clean-install, cache-deletion,
concurrency, crash recovery, and full package workflow gates.

See [`incremental-compilation.md`](incremental-compilation.md) and
[`verification.md`](verification.md).

### 8. Add control-plane observability

Archon still lacks `paths`, `doctor`, `toolchain which --explain`,
`explain build`, and cache maintenance commands. Add versioned success-report
schemas for administrative JSON output. Explain selection, registry release,
cache decisions, artifact rejection, and rebuild causes from typed records;
do not derive them from rendered logs.

## Order and dependencies

The next implementation slice should repair and integrate toolchain generation
validation first. Continue in the existing plan order:

```text
generation compatibility and loader validation
    ↓
host paths, installed store, selectors, and proxies
    ↓
local registry/package publication
    ↓
inspection and diagnostic protocol convergence
    ↓
PackageBuildKeyV1 and global artifact CAS
    ↓
incremental integration, observability, and release gates
```

Do not start global fine-grained query caching before package-level identity
and artifact reuse are correct. Remote transports remain deferred and must
reuse the same local immutable authority formats.

## Decisions and verification boundary

The proposed product specs now choose the macOS path convention, project
selector filename, version forms, executable compatibility fields, exact
dependency artifact granularity, package publication path-dependency policy,
and inspection/diagnostic protocol versions. They remain proposed pending
ratification. The global cache's physical index, query-family eligibility,
workspace-session persistence boundary, and artifact source receipts remain
implementation or follow-up questions; see [`open-questions.md`](open-questions.md).

No tests or release gates were run for this handoff. The source baseline is a
code inspection, not proof that existing incremental or publication paths
passed their acceptance matrix. Current-tree detail is in
[`current-tree-baseline.md`](current-tree-baseline.md); ordered slices and
gates are in [`implementation-plan.md`](implementation-plan.md).

## Worktree note

At handoff creation the checkout contains pre-existing edits outside this
handoff, including Universe artifact and package-chain test changes and
type-system/callable implementation records. Preserve them. Inspect
`git status --short` before staging or changing files; this handoff does not
claim ownership of those edits.
