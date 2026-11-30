# 01 — Current state (census at `54ab11eb5`)

Provenance tags: **[V]** read in source during this census; **[R]** stated by
the 2026-10-25 architecture audit and not re-verified here; **[O]** open, to
be measured in slice S0. Citations name greppable symbols, not line numbers.

## Universe artifact path

- [V] `telos-core/src/modules/universe_artifact_store.rs` is the disk
  authority. `configured_universe_artifact()` resolves once per process into
  `CONFIGURED_UNIVERSE_ARTIFACT: OnceLock<…>`.
- [V] Freshness (`load_fresh`): artifact must validate, carry a portable
  executable, and its header `source_digest` must equal
  `embedded_universe_source_digest()` (all Universe modules, module-id order,
  length-prefixed id + text under `DOMAIN_SOURCE`).
- [V] Stale handling (`resolve_configured_universe_artifact`): strict mode
  (`TELOS_UNIVERSE_ARTIFACT_STRICT`) panics; otherwise lock
  `<artifact>.telosc.lock` with `File::lock`, re-check, then
  `regenerate_universe_artifact` → `canonical_universe_program()` →
  `build_full_universe_telosc` → `write_full_universe_telosc`. No previous
  state is consulted. This is audit finding INC-01, confirmed.
- [V] Compiler changes that do not touch Universe source are invisible to
  freshness; `committed_universe_artifact_is_current`
  (`telos-core/tests/core/modules/universe_artifact_store.rs`) rebuilds and
  byte-compares as the backstop. Consequence beyond the audit: during local
  development, test processes silently run against a Universe compiled by an
  older compiler until that test runs.
- [V] `.cargo/config.toml` sets `TELOS_UNIVERSE_ARTIFACT` to
  `artifacts/universe.telosc`. The committed file is **27.5 MB**; every
  regeneration is a new 27.5 MB git blob.
- [V] `scripts/verify.sh` runs artifact-backed `cargo nextest`, then a
  source-bootstrap lane (`scripts/source-bootstrap-tests.sh`). No explicit
  refresh step precedes nextest.

## Universe source embedding

- [V] `telos-modules/build.rs` walks `packages/universe/src` and emits
  `include_str!` per file. `UniverseSourceProvider::new()` serves that text.
  Every Universe edit therefore re-runs the build script and recompiles
  `telos-modules` and every crate depending on it (semantic, core, CLIs,
  all test binaries) before any test runs. **This Rust rebuild, not Universe
  compilation, is plausibly the dominant cost of the edit-test loop** [O].
- [V] `UniverseSourceProvider::with_test_source_override` exists (test seam,
  one module). `canonical_universe_formal_image_with_provider` builds a
  private world for non-canonical providers. There is no production
  live-tree provider.
- [V] Universe size: 177 source files, 1.0 MB.

## Canonical Universe build pipeline

[V] `build_canonical_universe_program` (`canonical_universe.rs`):

1. `NativeSourceIndex::build()` + `verify_native_contracts`;
2. `ModuleResolver::load_interface` per unit, `resolve_import` per import;
3. `ModuleLinker::link_semantic`;
4. `canonical_universe_formal_image()` — semantic analysis;
5. `ensure_executable_match_coverage`, runtime/metadata requirements;
6. `finalize_executable_with_availability`;
7. `ProgramCompiler::compile_analyzed_for_canonical_bootstrap` — lowering;
8. (in `canonical_artifact.rs`) export, encode, validate, write.

[V] Semantic analysis (`canonical_image.rs`, fn `build`) runs one
`SemanticWorkspaceSession::from_baseline(...)` and a single
`session.update(SemanticWorkspaceInput { … generation: 0, module_graph_changed: false, … })`,
then `validate_publication`, `CanonicalSemanticQueryImage::freeze(session.db(), …)`,
`aggregate_dependency_fingerprints`. **The cold build already runs through the
incremental workspace session**; it is simply never resumed.

[V] Phase spans exist: `image_span(ImagePhase::{CacheLookup, Build, Bootstrap, Validate, QueryFreeze, …})`
and `telos-observability` counters. No per-phase Universe build breakdown is
recorded in `docs/perf/history/vm-optimization/SCOREBOARD.md` [O].

