//! Incremental compilation engine coordinating package state, freshness authorities, and publication.

use super::manifest::{GenerationManifest, MANIFEST_SCHEMA_VERSION};
use super::state::{PackageStateDir, SourceStatIndex, StateDirError};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read as _, Write as _};
use std::path::Path;
use telos_common::source_layout::{SourceFileName, classify_source_file_name};
use telos_compiler_artifact::digest::{ArtifactDigest, ArtifactHasher, DOMAIN_SOURCE};
use telos_producer_fingerprint::{PRODUCER, ProducerFamily, ProducerFingerprints};
use thiserror::Error;

type SourceDigestSummary = (ArtifactDigest, BTreeMap<String, ArtifactDigest>, (usize, usize, usize));

fn same_file_bytes(path: &Path, expected: &[u8]) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let Ok(meta) = file.metadata() else {
        return false;
    };
    if meta.len() != expected.len() as u64 {
        return false;
    }
    let mut buffer = [0u8; 32768];
    for chunk in expected.chunks(buffer.len()) {
        if file.read_exact(&mut buffer[..chunk.len()]).is_err() || &buffer[..chunk.len()] != chunk {
            return false;
        }
    }
    matches!(file.read(&mut buffer[..1]), Ok(0))
}

const DOMAIN_BUILD_KEY: &str = "telos:build-key";

/// Failpoint hook for crash injection testing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailPoint {
    /// Before invoking compiler build step.
    BeforeBuild,
    /// After compiler build step.
    AfterBuild,
    /// After candidate encode.
    AfterEncode,
    /// After candidate validation.
    AfterValidate,
    /// Before committing current pointer (Steps 6-10).
    BeforeCommit,
    /// After committing current pointer, before projection.
    AfterCommitBeforeProjection,
    /// Before writing output projection.
    BeforeProjection,
}

thread_local! {
    static ACTIVE_FAILPOINT: std::cell::Cell<Option<FailPoint>> = const { std::cell::Cell::new(None) };
}

/// Sets the thread-local active failpoint for crash injection testing.
pub fn set_failpoint(point: Option<FailPoint>) {
    ACTIVE_FAILPOINT.with(|cell| cell.set(point));
}

fn check_failpoint<E>(point: FailPoint) -> Result<(), BuildError<E>> {
    let active = ACTIVE_FAILPOINT.with(|cell| cell.get());
    if active == Some(point) {
        ACTIVE_FAILPOINT.with(|cell| cell.set(None));
        return Err(BuildError::InjectedCrash(point));
    }
    Ok(())
}

/// Errors arising during an incremental or cold build.
#[derive(Debug, Error)]
pub enum BuildError<E = String> {
    /// State directory operation failure.
    #[error("state error: {0}")]
    State(#[from] StateDirError),
    /// File I/O failure.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// The compilation step failed.
    #[error("compilation failed: {0}")]
    Compilation(E),
    /// Candidate validation failed.
    #[error("candidate artifact invalid: {0}")]
    Validation(String),
    /// Injected crash for verification.
    #[error("injected failpoint crash: {0:?}")]
    InjectedCrash(FailPoint),
}

/// Outcome classification of one build request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Disposition {
    /// Current generation is fresh. Nothing was compiled or written.
    Unchanged,
    /// A retained exact-input generation was admitted and made current without compilation.
    Restored,
    /// Reassembled artifact from existing products (container change only).
    Reassembled,
    /// Re-lowered executable products from existing semantic world.
    Relowered,
    /// Incremental rebuild of invalidated products.
    Incremental,
    /// Cold build from source without reusing previous generation.
    Cold(ColdCause),
}

/// The specific reason a build ran cold.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ColdCause {
    /// No usable previous generation or state found.
    NoState,
    /// Schema version mismatch forced full invalidation.
    Schema,
    /// A compiler producer family changed.
    Producer(ProducerFamily),
    /// Package source files changed.
    SourceChanged,
    /// Dependency artifacts changed.
    DependencyChanged,
    /// Warm start was rejected by reconstruction.
    WarmStartRejected(String),
    /// Cold build was explicitly forced.
    Forced,
}

impl std::fmt::Display for ColdCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoState => write!(f, "no-state"),
            Self::Schema => write!(f, "schema"),
            Self::Producer(family) => write!(f, "producer:{family}"),
            Self::SourceChanged => write!(f, "source-changed"),
            Self::DependencyChanged => write!(f, "dependency-changed"),
            Self::WarmStartRejected(reason) => write!(f, "warm-start-rejected:{reason}"),
            Self::Forced => write!(f, "forced"),
        }
    }
}

/// Timing breakdown for compiler phases in nanoseconds.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PhaseTimings {
    /// Source parsing and indexing.
    pub parse_ns: u64,
    /// Module linking and interface resolution.
    pub link_ns: u64,
    /// Semantic analysis and type checking.
    pub semantic_ns: u64,
    /// Canonical image freezing and export.
    pub freeze_ns: u64,
    /// Bytecode and metadata lowering.
    pub lower_ns: u64,
    /// Container encoding.
    pub encode_ns: u64,
    /// Consumer artifact validation.
    pub validate_ns: u64,
}

