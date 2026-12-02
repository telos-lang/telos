//! Disk-backed canonical Universe authority shared by every process.
//!
//! Building the canonical Universe program from embedded source (verify native
//! contracts, link, analyze, lower, run initializers) is the single most
//! expensive step of a full [`VM`](crate::vm::VM) bootstrap. The in-process
//! [`canonical_universe_program`](crate::modules::canonical_universe_program)
//! cache amortizes it only within one process, which a process-per-test runner
//! such as `cargo nextest` defeats.
//!
//! When [`UNIVERSE_ARTIFACT_ENV`] names a `universe.telosc` file, full VM
//! bootstrap and default-mode entry compilation load the Universe from that
//! file instead. The workspace's `.cargo/config.toml` points it at the
//! repository's committed `artifacts/universe.telosc`, so every test process
//! loads the same artifact from disk and none of them compiles Universe source.
//!
//! # Freshness
//!
//! A committed artifact is only reusable while it still describes the running
//! binary. Each process checks, once, that:
//!
//! - the container, every section, and the executable image validate under the
//!   running reader (schema/ABI drift fails here), and
//! - the artifact's recorded source digest equals the digest of the Universe
//!   source embedded in this binary ([`embedded_universe_source_digest`]).
//!
//! On a mismatch the artifact is rebuilt from source under an exclusive lock
//! file and atomically replaced, so concurrent test processes build it at most
//! once and the refreshed file shows up as a diff to commit. Setting
//! [`UNIVERSE_ARTIFACT_STRICT_ENV`] (as CI should) turns a stale or missing
//! artifact into a hard failure instead.
//!
//! Compiler changes that alter the artifact without touching Universe source
//! or the reader schema are not detectable from the header; the
//! `committed_universe_artifact_is_current` integration test rebuilds the
//! artifact from source and compares bytes to guard that case.

use crate::incremental::engine::{BuildError, BuildReport, BuildRequest, BuildStats, CompiledArtifact, Disposition, IncrementalBuilder, PriorBuild};
use crate::incremental::state::PackageStateDir;
use crate::modules::canonical_artifact::{LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc_from_bytes};
use crate::modules::package_documentation::{ArtifactPresentationPolicy, load_artifact_presentation};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::{ArtifactDigest, ArtifactHasher, DOMAIN_SOURCE};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::presentation::DocumentationRetentionV1;
use telos_modules::{ModuleComponent, ModuleId, ModulePath, UniverseSourceProvider};
use telos_producer_fingerprint::PRODUCER;

/// Environment variable naming the shared `universe.telosc` file.
///
/// Unset or empty means no disk authority: bootstrap and compilation use the
/// in-process source-built canonical program, exactly as before.
pub const UNIVERSE_ARTIFACT_ENV: &str = "TELOS_UNIVERSE_ARTIFACT";

/// Environment variable that forbids regenerating a stale or missing artifact.
///
/// Any non-empty value other than `0` makes freshness failures panic with a
/// regeneration hint instead of rebuilding the file.
pub const UNIVERSE_ARTIFACT_STRICT_ENV: &str = "TELOS_UNIVERSE_ARTIFACT_STRICT";

/// Environment variable naming the package-local `.telos` state directory for Universe.
pub const UNIVERSE_STATE_ENV: &str = "TELOS_UNIVERSE_STATE";

/// Returns the configured Universe `.telos` state directory.
///
/// Defaults to `packages/universe/.telos` when [`UNIVERSE_STATE_ENV`] is unset or empty.
pub fn configured_universe_state_path() -> PathBuf {
    std::env::var_os(UNIVERSE_STATE_ENV)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("packages/universe/.telos"))
}

/// Returns the configured Universe `.telos` state directory, if [`UNIVERSE_STATE_ENV`] is explicitly set.
pub fn configured_universe_state_dir() -> Option<PathBuf> {
    std::env::var_os(UNIVERSE_STATE_ENV).filter(|v| !v.is_empty()).map(PathBuf::from)
}