## Semantic incrementality

[V] `telos-semantic/src/db/mod.rs` `SemanticDb`: revisions
(`begin_revision`), `query_states`, `products`, `last_known_good`,
`DependencyIndex`, `validate_reuse(key, input_fingerprint)`,
`validate_ready(key)` (checks every recorded `DependencyEdge` observed
fingerprint), `invalidate`, `invalidate_roots`, `retire_query`,
`purge_module`, `revision_recomputed_keys`, `revision_revalidated_keys`,
lifecycle events `DirectReuse | RevalidatedReuse | Recomputed | Invalidated`.
This is a red-green engine with early cutoff. INC-03's "partial
infrastructure" understates it: the in-process engine is complete; what is
missing is cross-process resumption.

[V] `canonical_query_persistence(QueryKind)` classifies kinds:

- `EligibleStructural`: ParsedModule, UnlinkedInterface, ResolvedImports,
  LinkedInterface, DeclarationShell, HierarchyEdge, CallableDefinition,
  CallableSignature, FieldSignature, DeclarationSurface, TraitHeader,
  TraitSurface, DataDeclaration, EnumDeclaration, AssociatedSurface,
  TypeMemberDeclaration, ModuleStaticBindingCatalog, ModuleStaticBindings;
- `OpenWorld`: GenericConformance, ConformanceDispatch, TraitDispatchBucket,
  CallableBody, CheckedStaticBody;
- `Unsupported` (in-session only): SemanticComponent,
  ConstructorInitialization, AttributeArgument, CallableEffects,
  CallableControl, CallableTermination, and others.

[V] `docs/tasks/evidence/imported/audit/fingerprint-raw-id-ledger.md` tracks raw-ID hazards in
persisted fingerprints; L1–L6 recorded fixed or ruled. INC-06's portability
requirement is therefore partly met for persisted kinds and is a documented
hazard for `Unsupported` ones.

## The artifact already stores a dependency graph

[V] `telos-semantic/src/artifact/query.rs`: the query image
(`QueryImageV4`) carries `supported_roots[*].dependency_indices` and
`dependency_evidence`; validation rejects cycles and out-of-policy evidence;
reconstruction relocates each root into a live `QueryKey` with
`DependencyEdge { dependency, observed_fingerprint }` lists, under an
`AllocationBudget`. `QueryReconstructionCensus` / `QueryProductKindCensusRow`
already count reconstruction per phase and per kind.

**Consequence:** the audit's §15.1 claim that an existing artifact may lack
dependency provenance does not hold for persisted kinds. The previous
`.telosc` is a usable warm-start product store (decision D2).

## Executable image

- [V] `docs/spec/compiler/telosc.md` §Executable image: the build
  adapter reuses the existing emitter in an isolated VM, captures code before
  initializer execution; prototypes cover modules, initializers, nested
  callables; constants referring to callables use **prototype indices**;
  class/type/native references use stable identities or recipes; portable
  type-recipe IDs are canonical publication coordinates independent of
  discovery order.
- [O] Whether lowering of module `M` reads other modules' bodies (inlining,
  constant folding of foreign statics) or only their layouts/selectors.
  Determines the executable reuse key (D7).

## Package path

- [V] `telos-cli` (`telos`): `compile`, `check`, `run`, `repl`, `inspect`,
  `verify`, `doc`; takes explicit resolved inputs (`--universe`, dependency
  `NAME@VERSION=FILE[#DIGEST]`); never resolves.
- [V] `archon/src/cli.rs` writes build output to `<root>/target/archon`
  (default `output_dir`). No `.telos/` or `.archon/` directory exists in code.
- [R] `PackageCompilerImage` (`package_image.rs`),
  `build_package_telosc` (`package_artifact.rs`), executable builder
  (`package_executable.rs`), `CanonicalDependencyFingerprints` aggregation.

## Repository hygiene

- [V] `.gitignore` ignores `*.telosc` except `/artifacts/universe.telosc`,
  and `/artifacts/*.lock`. No `.telos/` entry yet.