/// Counts and metrics for a completed build.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BuildStats {
    /// Query products actually recomputed, grouped by semantic query kind.
    pub queries_recomputed: BTreeMap<telos_semantic::db::QueryKind, usize>,
    /// Query products reused after dependency validation.
    pub queries_revalidated: BTreeMap<telos_semantic::db::QueryKind, usize>,
    /// Persisted products still current without recomputation or revalidation.
    pub queries_reused: BTreeMap<telos_semantic::db::QueryKind, usize>,
    /// Persisted roots absent from the new published query image.
    pub queries_retired: BTreeMap<telos_semantic::db::QueryKind, usize>,
    /// Executable modules lowered in this build.
    pub executable_modules_rebuilt: usize,
    /// Executable modules retained without lowering.
    pub executable_modules_reused: usize,
    /// Number of source modules changed.
    pub sources_changed: usize,
    /// Number of source modules added.
    pub sources_added: usize,
    /// Number of source modules deleted.
    pub sources_deleted: usize,
    /// Whether an artifact file was written to disk.
    pub artifact_written: bool,
    /// Provider invocation count per query kind.
    pub provider_invocations: BTreeMap<telos_semantic::db::QueryKind, u64>,
    /// Provider wall-clock time in nanoseconds per query kind.
    pub provider_wall_time_ns: BTreeMap<telos_semantic::db::QueryKind, u64>,
    /// Time spent before reuse validation in nanoseconds per query kind.
    pub time_before_reuse_ns: BTreeMap<telos_semantic::db::QueryKind, u64>,
    /// Invalidation reason counters.
    pub invalidation_reasons: telos_semantic::db::InvalidationReasonCounts,
    /// Cold/warm phase-level timing breakdown.
    pub phase_timings: PhaseTimings,
}

/// A resolved dependency passed to the build request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDependencyArtifact {
    /// Dependency package name.
    pub name: String,
    /// Exact artifact digest.
    pub artifact_digest: ArtifactDigest,
    /// Interface digest.
    pub interface_digest: ArtifactDigest,
}

/// A prior semantic generation independently admitted under the current exact
/// dependency closure. Changed source inputs can seed revalidation, but never
/// authorize an unchanged-check result.
#[derive(Debug)]
pub enum SemanticPrior<P> {
    Unavailable,
    Fresh(P),
    ChangedSources(P),
}

/// Classifies dependency changes without treating the module-world digest as
/// complete semantic interface authority. Only Exact authorizes existing reuse.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DependencyChange {
    Exact,
    SameModuleWorld,
    InterfaceOrTopologyChanged,
}

/// Manifest dependency names, artifact digests and module-world digests are
/// compared independently. Duplicate names and changed Universe/configuration
/// are conservatively excluded from the same-module-world candidate class.
pub fn classify_dependency_changes(previous: &[super::manifest::DependencyManifestEntry], current: &[ResolvedDependencyArtifact]) -> DependencyChange {
    let mut old = previous.iter().map(|d| (&d.name, d.artifact_digest, d.interface_digest)).collect::<Vec<_>>();
    let mut new = current.iter().map(|d| (&d.name, d.artifact_digest, d.interface_digest)).collect::<Vec<_>>();
    old.sort_unstable();
    new.sort_unstable();
    if old == new {
        return DependencyChange::Exact;
    }
    if old.len() != new.len() || old.windows(2).any(|w| w[0].0 == w[1].0) || new.windows(2).any(|w| w[0].0 == w[1].0) {
        return DependencyChange::InterfaceOrTopologyChanged;
    }
    if old
        .iter()
        .zip(&new)
        .all(|(a, b)| a.0 == b.0 && a.2 == b.2 && (!a.0.starts_with('@') || a.1 == b.1))
    {
        DependencyChange::SameModuleWorld
    } else {
        DependencyChange::InterfaceOrTopologyChanged
    }
}

/// Build request specifying inputs, options, and target directories.
#[derive(Clone, Debug)]
pub struct BuildRequest<'a> {
    /// Directory holding the package's sources and manifests.
    pub package_root: &'a Path,
    /// Exact package name.
    pub package_name: String,
    /// Optional package namespace.
    pub package_namespace: Option<String>,
    /// Package version.
    pub package_version: String,
    /// Build profile (e.g. "debug", "release").
    pub profile: String,
    /// Path to `<package>/.telos/`.
    pub state_dir: &'a Path,
    /// Optional output projection path (e.g. `artifacts/universe.telosc`).
    pub projection: Option<&'a Path>,
    /// Resolved dependency artifacts.
    pub dependencies: &'a [ResolvedDependencyArtifact],
    /// Whether to force a cold build.
    pub force_cold: bool,
    /// Optional producer fingerprint override (for testing invalidations).
    pub producer_override: Option<ProducerFingerprints>,
}

impl BuildRequest<'_> {
    /// Producer fingerprints this request builds under, honoring
    /// [`Self::producer_override`].
    pub fn producer_fingerprints(&self) -> ProducerFingerprints {
        self.producer_override.unwrap_or(PRODUCER)
    }
}

/// Result report produced by a build execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildReport {
    /// Reported outcome disposition.
    pub disposition: Disposition,
    /// Satisfied generation BuildKey.
    pub generation: ArtifactDigest,
    /// Published `.telosc` artifact digest.
    pub artifact_digest: ArtifactDigest,
    /// Execution statistics.
    pub stats: BuildStats,
}

/// Compatible previous generation offered to a compiler under the package lock.
pub struct PriorBuild<'a, P = ()> {
    pub manifest: &'a GenerationManifest,
    pub bytes: &'a [u8],
    pub disposition: Disposition,
    /// Prior incremental evidence graph, when the manifest named one and it
    /// loaded and validated for the current semantic producer.
    pub incremental_graph: Option<&'a telos_semantic::incremental::IncrementalQueryGraphV1>,
    /// In-process typed validation receipt produced by `validate_cached`.
    pub validated: &'a P,
}

