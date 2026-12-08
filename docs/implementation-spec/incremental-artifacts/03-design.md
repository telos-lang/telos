# 03 — Design

Normative behavior is in
[docs/spec/toolchain/incremental-compilation.md](../../spec/toolchain/incremental-compilation.md).
This document fixes the implementation shape. Type names are proposals; they
follow existing crate conventions when implemented.

## Governing rule: cold is incremental with an empty prior

There is one code path. A cold build is a warm start whose prior generation is
empty; a module's executable product is always produced per module and then
assembled, even when nothing is cached. INC-I2 (byte equivalence) then holds by
construction for everything except seeding and retirement, which is exactly
where the equivalence lane aims its fixtures.

## Components and placement

```text
telos-producer-fingerprint (new crate, build.rs only)
    └── PRODUCER: ProducerFingerprints { frontend, semantic, lowering, container, shared }

telos-modules
    └── UniverseSourceProvider: embedded | live(root)          (S1)

telos-semantic
    └── SemanticWorkspaceSession::resume(PriorGeneration)       (S4)

telos-core/src/incremental/ (new)
    ├── state.rs        PackageStateDir, GenerationStore, SourceStatIndex, lock   (S2)
    ├── manifest.rs     GenerationManifest (versioned, deterministic encoding)    (S2)
    ├── engine.rs       IncrementalBuilder::build(&BuildRequest) -> BuildReport    (S2–S5)
    ├── executable.rs   ModuleExecutableProduct, assembly                         (S5)
    └── universe.rs     Universe request, projection, consumer freshness          (S3)

telos-cli
    └── telos universe ensure|build; telos compile --state                         (S3, S6)

archon
    └── passes <package>/.telos as --state; target/archon -> <package>/.telos/build (S6)
```

`universe_artifact_store.rs` keeps its public surface
(`configured_universe_artifact`, `embedded_universe_source_digest`, strict
mode, `TELOS_DENY_SOURCE_BOOTSTRAP` handling) and delegates regeneration to
`incremental::universe`.

## Build request and report

```rust
pub struct BuildRequest<'a> {
    pub package: PackageSource<'a>,      // provider + package identity
    pub dependencies: &'a [ResolvedArtifact],
    pub profile: CompilationProfile,
    pub state: &'a Path,                 // <package>/.telos, always explicit
    pub projection: Option<&'a Path>,    // e.g. artifacts/universe.telosc
    pub force_cold: bool,
}

pub struct BuildReport {
    pub disposition: Disposition,        // Unchanged | Restored | Reassembled | Relowered | Incremental | Cold(ColdCause)
    pub generation: ArtifactDigest,
    pub stats: BuildStats,               // counts only; timings separate
    pub explanation: Option<Explanation>,
}
```

`BuildStats` counts per `QueryKind`: reused (direct), revalidated,
recomputed, retired; executable modules reused/rebuilt; objects
hit/miss/corrupt; sources changed/added/deleted; `artifact_written`. Counts
come from `SemanticDb::revision_recomputed_keys` /
`revision_revalidated_keys` and the existing lifecycle events, not from new
instrumentation.

## Producer fingerprints (S2)

`telos-producer-fingerprint/build.rs`:

- static table `crate-or-path → family`; anything in the producer's
  workspace dependency closure not listed is `shared`;
- digests sorted relative paths + contents of `src/**/*.rs` (and `build.rs`,
  `Cargo.toml`) per member, skipping `tests/`, `benches/`, files named
  `*_tests.rs` / `tests.rs`;
- every family also digests `Cargo.lock` and `rust-toolchain.toml`;
- emits `cargo:rerun-if-changed=<dir>` for each member directory;
- writes `PRODUCER` constants into `OUT_DIR`.

Initial assignment (refined after S0 census):

| Family | Members |
|---|---|
| `frontend` | `telos-ast`, `telos-type-syntax`, `telos-modules` (not `packages/universe/src`) |
| `semantic` | `telos-semantic`, `telos-type-meta`, `telos-type-meta-derive`, `telos-native-decl`, `telos-native-meta` |
| `lowering` | `telos-core/src` (all of it initially, including VM: the emitter runs in an isolated VM), `telos-native-surface`, `telos-native-macros` |
| `container` | `telos-compiler-artifact` |
| `shared` | `telos-common`, `telos-diagnostics`, everything else |

The closure check is a test that runs `cargo metadata` and fails when a
workspace crate in the closure is unclassified. Cost of the build script:
hashing ≈ tens of MB of Rust source, once per change to those crates, which
already forces their recompilation.

## Package state directory (S2)

`PackageStateDir::open(path)` creates the layout, checks `SCHEMA`, removes
leftover `staging/*` while holding `lock`.

`GenerationManifest` encoding: a small versioned binary record using the
existing `telos-compiler-artifact` deterministic primitives (length-prefixed,
sorted maps). Not JSON: it is read on every consumer start.

`SourceStatIndex`: sorted `(rel_path, size, mtime_ns, inode, digest)`; racy
rule from the spec. Used by the builder, not by consumers.

Publication follows the spec's 14-step protocol; the commit point is the
rename of `current/<profile>`. The Universe output projection reuses the
existing atomic write in `write_full_universe_telosc` (temp + rename) and is
re-projected when its digest disagrees with the current generation.