static CONFIGURED_UNIVERSE_ARTIFACT: OnceLock<Option<Arc<LoadedUniverseArtifact>>> = OnceLock::new();

/// Returns the process-shared disk Universe artifact, if one is configured.
///
/// The first call resolves [`UNIVERSE_ARTIFACT_ENV`], validates the file, and
/// regenerates it when stale (see the [module docs](self)). Later calls return
/// the same loaded artifact.
///
/// # Panics
///
/// Panics when the artifact is stale or unreadable and either strict mode is
/// enabled or regeneration itself fails. A configured-but-unusable authority is
/// never silently replaced by source bootstrap.
pub fn configured_universe_artifact() -> Option<&'static Arc<LoadedUniverseArtifact>> {
    CONFIGURED_UNIVERSE_ARTIFACT.get_or_init(resolve_configured_universe_artifact).as_ref()
}

/// Returns the configured artifact path, if [`UNIVERSE_ARTIFACT_ENV`] is set.
pub fn configured_universe_artifact_path() -> Option<PathBuf> {
    std::env::var_os(UNIVERSE_ARTIFACT_ENV).filter(|value| !value.is_empty()).map(PathBuf::from)
}

/// Digest of the canonical Universe source served by this binary's provider.
///
/// Matches the `source_digest` a source-built `universe.telosc` records in its
/// header: every Universe module with source text, in module-id order, hashed
/// as length-prefixed module id and source text under [`DOMAIN_SOURCE`].
pub fn universe_source_digest() -> ArtifactDigest {
    let provider = UniverseSourceProvider::new();
    let sources = provider
        .nodes()
        .iter()
        .filter_map(|node| {
            let path = ModulePath::from_components(
                node.path
                    .iter()
                    .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
                    .collect::<Vec<_>>(),
            );
            let module = ModuleId::universe(path);
            provider.source_text(&module).ok().map(|text| (module, text))
        })
        .collect::<BTreeMap<_, _>>();
    let mut hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
    for (module, source) in &sources {
        let module = module.to_string();
        hasher.write_u64(module.len() as u64);
        hasher.write(module.as_bytes());
        hasher.write_u64(source.len() as u64);
        hasher.write(source.as_bytes());
    }
    hasher.finalize()
}

/// Deprecated alias for [`universe_source_digest`].
#[deprecated(note = "use universe_source_digest instead")]
pub fn embedded_universe_source_digest() -> ArtifactDigest {
    universe_source_digest()
}

/// Builds the Universe artifact using the incremental engine.
///
/// When `force_cold` is false, runs `ensure` semantics (disposition `Unchanged` if fresh).
pub fn build_universe_artifact(state_dir: &Path, output: &Path, force_cold: bool, explain: bool) -> Result<BuildReport, BuildError> {
    let universe_root = telos_modules::builtin::universe_source_root();
    let request = BuildRequest {
        package_root: &universe_root,
        package_name: "universe".to_string(),
        package_namespace: Some("universe".to_string()),
        package_version: "0.1.0".to_string(),
        profile: "debug".to_string(),
        state_dir,
        projection: Some(output),
        dependencies: &[],
        force_cold,
        producer_override: None,
    };
    let builder = IncrementalBuilder::new();
    let report = builder.build_with_validated_incremental_compiler(
        &request,
        |req, _staging, prior| compile_universe_candidate(prior, &ValidationLimits::default(), req.producer_fingerprints().semantic.0),
        |manifest, bytes| {
            let loaded = load_universe_telosc_from_bytes(bytes, &ValidationLimits::default()).map_err(|error| error.to_string())?;
            if !loaded.has_portable_executable() || loaded.header().source_digest != manifest.source_digest {
                return Err("prior Universe lacks executable products or disagrees with its source manifest".into());
            }
            let presentation = load_artifact_presentation(bytes, ArtifactPresentationPolicy::Documentation, &ValidationLimits::default())
                .map_err(|error| error.to_string())?;
            if presentation
                .as_ref()
                .is_none_or(|section| section.retention != DocumentationRetentionV1::Public || section.records.is_empty())
            {
                return Err("prior Universe lacks retained public documentation".into());
            }
            Ok(())
        },
    )?;

    if explain {
        eprintln!("universe: {:?} (generation {})", report.disposition, report.generation);
    }

    Ok(report)
}