/// Candidate compilation and the work performed to produce it.
#[derive(Default)]
pub struct CompiledArtifact {
    pub bytes: Vec<u8>,
    pub stats: BuildStats,
    /// Source provenance recorded by the artifact producer. Package publication
    /// may use a different domain and reachable-module set from source scanning.
    pub source_digest: Option<ArtifactDigest>,
    /// Set only when reconstructing the prior failed and a cold build succeeded.
    pub warm_start_rejection: Option<String>,
    /// Encoded incremental evidence graph for this generation, if the
    /// compiler captured one. It is stored beside the artifact and never
    /// changes the artifact bytes.
    pub incremental_graph: Option<Vec<u8>>,
}

/// Incremental build coordinator.
#[derive(Default)]
pub struct IncrementalBuilder;

impl IncrementalBuilder {
    /// Creates a new builder instance.
    pub fn new() -> Self {
        Self
    }

    /// Executes the 14-step incremental build protocol with a supplied compilation closure.
    pub fn build_with_compiler<F>(&self, request: &BuildRequest<'_>, compiler: F) -> Result<BuildReport, BuildError<String>>
    where
        F: FnOnce(&BuildRequest<'_>, &Path) -> Result<Vec<u8>, String>,
    {
        self.build_inner(
            request,
            false,
            false,
            |request, staging, _prior: Option<&PriorBuild<'_, ()>>| {
                compiler(request, staging).map(|bytes| CompiledArtifact {
                    bytes,
                    ..CompiledArtifact::default()
                })
            },
            |_, _| Ok(()),
            |_, _| Ok(()),
        )
    }

    /// Runs the same publication protocol with an optional compatible prior.
    /// The compiler validates the artifact through its normal reader before
    /// reusing products and reports reconstruction rejection after cold fallback.
    pub fn build_with_incremental_compiler<F, E>(&self, request: &BuildRequest<'_>, compiler: F) -> Result<BuildReport, BuildError<E>>
    where
        F: FnOnce(&BuildRequest<'_>, &Path, Option<&PriorBuild<'_, ()>>) -> Result<CompiledArtifact, E>,
        E: std::fmt::Display + std::fmt::Debug,
    {
        self.build_inner(request, true, false, compiler, |_, _| Ok(()), |_, _| Ok(()))
    }

    /// Validates cached compiler products under the package lock before either
    /// offering a warm prior or refreshing an unchanged output projection.
    /// Rejection discards disposable state and leaves the prior output intact
    /// unless a replacement successfully compiles and publishes.
    pub fn build_with_validated_incremental_compiler<F, V, E>(
        &self,
        request: &BuildRequest<'_>,
        compiler: F,
        validate_cached: V,
    ) -> Result<BuildReport, BuildError<E>>
    where
        F: FnOnce(&BuildRequest<'_>, &Path, Option<&PriorBuild<'_, ()>>) -> Result<CompiledArtifact, E>,
        V: FnOnce(&GenerationManifest, &[u8]) -> Result<(), String>,
        E: std::fmt::Display + std::fmt::Debug,
    {
        let mut validate_cached = Some(validate_cached);
        self.build_inner(
            request,
            true,
            false,
            compiler,
            |manifest, bytes| validate_cached.take().expect("single prior validation")(manifest, bytes),
            |_, _| Ok(()),
        )
    }

    /// Typed variant of [`Self::build_with_validated_incremental_compiler`] that
    /// checks manifest-only warm-start eligibility before reading prior bytes
    /// and threads a non-forgeable typed receipt `P` from `validate_cached`
    /// directly into `compiler`. Exact historical generations are tried first;
    /// rejection can invoke validation again for the current warm prior.
    pub fn build_with_typed_validated_incremental_compiler<P, F, V, W, E>(
        &self,
        request: &BuildRequest<'_>,
        compiler: F,
        validate_cached: V,
        check_warm_eligible: W,
    ) -> Result<BuildReport, BuildError<E>>
    where
        F: FnOnce(&BuildRequest<'_>, &Path, Option<&PriorBuild<'_, P>>) -> Result<CompiledArtifact, E>,
        V: FnMut(&GenerationManifest, &[u8]) -> Result<P, String>,
        W: FnOnce(&GenerationManifest, &Disposition) -> Result<(), String>,
        E: std::fmt::Display + std::fmt::Debug,
    {
        self.build_inner(request, true, true, compiler, validate_cached, check_warm_eligible)
    }

    /// Runs a cold/no-op compiler that returns artifact provenance and metrics.
    pub fn build_with_compiler_output<F>(&self, request: &BuildRequest<'_>, compiler: F) -> Result<BuildReport, BuildError<String>>
    where
        F: FnOnce(&BuildRequest<'_>, &Path) -> Result<CompiledArtifact, String>,
    {
        self.build_inner(
            request,
            false,
            false,
            |request, staging, _: Option<&PriorBuild<'_, ()>>| compiler(request, staging),
            |_, _| Ok(()),
            |_, _| Ok(()),
        )
    }

    /// Probes whether a prior validated package artifact in `request.state_dir`
    /// proves semantic freshness for `request` without building or mutating
    /// compiler state.
    ///
    /// Semantic freshness requires matching package identity, profile,
    /// `frontend`/`semantic`/`shared` producer fingerprints, source module
    /// digests, exact dependency/Universe/configuration digests, an intact
    /// content-addressed prior object, and independent admission via
    /// `validate_cached`. Lowering- or container-only producer changes remain
    /// valid semantic hits when the prior object still admits.
    pub fn probe_semantic_freshness<V>(&self, request: &BuildRequest<'_>, validate_cached: V) -> Result<bool, BuildError<()>>
    where
        V: FnOnce(&GenerationManifest, &[u8]) -> Result<(), String>,
    {
        Ok(matches!(
            self.probe_semantic_prior_impl(request, false, validate_cached)?,
            SemanticPrior::Fresh(())
        ))
    }

    /// Acquires an independently validated typed prior for check-only semantic
    /// revalidation. A changed-source result must execute ordinary semantic
    /// analysis with the admitted prior as a seed; it is not a freshness hit.
    pub fn probe_semantic_prior<P, V>(&self, request: &BuildRequest<'_>, validate_cached: V) -> Result<SemanticPrior<P>, BuildError<()>>
    where
        V: FnOnce(&GenerationManifest, &[u8]) -> Result<P, String>,
    {
        self.probe_semantic_prior_impl(request, true, validate_cached)
    }

    pub(crate) fn probe_semantic_prior_impl<P, V>(
        &self,
        request: &BuildRequest<'_>,
        allow_changed_sources: bool,
        validate_cached: V,
    ) -> Result<SemanticPrior<P>, BuildError<()>>
    where
        V: FnOnce(&GenerationManifest, &[u8]) -> Result<P, String>,
    {
        if request.force_cold || !request.state_dir.exists() {
            return Ok(SemanticPrior::Unavailable);
        }
        let state = PackageStateDir::open(request.state_dir)?;
        let _lock = state.lock()?;
        let Some(previous_generation_id) = state.read_current(&request.profile) else {
            return Ok(SemanticPrior::Unavailable);
        };
        let Some(prev) = state.read_manifest(&previous_generation_id).ok().filter(|manifest| {
            manifest.build_key == previous_generation_id
                && manifest.package_name == request.package_name
                && manifest.package_namespace == request.package_namespace
                && manifest.package_version == request.package_version
                && manifest.profile == request.profile
                && manifest.objects.contains(&manifest.artifact_digest)
        }) else {
            return Ok(SemanticPrior::Unavailable);
        };
        let producer_fps = request.producer_fingerprints();
        if prev.producer_fingerprints.frontend != producer_fps.frontend
            || prev.producer_fingerprints.semantic != producer_fps.semantic
            || prev.producer_fingerprints.shared != producer_fps.shared
        {
            return Ok(SemanticPrior::Unavailable);
        }
        // Reject a known incompatible dependency closure before source scanning
        // or admitting the prior artifact. Equal module-world digests alone
        // do not certify reusable semantic products.
        if classify_dependency_changes(&prev.dependencies, request.dependencies) != DependencyChange::Exact {
            return Ok(SemanticPrior::Unavailable);
        }
        let (_, module_fingerprints, _) = self.scan_and_hash_sources(request, &state)?;
        let unchanged_sources = prev.module_fingerprints == module_fingerprints;
        if !unchanged_sources && !allow_changed_sources {
            return Ok(SemanticPrior::Unavailable);
        }
        let Some(bytes) = fs::read(state.object_path(&prev.artifact_digest))
            .ok()
            .filter(|bytes| ArtifactDigest::digest(bytes) == prev.artifact_digest)
        else {
            return Ok(SemanticPrior::Unavailable);
        };
        crate::perf_counter!(telos_observability::PerfCounter::PriorObjectReadCount, 1);
        Ok(match validate_cached(&prev, &bytes) {
            Ok(value) if unchanged_sources => SemanticPrior::Fresh(value),
            Ok(value) => SemanticPrior::ChangedSources(value),
            Err(_) => SemanticPrior::Unavailable,
        })
    }

    /// Verify a previously validated full product under the normal state lock.
    /// Any missing evidence falls through to build_inner, including projection
    /// repair. The pinned bytes were authenticated and hashed at admission.
    pub(crate) fn retained_generation(
        &self,
        request: &BuildRequest<'_>,
        generation: ArtifactDigest,
        object: ArtifactDigest,
        pinned: &[u8],
    ) -> Option<GenerationManifest> {
        let state = PackageStateDir::open(request.state_dir).ok()?;
        let _lock = state.lock().ok()?;
        if state.read_current(&request.profile)? != generation {
            return None;
        }
        let manifest = state.read_manifest(&generation).ok()?;
        let (source, modules, _) = self.scan_and_hash_sources::<()>(request, &state).ok()?;
        let producers = request.producer_fingerprints();
        let key = self.compute_build_key(request, &source, &modules, &producers);
        if generation != key
            || manifest.artifact_digest != object
            || !exact_generation_matches(&manifest, request, key, &modules, &producers)
            || !same_file_bytes(&state.object_path(&object), pinned)
            || !same_file_bytes(request.projection?, pinned)
        {
            return None;
        }
        Some(manifest)
    }

    fn build_inner<P, F, V, W, E>(
        &self,
        request: &BuildRequest<'_>,
        supports_warm_start: bool,
        supports_historical_reuse: bool,
        compiler: F,
        mut validate_cached: V,
        check_warm_eligible: W,
    ) -> Result<BuildReport, BuildError<E>>
    where
        F: FnOnce(&BuildRequest<'_>, &Path, Option<&PriorBuild<'_, P>>) -> Result<CompiledArtifact, E>,
        V: FnMut(&GenerationManifest, &[u8]) -> Result<P, String>,
        W: FnOnce(&GenerationManifest, &Disposition) -> Result<(), String>,
        E: std::fmt::Display + std::fmt::Debug,
    {
        // 1. Acquire <package>/.telos/lock
        let state = PackageStateDir::open(request.state_dir)?;
        let _lock = state.lock()?;

        // 2. Read current pointer -> previous generation (manifest-only first; no object I/O yet)
        let previous_generation_id = state.read_current(&request.profile);
        let previous_manifest = previous_generation_id.as_ref().and_then(|id| {
            state.read_manifest(id).ok().filter(|manifest| {
                manifest.build_key == *id
                    && manifest.package_name == request.package_name
                    && manifest.package_namespace == request.package_namespace
                    && manifest.package_version == request.package_version
                    && manifest.profile == request.profile
            })
        });

        // 3. Compute inputs: source fingerprints (via sources.idx), producer fingerprints, BuildKey
        let t_scan = std::time::Instant::now();
        let (source_digest, module_fingerprints, _) = self.scan_and_hash_sources(request, &state)?;
        let scan_ns = t_scan.elapsed().as_nanos() as u64;
        // Compare committed inputs rather than the stat accelerator, which may
        // already have observed an earlier failed build of these same sources.
        let old_modules = previous_manifest.as_ref().map(|manifest| &manifest.module_fingerprints);
        let stat_changes = (
            module_fingerprints
                .iter()
                .filter(|(module, digest)| old_modules.and_then(|old| old.get(*module)).is_some_and(|old| old != *digest))
                .count(),
            module_fingerprints
                .keys()
                .filter(|module| old_modules.is_none_or(|old| !old.contains_key(*module)))
                .count(),
            old_modules.map_or(0, |old| old.keys().filter(|module| !module_fingerprints.contains_key(*module)).count()),
        );
        let producer_fps = request.producer_override.unwrap_or(PRODUCER);
        let build_key = self.compute_build_key(request, &source_digest, &module_fingerprints, &producer_fps);

        // A retained exact generation is a candidate, not a receipt. Look it
        // up directly by the computed key, before reconstructing the current
        // generation. Only the independently validated typed path opts in.
        // A failed historical candidate must not poison ordinary warm start.
        if supports_historical_reuse && !request.force_cold && previous_manifest.is_some() && previous_generation_id != Some(build_key) {
            crate::perf_counter!(telos_observability::PerfCounter::HistoricalGenerationLookupCount, 1);
            if let Ok(historical) = state.read_manifest(&build_key) {
                let t_val = std::time::Instant::now();
                if exact_generation_matches(&historical, request, build_key, &module_fingerprints, &producer_fps)
                    && let Ok(bytes) = fs::read(state.object_path(&historical.artifact_digest))
                    && ArtifactDigest::digest(&bytes) == historical.artifact_digest
                {
                    crate::perf_counter!(telos_observability::PerfCounter::PriorObjectReadCount, 1);
                    if validate_cached(&historical, &bytes).is_ok() {
                        let validate_ns = t_val.elapsed().as_nanos() as u64;
                        // Reuse the immutable object and manifest. Commit the
                        // pointer before projection exactly as on publication.
                        check_failpoint(FailPoint::BeforeCommit)?;
                        state.write_current(&request.profile, &build_key)?;
                        check_failpoint(FailPoint::AfterCommitBeforeProjection)?;
                        state.update_index(&request.profile, &build_key)?;
                        if let Some(projection) = request.projection {
                            check_failpoint(FailPoint::BeforeProjection)?;
                            write_projection(projection, &bytes)?;
                        }
                        crate::perf_counter!(telos_observability::PerfCounter::HistoricalGenerationRestoreCount, 1);
                        return Ok(BuildReport {
                            disposition: Disposition::Restored,
                            generation: build_key,
                            artifact_digest: historical.artifact_digest,
                            stats: BuildStats {
                                executable_modules_reused: module_fingerprints.len(),
                                sources_changed: stat_changes.0,
                                sources_added: stat_changes.1,
                                sources_deleted: stat_changes.2,
                                phase_timings: PhaseTimings {
                                    parse_ns: scan_ns,
                                    validate_ns,
                                    ..PhaseTimings::default()
                                },
                                ..BuildStats::default()
                            },
                        });
                    }
                }
                crate::perf_counter!(telos_observability::PerfCounter::HistoricalGenerationRejectCount, 1);
            }
        }

        // 4. Classify before any prior object read, validation, or query-graph load.
        let mut prior_rejection: Option<String> = None;
        let mut prior_bytes: Option<Vec<u8>> = None;
        let mut prior_validated: Option<P> = None;

        let hard_cold = if request.force_cold {
            Some(ColdCause::Forced)
        } else if previous_manifest.is_none() {
            Some(ColdCause::NoState)
        } else if let Some(prev) = &previous_manifest {
            if prev.producer_fingerprints.frontend != producer_fps.frontend {
                Some(ColdCause::Producer(ProducerFamily::Frontend))
            } else if prev.producer_fingerprints.semantic != producer_fps.semantic {
                Some(ColdCause::Producer(ProducerFamily::Semantic))
            } else if prev.producer_fingerprints.shared != producer_fps.shared {
                Some(ColdCause::Producer(ProducerFamily::Shared))
            } else {
                None
            }
        } else {
            None
        };

        let mut candidate_warm_disposition: Option<Disposition> = None;
        if hard_cold.is_none()
            && let Some(prev) = &previous_manifest
        {
            let is_exact_fresh = !request.force_cold && exact_generation_matches(prev, request, build_key, &module_fingerprints, &producer_fps);

            let eligible_for_object_read = if is_exact_fresh {
                true
            } else if !supports_warm_start {
                false
            } else {
                let mut old_dependencies = prev
                    .dependencies
                    .iter()
                    .map(|dependency| (&dependency.name, dependency.artifact_digest, dependency.interface_digest))
                    .collect::<Vec<_>>();
                let mut dependencies = request
                    .dependencies
                    .iter()
                    .map(|dependency| (&dependency.name, dependency.artifact_digest, dependency.interface_digest))
                    .collect::<Vec<_>>();
                old_dependencies.sort();
                dependencies.sort();
                let cand = if prev.module_fingerprints != module_fingerprints || old_dependencies != dependencies {
                    Disposition::Incremental
                } else if prev.producer_fingerprints.lowering != producer_fps.lowering {
                    Disposition::Relowered
                } else {
                    Disposition::Reassembled
                };
                match check_warm_eligible(prev, &cand) {
                    Ok(()) => {
                        candidate_warm_disposition = Some(cand);
                        true
                    }
                    Err(reason) => {
                        prior_rejection = Some(reason);
                        false
                    }
                }
            };

            if eligible_for_object_read {
                let t_val = std::time::Instant::now();
                let loaded = fs::read(state.object_path(&prev.artifact_digest))
                    .ok()
                    .filter(|bytes| ArtifactDigest::digest(bytes) == prev.artifact_digest);
                if let Some(bytes) = loaded {
                    crate::perf_counter!(telos_observability::PerfCounter::PriorObjectReadCount, 1);
                    match validate_cached(prev, &bytes) {
                        Ok(receipt) => {
                            let prior_validate_ns = t_val.elapsed().as_nanos() as u64;
                            if is_exact_fresh {
                                // Ensure output projection is synchronized using already-read &bytes (no duplicate read!)
                                if let Some(proj_path) = request.projection {
                                    if !proj_path.exists() || fs::read(proj_path).ok().map(|b| ArtifactDigest::digest(&b)) != Some(prev.artifact_digest) {
                                        write_projection(proj_path, &bytes)?;
                                    }
                                }
                                return Ok(BuildReport {
                                    disposition: Disposition::Unchanged,
                                    generation: build_key,
                                    artifact_digest: prev.artifact_digest,
                                    stats: BuildStats {
                                        executable_modules_reused: module_fingerprints.len(),
                                        phase_timings: PhaseTimings {
                                            parse_ns: scan_ns,
                                            validate_ns: prior_validate_ns,
                                            ..PhaseTimings::default()
                                        },
                                        ..BuildStats::default()
                                    },
                                });
                            }
                            prior_bytes = Some(bytes);
                            prior_validated = Some(receipt);
                        }
                        Err(reason) => {
                            prior_rejection = Some(reason);
                        }
                    }
                }
            }
        }

        // 5. Hard producer invalidations precede all reusable-stage decisions.
        let cold_cause = if let Some(cause) = hard_cold {
            cause
        } else if let Some(prev) = &previous_manifest {
            if prior_bytes.is_none() && (supports_warm_start || prev.build_key == build_key) {
                ColdCause::WarmStartRejected(prior_rejection.unwrap_or_else(|| "previous artifact object is missing or corrupt".into()))
            } else if prev.producer_fingerprints.lowering != producer_fps.lowering {
                ColdCause::Producer(ProducerFamily::Lowering)
            } else if prev.producer_fingerprints.container != producer_fps.container {
                ColdCause::Producer(ProducerFamily::Container)
            } else if prev.module_fingerprints != module_fingerprints {
                ColdCause::SourceChanged
            } else {
                ColdCause::DependencyChanged
            }
        } else {
            ColdCause::SourceChanged
        };
        let mut disposition = Disposition::Cold(cold_cause);

        // Load prior_graph ONLY when incremental warm start is actually viable and validated.
        let prior_graph = if candidate_warm_disposition == Some(Disposition::Incremental) && prior_validated.is_some() {
            previous_manifest
                .as_ref()
                .and_then(|manifest| manifest.incremental_graph_digest.as_ref())
                .and_then(|digest| {
                    crate::perf_counter!(telos_observability::PerfCounter::PriorQueryGraphLoadCount, 1);
                    state
                        .load_query_graph(digest, &producer_fps.semantic.0, telos_semantic::incremental::IncrementalGraphBudget::default())
                        .ok()
                })
        } else {
            None
        };

        let prior = previous_manifest
            .as_ref()
            .zip(prior_bytes.as_deref())
            .zip(prior_validated.as_ref())
            .zip(candidate_warm_disposition.clone())
            .map(|(((manifest, bytes), validated), cand)| {
                disposition = cand.clone();
                PriorBuild {
                    manifest,
                    bytes,
                    disposition: cand,
                    incremental_graph: prior_graph.as_ref(),
                    validated,
                }
            });

        // 6. Create staging/<txn>/
        let staging = state.create_staging_txn()?;
        check_failpoint(FailPoint::BeforeBuild)?;

        // 7. Compile through the selected reusable stage or the cold path.
        let compiled = compiler(request, &staging.path, prior.as_ref()).map_err(BuildError::Compilation)?;
        if let Some(reason) = compiled.warm_start_rejection {
            disposition = Disposition::Cold(ColdCause::WarmStartRejected(reason));
        }
        let candidate_bytes = compiled.bytes;
        let candidate_graph = compiled.incremental_graph;
        let artifact_source_digest = compiled.source_digest.unwrap_or(source_digest);
        check_failpoint(FailPoint::AfterBuild)?;

        // 8. Encode candidate into staging
        let t_encode_start = std::time::Instant::now();
        let candidate_path = staging.path.join("candidate.telosc");
        let mut candidate_file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&candidate_path)?;
        candidate_file.write_all(&candidate_bytes)?;
        let encode_overhead = t_encode_start.elapsed().as_nanos() as u64;
        check_failpoint(FailPoint::AfterEncode)?;

        // 9. Validate candidate artifact
        let t_validate_start = std::time::Instant::now();
        if candidate_bytes.is_empty() {
            return Err(BuildError::Validation("candidate bytes are empty".to_string()));
        }
        let artifact_digest = ArtifactDigest::digest(&candidate_bytes);
        let validate_overhead = t_validate_start.elapsed().as_nanos() as u64;
        check_failpoint(FailPoint::AfterValidate)?;

        // First-generation adoption / divergence check (D9)
        if previous_manifest.is_none() {
            if let Some(proj_path) = request.projection {
                if proj_path.exists() {
                    if let Ok(existing_bytes) = fs::read(proj_path) {
                        if existing_bytes == candidate_bytes {
                            // Adopted existing file; byte equality confirmed.
                        } else {
                            eprintln!("[telos] note: candidate artifact diverges from existing {}", proj_path.display());
                        }
                    }
                }
            }
        }

        // 10. Publish staged candidate to objects/<ab>/<artifact-digest>
        state.publish_object_from_staged(&artifact_digest, &candidate_path, candidate_file, &candidate_bytes)?;
        let incremental_graph_digest = candidate_graph.as_deref().map(|bytes| state.publish_query_graph(bytes)).transpose()?;

        // Create and write generation manifest
        let manifest = GenerationManifest {
            schema_version: MANIFEST_SCHEMA_VERSION,
            package_name: request.package_name.clone(),
            package_namespace: request.package_namespace.clone(),
            package_version: request.package_version.clone(),
            profile: request.profile.clone(),
            build_key,
            artifact_digest,
            source_digest: artifact_source_digest,
            module_fingerprints,
            producer_fingerprints: producer_fps,
            dependencies: request
                .dependencies
                .iter()
                .map(|d| super::manifest::DependencyManifestEntry {
                    name: d.name.clone(),
                    artifact_digest: d.artifact_digest,
                    interface_digest: d.interface_digest,
                })
                .collect(),
            objects: vec![artifact_digest],
            incremental_graph_digest,
        };
        state.write_manifest(&manifest)?;
        check_failpoint(FailPoint::BeforeCommit)?;

        // 11. Atomic rename over current/<profile> (THE COMMIT POINT)
        state.write_current(&request.profile, &build_key)?;
        check_failpoint(FailPoint::AfterCommitBeforeProjection)?;

        // 12. Update index/<profile>
        state.update_index(&request.profile, &build_key)?;

        // 13. Refresh output projection if requested
        if let Some(proj_path) = request.projection {
            check_failpoint(FailPoint::BeforeProjection)?;
            write_projection(proj_path, &candidate_bytes)?;
        }

        // 14. Transaction complete; clean staging and return
        staging.commit();

        Ok(BuildReport {
            disposition,
            generation: build_key,
            artifact_digest,
            stats: {
                let mut stats = compiled.stats;
                stats.sources_changed = stat_changes.0;
                stats.sources_added = stat_changes.1;
                stats.sources_deleted = stat_changes.2;
                stats.artifact_written = true;
                stats.phase_timings.encode_ns += encode_overhead;
                stats.phase_timings.validate_ns += validate_overhead;
                stats
            },
        })
    }

    fn scan_and_hash_sources<E>(&self, request: &BuildRequest<'_>, state: &PackageStateDir) -> Result<SourceDigestSummary, BuildError<E>> {
        let index_path = state.sources_index_path();
        let (mut stat_index, index_healthy) = SourceStatIndex::load_with_health(&index_path).unwrap_or_default();
        let mut index_dirty = !index_healthy;

        if request.package_name == "universe" {
            let provider = telos_modules::UniverseSourceProvider::new();
            let mut module_fingerprints = BTreeMap::new();
            let mut changed_count = 0;
            let mut added_count = 0;

            for node in provider.nodes() {
                let path = telos_modules::ModulePath::from_components(
                    node.path
                        .iter()
                        .map(|c| telos_modules::ModuleComponent::from_identifier(c).expect("canonical Universe component"))
                        .collect::<Vec<_>>(),
                );
                let module = telos_modules::ModuleId::universe(path);
                let module_name = module.to_string();
                if let Ok(source) = provider.source_text(&module) {
                    let mut hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
                    hasher.write(source.as_bytes());
                    let computed = hasher.finalize();

                    let next_entry = super::state::SourceStatEntry {
                        size: source.len() as u64,
                        mtime_ns: 0,
                        inode: 0,
                        digest: computed,
                    };
                    match stat_index.entries.get(&module_name) {
                        Some(prev) => {
                            if prev.digest != computed {
                                changed_count += 1;
                            }
                            if prev != &next_entry {
                                index_dirty = true;
                            }
                        }
                        None => {
                            added_count += 1;
                            index_dirty = true;
                        }
                    }
                    stat_index.entries.insert(module_name.clone(), next_entry);
                    module_fingerprints.insert(module_name, computed);
                }
            }

            let deleted_count = stat_index.entries.keys().filter(|k| !module_fingerprints.contains_key(*k)).count();
            if deleted_count > 0 {
                index_dirty = true;
            }

            stat_index.entries.retain(|k, _| module_fingerprints.contains_key(k));
            if index_dirty {
                let _ = stat_index.save(&index_path);
            }

            let whole_source_digest = crate::modules::universe_artifact_store::universe_source_digest();
            return Ok((whole_source_digest, module_fingerprints, (changed_count, added_count, deleted_count)));
        }

        let mut module_fingerprints = BTreeMap::new();

        let mut scanned_files = Vec::new();
        walk_source_files(request.package_root, request.package_root, &mut scanned_files)?;
        scanned_files.sort();

        let mut changed_count = 0;
        let mut added_count = 0;

        for rel_path in &scanned_files {
            let full_path = request.package_root.join(rel_path);
            let metadata = fs::metadata(&full_path)?;
            let size = metadata.len();
            let mtime_ns = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);

            #[cfg(unix)]
            let inode = {
                use std::os::unix::fs::MetadataExt;
                metadata.ino()
            };
            #[cfg(not(unix))]
            let inode = 0u64;

            // An in-place overwrite can preserve size, mtime and inode. A
            // stale stat hit must not certify either a check or its build fallback.
            let content = fs::read(&full_path)?;
            let mut hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
            hasher.write(&content);
            let digest = hasher.finalize();
            let next_entry = super::state::SourceStatEntry { size, mtime_ns, inode, digest };
            match stat_index.entries.get(rel_path) {
                Some(previous) => {
                    if previous.digest != digest {
                        changed_count += 1;
                    }
                    if previous != &next_entry {
                        index_dirty = true;
                    }
                }
                None => {
                    added_count += 1;
                    index_dirty = true;
                }
            }
            stat_index.entries.insert(rel_path.clone(), next_entry);
            module_fingerprints.insert(rel_path.clone(), digest);
        }

        let deleted_count = stat_index.entries.keys().filter(|k| !module_fingerprints.contains_key(*k)).count();
        if deleted_count > 0 {
            index_dirty = true;
        }

        // Prune deleted from stat index and save only when dirty or unhealthy.
        stat_index.entries.retain(|k, _| module_fingerprints.contains_key(k));
        if index_dirty {
            let _ = stat_index.save(&index_path);
        }

        // Whole-package source digest is hash of sorted module_id -> content_digest
        let mut pkg_hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
        for (module_id, digest) in &module_fingerprints {
            pkg_hasher.write_u64(module_id.len() as u64);
            pkg_hasher.write(module_id.as_bytes());
            pkg_hasher.write(&digest.0);
        }
        let whole_source_digest = pkg_hasher.finalize();

        Ok((whole_source_digest, module_fingerprints, (changed_count, added_count, deleted_count)))
    }

    fn compute_build_key(
        &self,
        request: &BuildRequest<'_>,
        source_digest: &ArtifactDigest,
        module_fingerprints: &BTreeMap<String, ArtifactDigest>,
        producer_fps: &ProducerFingerprints,
    ) -> ArtifactDigest {
        let mut hasher = ArtifactHasher::new_domain(DOMAIN_BUILD_KEY);
        write_hasher_str(&mut hasher, &request.package_name);
        if let Some(ns) = &request.package_namespace {
            write_hasher_str(&mut hasher, ns);
        }
        write_hasher_str(&mut hasher, &request.package_version);
        write_hasher_str(&mut hasher, &request.profile);

        hasher.write(&source_digest.0);
        for (k, v) in module_fingerprints {
            write_hasher_str(&mut hasher, k);
            hasher.write(&v.0);
        }

        hasher.write(&producer_fps.frontend.0);
        hasher.write(&producer_fps.semantic.0);
        hasher.write(&producer_fps.lowering.0);
        hasher.write(&producer_fps.container.0);
        hasher.write(&producer_fps.shared.0);

        for dep in request.dependencies {
            write_hasher_str(&mut hasher, &dep.name);
            hasher.write(&dep.artifact_digest.0);
            hasher.write(&dep.interface_digest.0);
        }

        hasher.finalize()
    }
}

/// A stored key alone is not sufficient: independently compare the manifest's
/// complete input coordinates. The artifact's producer-specific source
/// provenance is checked by the typed admission callback, not the scanner.
fn exact_generation_matches(
    manifest: &GenerationManifest,
    request: &BuildRequest<'_>,
    build_key: ArtifactDigest,
    modules: &BTreeMap<String, ArtifactDigest>,
    producers: &ProducerFingerprints,
) -> bool {
    if manifest.build_key != build_key
        || manifest.package_name != request.package_name
        || manifest.package_namespace != request.package_namespace
        || manifest.package_version != request.package_version
        || manifest.profile != request.profile
        || &manifest.producer_fingerprints != producers
        || &manifest.module_fingerprints != modules
        || !manifest.objects.contains(&manifest.artifact_digest)
    {
        return false;
    }
    let mut recorded = manifest
        .dependencies
        .iter()
        .map(|dep| (&dep.name, dep.artifact_digest, dep.interface_digest))
        .collect::<Vec<_>>();
    let mut requested = request
        .dependencies
        .iter()
        .map(|dep| (&dep.name, dep.artifact_digest, dep.interface_digest))
        .collect::<Vec<_>>();
    recorded.sort_unstable();
    requested.sort_unstable();
    recorded == requested
}

fn write_hasher_str(hasher: &mut ArtifactHasher, s: &str) {
    hasher.write_u64(s.len() as u64);
    hasher.write(s.as_bytes());
}

fn walk_source_files(root: &Path, current: &Path, files: &mut Vec<String>) -> Result<(), std::io::Error> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();

        if path.is_dir() {
            if name == ".telos" || name == "target" || name.starts_with('.') {
                continue;
            }
            walk_source_files(root, &path, files)?;
        } else if path.is_file()
            && matches!(
                classify_source_file_name(&name),
                SourceFileName::PackageRoot | SourceFileName::Main | SourceFileName::Module(_)
            )
        {
            let rel = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            files.push(rel);
        }
    }
    Ok(())
}

fn write_projection(dest: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    if fs::read(dest).is_ok_and(|existing| existing == bytes) {
        return Ok(());
    }
    if let Some(parent) = dest.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let parent = dest.parent().unwrap_or_else(|| Path::new("."));
    let temp = parent.join(format!(".tmp.projection.{}", std::process::id()));

    let mut file = OpenOptions::new().create(true).write(true).truncate(true).open(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);

    fs::rename(temp, dest)?;
    Ok(())
}