Exact historical restoration uses a direct manifest lookup by the computed
BuildKey when a different current generation exists. The typed validated
builder path admits a candidate using the same manifest/input checks,
content-addressed object hash and ordinary reader as the current-hit path.
On success it atomically updates the current pointer, index and projection
without seeding a semantic session, loading the advisory query graph or
writing another artifact object. The typed validator is reusable (`FnMut`)
because a rejected historical candidate may be followed by independent
validation of the current generation. No history scan or retention extension
is required. The check-only semantic probe remains current-generation-only.


The Universe package lock moves from `artifacts/universe.telosc.lock` to
`packages/universe/.telos/lock`. Consumers find the state directory through
`TELOS_UNIVERSE_STATE` (set in `.cargo/config.toml`), read
`current/<profile>` and its manifest (two small reads), and compare producer
fingerprints against `telos_producer_fingerprint::PRODUCER`.

## Live Universe source (S1)

`telos-modules/build.rs`:

- `embedded` (default when unset): unchanged behavior.
- `live`: emits `cargo:rerun-if-env-changed=TELOS_UNIVERSE_SOURCE`, reruns
  only on `packages/universe/Archon.toml` and `build.rs`; generates a constant
  holding the Universe source root relative to `CARGO_MANIFEST_DIR`, resolved
  to absolute at build time.

`UniverseSourceProvider` gains a private `Source` enum
(`Embedded(&'static …)` | `Live { root, tree: OnceLock<Arc<LiveTree>> }`).
`LiveTree` is discovered and read once per process on first use (≈1 MB, 177
files), immutable afterwards, so a process sees one consistent snapshot.
`is_canonical()` is true for both modes; the canonical world is keyed by the
source digest, so the in-process `IMAGE` cache stays correct.

`embedded_universe_source_digest` is renamed
`universe_source_digest` (old name kept as a deprecated alias for one
release) and hashes whatever the provider serves.

Failure mode: a live tree that no longer matches the binary's native
primitives fails `verify_native_contracts` with its existing diagnostic; the
message gains "binary built before the Universe edit? rebuild with cargo".

## Semantic warm start (S4)

```rust
pub struct PriorGeneration {
    world: ReconstructedSemanticWorld,   // from the SEMANTIC section
    queries: ReconstructedQueryEntries,  // from QueryImageV4, persisted kinds only
    sources: BTreeMap<ModuleId, SourceFingerprint>,
}

impl SemanticWorkspaceSession {
    pub fn resume(prior: PriorGeneration, workspace: WorkspaceId) -> Result<Self, ResumeRejected>;
}
```

`resume` seeds the session's `SemanticDb` mutable lane (not the immutable
canonical authority) with each reconstructed product as `Ready` at revision 0,
with its `DependencyEdge`s in the `DependencyIndex`, and the type store from
the reconstructed world. The builder then:

1. `purge_module` for every module absent from current sources;
2. `begin_revision`;
3. `update(SemanticWorkspaceInput { module_graph_changed: added || deleted, … })`
   with current sources — ParsedModule input fingerprints detect the changed
   modules; revalidation does the rest;
4. runs non-query whole-world passes (`validate_publication`,
   `freeze`, `aggregate_dependency_fingerprints`, runtime/metadata
   requirements) in full.

Retirement and export: export MUST be rooted at current declarations and
query roots, so types or products orphaned by an edit never reach the
artifact. S0 verifies the current export is reachability-rooted; if any
section enumerates the whole type store, S4 first makes it rooted.

Universe specifics: the Universe build starts from
`canonical_universe_semantic_baseline()`. S0 measures the baseline's cost;
if material, the baseline is reconstructed from the prior generation too.

## Executable module products (S5)

```rust
pub struct ModuleExecutableProduct {
    module: StableModuleRef,
    key: ArtifactDigest,                 // reuse key, below
    prototypes: Vec<PortablePrototype>,  // indices local to this module
    constants: Vec<PortableConstant>,
    external_refs: Vec<SymbolicRef>,     // stable identities, no foreign indices
}
```

Reuse key = H(`lowering` + `container` fingerprints, the module's own body
and signature product fingerprints, the fingerprints of every foreign fact the
lowering read). Foreign reads are recorded by a `LoweringReadRecorder` threaded
through `ProgramCompiler` for: class/field layouts, selector and dispatch
slots, foreign static constants, inlined foreign bodies (if any; S0 census).
Products live in `.telos/objects/`, referenced from the manifest.

Assembly concatenates module products in canonical module order, renumbers
prototype and constant indices, deduplicates constants in canonical order, and
then runs the existing executable validator. Cold builds take the same path.

## Package builds (S6)

`telos compile --state <dir>` enables the engine for packages. Archon passes
`<package>/.telos` and moves `target/archon` outputs into
`<package>/.telos/build/<profile>/`. Dependency edges use the dependency's
interface digest for interface-only consumers and its artifact digest
otherwise; until a consumer kind proves it reads only the interface, it uses
the artifact digest (spec: over-invalidation allowed initially, not as the
permanent contract).

## Explain output

`--explain` renders through the in-house diagnostics renderer
(PDR-0014). Shape:

```text
universe  Incremental  (1 source module changed)
  changed     universe.reflection.method
  recomputed  CallableBody universe.reflection.Method.describe   <- source changed
              CallableSignature …                                 (none: fingerprint unchanged)
  reused      4 812 queries, 176 executable modules
  rebuilt     1 executable module
  published   generation 8a4e…c92f -> artifacts/universe.telosc
```

Numbers above are illustrative.