fn cold_universe_candidate(limits: &ValidationLimits, rejection: Option<String>, producer: [u8; 32]) -> Result<CompiledArtifact, String> {
    let (canonical, built_here) = crate::modules::canonical_universe::canonical_universe_program_with_build_status()
        .map_err(|error| format!("canonical Universe build failed: {error}"))?;
    let mut phase_timings = if built_here { canonical.phase_timings().clone() } else { Default::default() };
    let mut stats = BuildStats::default();
    if let Some(metrics) = canonical.source_build_metrics.filter(|_| built_here) {
        stats.queries_recomputed = metrics.queries_recomputed.clone();
        stats.queries_revalidated = metrics.queries_revalidated.clone();
        stats.provider_invocations = metrics.provider_invocations.clone();
        stats.provider_wall_time_ns = metrics.provider_wall_time_ns.clone();
        stats.time_before_reuse_ns = metrics.time_before_reuse_ns.clone();
        stats.invalidation_reasons = metrics.invalidation_reasons;
    }

    let t_encode = std::time::Instant::now();
    let built = build_full_universe_telosc(canonical, limits).map_err(|error| format!("Universe artifact build failed: {error}"))?;
    phase_timings.encode_ns = t_encode.elapsed().as_nanos() as u64;

    let t_val = std::time::Instant::now();
    load_universe_telosc_from_bytes(&built.bytes, limits).map_err(|error| format!("Universe candidate validation failed: {error}"))?;
    phase_timings.validate_ns = t_val.elapsed().as_nanos() as u64;

    Ok(CompiledArtifact {
        bytes: built.bytes,
        stats: BuildStats {
            executable_modules_rebuilt: canonical.program().linked.modules.len(),
            phase_timings,
            ..stats
        },
        warm_start_rejection: rejection,
        source_digest: None,
        incremental_graph: telos_semantic::canonical_image::canonical_universe_incremental_graph().map(|graph| graph.encode_with_producer(&producer)),
    })
}

fn compile_universe_candidate(prior: Option<&PriorBuild<'_>>, limits: &ValidationLimits, producer: [u8; 32]) -> Result<CompiledArtifact, String> {
    let Some(prior) = prior else {
        return cold_universe_candidate(limits, None, producer);
    };
    // Build state is never authority: use the full consumer reader before
    // exposing reconstructed products to either the semantic or lowering lane.
    let loaded = match load_universe_telosc_from_bytes(prior.bytes, limits) {
        Ok(loaded) if loaded.has_portable_executable() && loaded.header().source_digest == prior.manifest.source_digest => loaded,
        Ok(_) => {
            return cold_universe_candidate(
                limits,
                Some("prior artifact disagrees with its manifest or lacks executable products".into()),
                producer,
            );
        }
        Err(error) => return cold_universe_candidate(limits, Some(error.to_string()), producer),
    };
    let mut prior_sources = BTreeMap::new();
    for module in loaded.formal_image.modules().linked().modules.keys() {
        let Some(digest) = prior.manifest.module_fingerprints.get(&module.to_string()) else {
            return cold_universe_candidate(limits, Some(format!("prior manifest lacks source owner {module}")), producer);
        };
        prior_sources.insert(module.clone(), *digest);
    }

    if prior.disposition == Disposition::Reassembled {
        let view = TeloscContainerView::parse(prior.bytes, limits).map_err(|error| error.to_string())?;
        let mut container = TeloscContainerBuilder::new(view.header().clone());
        for section in view.directory() {
            let bytes = view.require_section(section.kind).map_err(|error| error.to_string())?;
            container.add_section(section.kind, section.schema_version, section.flags, bytes.to_vec());
        }
        return Ok(CompiledArtifact {
            bytes: container.build().map_err(|error| error.to_string())?,
            stats: BuildStats {
                executable_modules_reused: loaded.formal_image.modules().linked().modules.len(),
                queries_reused: query_kind_counts(loaded.formal_image.query_image().entries().map(|(key, _)| key)),
                ..BuildStats::default()
            },
            warm_start_rejection: None,
            incremental_graph: None,
            source_digest: None,
        });
    }

    let mut stats = BuildStats::default();
    let mut incremental_graph = None;
    let formal_image = if prior.disposition == Disposition::Relowered {
        stats.queries_reused = query_kind_counts(loaded.formal_image.query_image().entries().map(|(key, _)| key));
        loaded.formal_image.clone()
    } else {
        let provider = UniverseSourceProvider::new();
        let module_graph_changed = prior_sources.len() != provider.nodes().len() || prior_sources.keys().any(|module| provider.source_text(module).is_err());
        let generation = telos_semantic::PriorGeneration {
            image: loaded.formal_image.clone(),
            sources: prior_sources,
        };
        let mut session = match telos_semantic::SemanticWorkspaceSession::resume(generation, telos_semantic::identity::WorkspaceId::from_raw(1)) {
            Ok(session) => session.with_product_request(telos_semantic::request::SemanticProductRequest::canonical_compiler_image()),
            Err(error) => return cold_universe_candidate(limits, Some(error.to_string()), producer),
        };
        if let Some(previous) = prior.incremental_graph {
            session.db_mut().begin_incremental_revision(std::sync::Arc::new(previous.clone()));
        }
        let t_sem = std::time::Instant::now();
        let (image, freeze_ns) =
            telos_semantic::canonical_image::rebuild_universe_formal_image_with_freeze_timing(&provider, &mut session, module_graph_changed)
                .map_err(|error| format!("incremental Universe analysis failed: {error}"))?;
        let sem_ns = t_sem.elapsed().as_nanos() as u64;
        // Universe owners are builtin, so an empty project universe suffices.
        let graph = telos_semantic::incremental::capture_incremental_graph(session.db(), &telos_modules::project::ProjectUniverse::new(), producer);
        incremental_graph = Some(graph.encode());
        stats.phase_timings.semantic_ns = sem_ns.saturating_sub(freeze_ns);
        stats.phase_timings.freeze_ns = freeze_ns;

        let recomputed = session.db().revision_recomputed_keys().cloned().collect::<std::collections::BTreeSet<_>>();
        let revalidated = session.db().revision_revalidated_keys().cloned().collect::<std::collections::BTreeSet<_>>();
        let current = image
            .query_image()
            .entries()
            .map(|(key, _)| key.clone())
            .collect::<std::collections::BTreeSet<_>>();
        stats.queries_recomputed = query_kind_counts(recomputed.iter());
        stats.queries_revalidated = query_kind_counts(revalidated.iter());
        stats.queries_reused = query_kind_counts(
            loaded
                .formal_image
                .query_image()
                .entries()
                .map(|(key, _)| key)
                .filter(|key| current.contains(*key) && !recomputed.contains(*key) && !revalidated.contains(*key)),
        );
        stats.queries_retired = query_kind_counts(
            loaded
                .formal_image
                .query_image()
                .entries()
                .map(|(key, _)| key)
                .filter(|key| !current.contains(*key)),
        );

        stats.provider_invocations = session.db().metrics().provider_invocations();
        stats.provider_wall_time_ns = session.db().metrics().provider_wall_time_ns();
        stats.time_before_reuse_ns = session.db().metrics().time_before_reuse_ns();
        stats.invalidation_reasons = session.db().metrics().invalidation_reason_counts();
        image
    };
    let canonical = crate::modules::canonical_universe::build_canonical_universe_program_with_image(Some(formal_image))
        .map_err(|error| format!("Universe re-lowering failed: {error}"))?;
    stats.executable_modules_rebuilt = canonical.program().linked.modules.len();
    stats.phase_timings.parse_ns += canonical.phase_timings().parse_ns;
    stats.phase_timings.link_ns += canonical.phase_timings().link_ns;
    stats.phase_timings.lower_ns += canonical.phase_timings().lower_ns;

    let t_encode = std::time::Instant::now();
    let built = if prior.disposition == Disposition::Relowered {
        super::canonical_artifact::relower_full_universe_telosc(&canonical, prior.bytes, limits)
    } else {
        build_full_universe_telosc(&canonical, limits)
    }
    .map_err(|error| format!("Universe artifact build failed: {error}"))?;
    stats.phase_timings.encode_ns += t_encode.elapsed().as_nanos() as u64;

    let t_val = std::time::Instant::now();
    load_universe_telosc_from_bytes(&built.bytes, limits).map_err(|error| format!("Universe candidate validation failed: {error}"))?;
    stats.phase_timings.validate_ns += t_val.elapsed().as_nanos() as u64;

    Ok(CompiledArtifact {
        bytes: built.bytes,
        stats,
        source_digest: None,
        warm_start_rejection: None,
        incremental_graph,
    })
}

fn query_kind_counts<'a>(keys: impl IntoIterator<Item = &'a telos_semantic::db::QueryKey>) -> BTreeMap<telos_semantic::db::QueryKind, usize> {
    let mut counts = BTreeMap::new();
    for key in keys {
        *counts.entry(key.kind()).or_default() += 1;
    }
    counts
}

/// Ensures the Universe artifact is up to date at `output`, building only if stale.
pub fn ensure_universe_artifact(state_dir: &Path, output: &Path, explain: bool) -> Result<BuildReport, BuildError> {
    build_universe_artifact(state_dir, output, false, explain)
}

/// Rebuilds the canonical Universe artifact via the incremental engine and
/// atomically writes it to `path`, returning the written bytes.
///
/// # Errors
///
/// Returns a description of the failing canonical build, artifact build, or
/// write step.
pub fn regenerate_universe_artifact(path: &Path) -> Result<Vec<u8>, String> {
    let state_dir = configured_universe_state_path();
    let _report = build_universe_artifact(&state_dir, path, true, false).map_err(|error| format!("cannot regenerate Universe artifact: {error}"))?;
    std::fs::read(path).map_err(|error| format!("cannot read regenerated {}: {error}", path.display()))
}

fn strict_mode() -> bool {
    std::env::var_os(UNIVERSE_ARTIFACT_STRICT_ENV).is_some_and(|value| !value.is_empty() && value != "0")
}

fn regeneration_hint(path: &Path, state_dir: &Path) -> String {
    format!(
        "refresh it with `telos universe ensure --state {} --output {}` and commit the result",
        state_dir.display(),
        path.display()
    )
}

/// Loads `path` and reports why it cannot serve this binary, if it cannot.
///
/// In addition to container validation and whole-package source digest comparison,
/// when `state_dir` contains a current generation manifest for this artifact, checks
/// that compiler producer fingerprints match the running binary.
pub fn load_fresh(path: &Path, expected_source: ArtifactDigest, state_dir: Option<&Path>) -> Result<Arc<LoadedUniverseArtifact>, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let artifact = load_universe_telosc_from_bytes(&bytes, &ValidationLimits::default()).map_err(|error| format!("cannot load {}: {error}", path.display()))?;
    if !artifact.has_portable_executable() {
        return Err(format!("{} has no portable executable section", path.display()));
    }
    let recorded = artifact.header().source_digest;
    if recorded != expected_source {
        return Err(format!(
            "{} was built from different Universe source (artifact {recorded:?}, binary {expected_source:?})",
            path.display()
        ));
    }
    if let Some(state_path) = state_dir {
        if state_path.exists() {
            if let Ok(state) = PackageStateDir::open(state_path) {
                if let Some(current_id) = state.read_current("debug") {
                    if let Ok(manifest) = state.read_manifest(&current_id) {
                        if manifest.artifact_digest == ArtifactDigest::digest(&bytes) {
                            if manifest.producer_fingerprints != PRODUCER {
                                return Err(format!("compiler producer fingerprints changed for {} (rebuild required)", path.display()));
                            }
                        } else {
                            return Err(format!(
                                "{} digest does not match current state generation artifact in {}",
                                path.display(),
                                state_path.display()
                            ));
                        }
                    }
                }
            }
        }
    }
    Ok(artifact)
}

/// Checks whether `path` is fresh according to Universe sources and state directory.
///
/// In strict mode, returns a formatted error containing the `telos universe ensure` hint.
pub fn check_universe_artifact_freshness(path: &Path, state_dir: Option<&Path>, strict: bool) -> Result<Arc<LoadedUniverseArtifact>, String> {
    let expected_source = universe_source_digest();
    let state_path = state_dir.map(PathBuf::from).unwrap_or_else(configured_universe_state_path);
    match load_fresh(path, expected_source, Some(&state_path)) {
        Ok(artifact) => Ok(artifact),
        Err(stale) => {
            if strict {
                Err(format!(
                    "{UNIVERSE_ARTIFACT_ENV} artifact is not usable: {stale}; {} ({UNIVERSE_ARTIFACT_STRICT_ENV} forbids regenerating it here)",
                    regeneration_hint(path, &state_path),
                ))
            } else {
                Err(stale)
            }
        }
    }
}

fn resolve_configured_universe_artifact() -> Option<Arc<LoadedUniverseArtifact>> {
    let path = configured_universe_artifact_path()?;
    let state_dir = configured_universe_state_path();
    let expected_source = universe_source_digest();
    let stale = match load_fresh(&path, expected_source, Some(&state_dir)) {
        Ok(artifact) => return Some(artifact),
        Err(reason) => reason,
    };
    if strict_mode() {
        panic!(
            "{UNIVERSE_ARTIFACT_ENV} artifact is not usable: {stale}; {} ({UNIVERSE_ARTIFACT_STRICT_ENV} forbids regenerating it here)",
            regeneration_hint(&path, &state_dir)
        );
    }

    eprintln!("[telos] {stale}; refreshing {} via incremental engine", path.display());
    ensure_universe_artifact(&state_dir, &path, false).unwrap_or_else(|error| panic!("cannot refresh Universe artifact {}: {error}", path.display()));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("cannot read regenerated {}: {error}", path.display()));
    let artifact = load_universe_telosc_from_bytes(&bytes, &ValidationLimits::default())
        .unwrap_or_else(|error| panic!("regenerated {} does not load: {error}", path.display()));
    Some(artifact)
}

#[cfg(test)]
mod incremental_regressions {
    use super::*;
    use crate::incremental::{GenerationManifest, MANIFEST_SCHEMA_VERSION};
    use telos_compiler_artifact::section::SectionKind;

    #[test]
    fn s4_universe_warm_modes_match_cold() {
        let limits = ValidationLimits::default();
        let started = std::time::Instant::now();
        let cold = cold_universe_candidate(&limits, None, PRODUCER.semantic.0).expect("cold artifact");
        eprintln!("cold semantic/projection, encoding and validation: {:?}", started.elapsed());
        let canonical = crate::modules::canonical_universe_program().expect("cold Universe");
        let metrics = telos_semantic::canonical_image::canonical_universe_source_build_metrics().expect("captured source construction");
        assert!(
            metrics.queries_recomputed.values().sum::<usize>() > 0,
            "source analysis must capture recomputed query keys"
        );
        assert!(!metrics.provider_invocations.is_empty(), "source analysis must capture provider invocations");
        assert!(metrics.freeze_ns > 0);
        // Other tests can have initialized the process-shared image first.
        // In that case the candidate must not report historical work again.
        if cold.stats.phase_timings.freeze_ns > 0 {
            assert_eq!(cold.stats.queries_recomputed, metrics.queries_recomputed);
            assert_eq!(cold.stats.provider_invocations, metrics.provider_invocations);
            assert_eq!(cold.stats.phase_timings.freeze_ns, metrics.freeze_ns);
            assert!(cold.stats.phase_timings.semantic_ns > 0);
        } else {
            assert!(cold.stats.queries_recomputed.is_empty());
            assert!(cold.stats.provider_invocations.is_empty());
            assert_eq!(cold.stats.phase_timings.semantic_ns, 0);
        }
        assert!(cold.stats.queries_reused.is_empty());
        assert!(cold.stats.queries_retired.is_empty());
        if let Some(path) = std::env::var_os("TELOS_TEST_INCREMENTAL_TELOSC_OUTPUT") {
            std::fs::write(Path::new(&path), &cold.bytes).expect("save the freshly built and validated cold fixture for focused consumer tests");
        }
        let sources = canonical
            .compiler_image_view()
            .unwrap()
            .formal
            .sources()
            .iter()
            .map(|(module, unit)| (module.to_string(), ArtifactDigest::digest_domain(DOMAIN_SOURCE, unit.text.as_bytes())))
            .collect();
        let manifest = GenerationManifest {
            schema_version: MANIFEST_SCHEMA_VERSION,
            package_name: "universe".into(),
            package_namespace: Some("universe".into()),
            package_version: "0.1.0".into(),
            profile: "debug".into(),
            build_key: ArtifactDigest::ZERO,
            artifact_digest: ArtifactDigest::digest(&cold.bytes),
            source_digest: universe_source_digest(),
            module_fingerprints: sources,
            producer_fingerprints: PRODUCER,
            dependencies: Vec::new(),
            objects: Vec::new(),
            incremental_graph_digest: None,
        };
        let cold_view = TeloscContainerView::parse(&cold.bytes, &limits).unwrap();
        for disposition in [Disposition::Reassembled, Disposition::Relowered, Disposition::Incremental] {
            let started = std::time::Instant::now();
            let prior = PriorBuild {
                manifest: &manifest,
                bytes: &cold.bytes,
                disposition: disposition.clone(),
                incremental_graph: None,
            };
            let warmed = compile_universe_candidate(Some(&prior), &limits, PRODUCER.semantic.0).unwrap_or_else(|error| panic!("{disposition:?}: {error}"));
            eprintln!("{disposition:?}: {:?}", started.elapsed());
            assert!(warmed.warm_start_rejection.is_none(), "{disposition:?} must use the prior");
            let warm_view = TeloscContainerView::parse(&warmed.bytes, &limits).unwrap();
            for kind in [
                SectionKind::ModuleWorld,
                SectionKind::SemanticWorld,
                SectionKind::QueryImage,
                SectionKind::Metadata,
                SectionKind::Presentation,
                SectionKind::Executable,
            ] {
                let warm_section = warm_view.require_section(kind).unwrap();
                let cold_section = cold_view.require_section(kind).unwrap();
                if warm_section != cold_section {
                    let directory = tempfile::tempdir().unwrap().keep();
                    for (name, bytes) in [("cold", cold_section), ("warm", warm_section)] {
                        std::fs::write(directory.join(format!("{name}.bin")), bytes).unwrap();
                        let details = match kind {
                            SectionKind::SemanticWorld => format!(
                                "{:#?}",
                                telos_compiler_artifact::semantic::world::SemanticWorldV4::decode(bytes, &limits).unwrap()
                            ),
                            SectionKind::QueryImage => format!("{:#?}", telos_compiler_artifact::query::QueryImageV4::decode(bytes, &limits).unwrap()),
                            SectionKind::Metadata => format!("{:#?}", telos_compiler_artifact::metadata::MetadataSectionV1::decode(bytes, &limits).unwrap()),
                            SectionKind::Presentation => {
                                let mut budget = telos_type_meta::allocation::AllocationBudget::new(limits.max_total_allocation_bytes as usize);
                                format!(
                                    "{:#?}",
                                    telos_compiler_artifact::presentation::PresentationSectionV1::decode_with_allocation_budget(bytes, &limits, &mut budget)
                                        .unwrap()
                                )
                            }
                            SectionKind::Executable => {
                                let mut budget = telos_type_meta::allocation::AllocationBudget::new(limits.max_total_allocation_bytes as usize);
                                format!(
                                    "{:#?}",
                                    telos_compiler_artifact::executable::image::ExecutableImageV1::decode(
                                        bytes,
                                        &limits,
                                        &telos_compiler_artifact::executable::image::ExecutableImageLimitsV1::default(),
                                        &mut budget
                                    )
                                    .unwrap()
                                )
                            }
                            _ => String::new(),
                        };
                        std::fs::write(directory.join(format!("{name}.txt")), details).unwrap();
                    }
                    eprintln!("{kind:?} comparison details: {}", directory.display());
                }
                if warm_section != cold_section && disposition == Disposition::Incremental {
                    let repeated_cold = build_full_universe_telosc(crate::modules::canonical_universe_program().expect("repeat cold Universe"), &limits)
                        .expect("repeat cold artifact");
                    let repeated_view = TeloscContainerView::parse(&repeated_cold.bytes, &limits).unwrap();
                    let cold_builds_agree = repeated_cold.bytes == cold.bytes;
                    eprintln!(
                        "S4 mismatch classification: {}\nwhole artifact digest/length: warm={}/{} cold-A={}/{} cold-B={}/{}\nfirst differing warm/cold-A section byte: {:?}",
                        if cold_builds_agree {
                            "cold A and cold B agree; incremental product differs"
                        } else {
                            "cold A and cold B differ; publication or serialization is nondeterministic"
                        },
                        ArtifactDigest::digest(&warmed.bytes),
                        warmed.bytes.len(),
                        ArtifactDigest::digest(&cold.bytes),
                        cold.bytes.len(),
                        ArtifactDigest::digest(&repeated_cold.bytes),
                        repeated_cold.bytes.len(),
                        warm_section.iter().zip(cold_section).position(|(warm, cold)| warm != cold)
                    );
                    for compared_kind in [
                        SectionKind::ModuleWorld,
                        SectionKind::SemanticWorld,
                        SectionKind::QueryImage,
                        SectionKind::Metadata,
                        SectionKind::Presentation,
                        SectionKind::Executable,
                    ] {
                        eprintln!(
                            "S4 section {compared_kind:?}: warm={} cold-A={} cold-B={}",
                            ArtifactDigest::digest(warm_view.require_section(compared_kind).unwrap()),
                            ArtifactDigest::digest(cold_view.require_section(compared_kind).unwrap()),
                            ArtifactDigest::digest(repeated_view.require_section(compared_kind).unwrap()),
                        );
                    }
                }
                assert_eq!(
                    ArtifactDigest::digest(warm_view.require_section(kind).unwrap()),
                    ArtifactDigest::digest(cold_view.require_section(kind).unwrap()),
                    "{disposition:?} changed {kind:?}",
                );
            }
            assert_eq!(
                ArtifactDigest::digest(&warmed.bytes),
                manifest.artifact_digest,
                "{disposition:?} bytes differ from cold"
            );
            if disposition == Disposition::Incremental {
                assert!(warmed.stats.queries_revalidated.values().sum::<usize>() > 0, "seeded queries were reused");
                assert!(warmed.stats.phase_timings.freeze_ns > 0, "incremental publication must report freeze work");
            } else {
                assert!(warmed.stats.queries_recomputed.is_empty(), "{disposition:?} must not rerun semantics");
            }
            if disposition == Disposition::Reassembled {
                assert_eq!(warmed.stats.executable_modules_rebuilt, 0);
                assert!(warmed.stats.executable_modules_reused > 0);
            }
        }
    }
}
