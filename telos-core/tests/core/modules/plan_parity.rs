//! The resolved-plan build path is an authority refactor, not a second compiler.
//!
//! The same package, Universe, and dependency artifact are built twice: once
//! through the manifest-driven `build_full_package_telosc` and once through an
//! explicit `ResolvedBuildPlan`. The artifacts must be byte-identical. Failures
//! of the plan's named objects must fail closed rather than read source.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::compiler::attributes::CompileMode;
use telos_core::modules::build_full_package_telosc;
use telos_core::modules::canonical_artifact::{
    LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc, load_universe_telosc_from_bytes, write_full_universe_telosc,
};
use telos_core::modules::canonical_universe::canonical_universe_program;
use telos_core::toolchain::*;
use telos_modules::{ModuleComponent, ModulePath};

/// One Universe per test binary: building it dominates the runtime.
fn shared_universe(limits: &ValidationLimits) -> Arc<LoadedUniverseArtifact> {
    static UNIVERSE: std::sync::OnceLock<Arc<LoadedUniverseArtifact>> = std::sync::OnceLock::new();
    Arc::clone(UNIVERSE.get_or_init(|| {
        let scratch = tempfile::tempdir().expect("universe scratch directory");
        let universe = full_universe(limits, scratch.path());
        drop(scratch);
        universe
    }))
}

fn full_universe(limits: &ValidationLimits, scratch: &Path) -> Arc<LoadedUniverseArtifact> {
    let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| scratch.join("universe.telosc"));
    if path.is_file() {
        return load_universe_telosc(&path, limits).expect("load reusable full Universe artifact");
    }
    let program = canonical_universe_program().expect("canonical universe program");
    let built = build_full_universe_telosc(program, limits).expect("build full Universe artifact");
    write_full_universe_telosc(&path, &built).expect("write reusable full Universe artifact");
    load_universe_telosc_from_bytes(&built.bytes, limits).expect("load full Universe artifact")
}

fn package(root: &Path, name: &str, dependencies: &[&str], files: &[(&str, &str)]) -> PathBuf {
    let directory = root.join(name);
    std::fs::create_dir_all(directory.join("src")).expect("create package source root");
    let mut manifest = format!(
        "[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n\n[dependencies]\n"
    );
    for dependency in dependencies {
        manifest.push_str(&format!("{dependency} = {{ path = \"{}\" }}\n", root.join(dependency).display()));
    }
    std::fs::write(directory.join("Archon.toml"), manifest).expect("write package manifest");
    for (file, text) in files {
        std::fs::write(directory.join("src").join(file), text).expect("write package source");
    }
    directory
}

fn component(name: &str) -> ModuleComponent {
    ModuleComponent::from_identifier(name).expect("component")
}

struct Fixture {
    limits: ValidationLimits,
    universe: Arc<LoadedUniverseArtifact>,
    app_dir: PathBuf,
    keys_bytes: Vec<u8>,
    keys_path: PathBuf,
    _scratch: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let limits = ValidationLimits::default();
        let scratch = tempfile::tempdir().expect("scratch directory");
        let universe = shared_universe(&limits);
        let root = scratch.path().join("packages");
        let keys = package(
            &root,
            "keys",
            &[],
            &[
                (".telos", "expose .key\nexpose .main\n"),
                (
                    "key.telos",
                    "class Key {\n  mut _n: Int\n\n  \n  init Self.call(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int { _n }\n}\n\nexport Key\n",
                ),
                ("main.telos", "System.print(\"keys loaded\")\n"),
            ],
        );
        let app_dir = package(
            &root,
            "app",
            &["keys"],
            &[
                (".telos", "expose .main\n"),
                ("main.telos", "from keys.key import Key\n\nSystem.print(\"app \\(Key.call(3).value)\")\n"),
            ],
        );
        let keys_bytes = build_full_package_telosc(&keys, &universe, &[], &limits).expect("build keys").bytes;
        let keys_path = scratch.path().join("keys.telosc");
        std::fs::write(&keys_path, &keys_bytes).expect("write keys artifact");
        Self {
            limits,
            universe,
            app_dir,
            keys_bytes,
            keys_path,
            _scratch: scratch,
        }
    }

    fn keys_digest(&self) -> telos_compiler_artifact::digest::ArtifactDigest {
        TeloscContainerView::parse(&self.keys_bytes, &self.limits)
            .expect("parse keys")
            .header()
            .artifact_digest
    }

    fn plan(&self, keys_digest: telos_compiler_artifact::digest::ArtifactDigest, keys_path: PathBuf) -> ResolvedBuildPlan {
        let identity = |name: &str, origin: PackageOrigin| ResolvedPackageIdentity {
            name: name.into(),
            namespace: component(name),
            version: "0.1.0".into(),
            origin,
        };
        let root = PlanProjectId::new(0);
        ResolvedBuildPlan {
            toolchain: ResolvedToolchainAuthority {
                id: "test".into(),
                compatibility: "test-compat".into(),
            },
            universe: UniverseAuthority::Artifact(ResolvedUniverseArtifact {
                path: PathBuf::from("universe.telosc"),
                digest: self.universe.artifact_digest(),
                compatibility: "test-compat".into(),
            }),
            root,
            projects: vec![
                ResolvedProjectNode {
                    id: root,
                    package: identity("app", PackageOrigin::Workspace),
                    input: ProjectInputAuthority::Source(ResolvedSourceAuthority {
                        source_root: self.app_dir.join("src"),
                        entry: ModulePath::from_components(vec![component("main")]),
                    }),
                    dependencies: vec![ResolvedDependencyEdge {
                        alias: component("keys"),
                        target: PlanProjectId::new(1),
                        kind: DependencyKind::Normal,
                    }],
                },
                ResolvedProjectNode {
                    id: PlanProjectId::new(1),
                    package: identity(
                        "keys",
                        PackageOrigin::Registry {
                            registry: "local".into(),
                            source_digest: [1; 32],
                        },
                    ),
                    input: ProjectInputAuthority::Artifact(ResolvedArtifactAuthority {
                        path: keys_path,
                        digest: keys_digest,
                        authorized_name: "keys".into(),
                        authorized_version: "0.1.0".into(),
                    }),
                    dependencies: vec![],
                },
            ],
            request: BuildRequest {
                action: BuildAction::Build,
                target: SelectedTarget {
                    owner: root,
                    target: RequestedTarget::Library,
                    entry: Some(ModulePath::from_components(vec![component("main")])),
                },
            },
            configuration: ResolvedCompilationConfiguration {
                compile_mode: CompileMode::Debug,
            },
            outputs: OutputRequest::FreezePackageArtifact {
                artifact: PathBuf::from("app.telosc"),
            },
        }
    }
}

#[test]
fn compiler_only_library_product_parity_and_cache_isolation() {
    use telos_compiler_artifact::section::SectionKind;
    use telos_core::incremental::{Disposition, PackageStateDir};

    let fixture = Fixture::new();
    let full_path = fixture._scratch.path().join("full-library.telosc");
    let compiler_path = fixture._scratch.path().join("compiler-library.telosc");
    let state_path = fixture.app_dir.join(".telos");
    let state = PackageStateDir::open(&state_path).unwrap();
    let mut full = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    full.outputs = OutputRequest::FreezePackageArtifact { artifact: full_path.clone() };
    let mut compiler = full.clone();
    compiler.outputs = OutputRequest::FreezeCompilerPackageArtifact {
        artifact: compiler_path.clone(),
    };
    let full = ValidatedBuildPlan::new(full).unwrap();
    let compiler = ValidatedBuildPlan::new(compiler).unwrap();
    let options = telos_core::modules::PackageBuildOptions::default();

    let build =
        |plan: &ValidatedBuildPlan, cold| build_package_artifact_incremental(plan, &fixture.universe, &fixture.limits, &options, &state_path, cold).unwrap();
    #[cfg(feature = "perf-observability")]
    let measure = |name: &str, plan: &ValidatedBuildPlan| {
        use telos_observability::{ObservabilityLevel, PerfRecorder, PerfRunMetadata};
        let recorder = PerfRecorder::new(PerfRunMetadata::new(name, ObservabilityLevel::Detailed));
        let report = {
            let _guard = recorder.context().install_current_thread();
            build(plan, true)
        };
        let perf = recorder.report();
        use telos_observability::PerfPhase::*;
        for phase in [
            PackageGraphRealization,
            PackageDependencyAdmission,
            PackageCapture,
            PackageCompilerProjection,
            PackageVmCreate,
            PackagePrefixInstall,
            PackageExecutableCapture,
            PackageExecutableValidate,
            PackageExecutableAttach,
            PackagePublicationAdmission,
        ] {
            let spans = perf.spans.iter().filter(|span| span.phase == phase).collect::<Vec<_>>();
            let elapsed_ns = spans.iter().map(|span| span.duration_ns).sum::<u64>();
            println!("product={name} phase={phase:?} count={} elapsed_ms={:.3}", spans.len(), elapsed_ns as f64 / 1e6);
            let executable_only = matches!(
                phase,
                PackageVmCreate | PackagePrefixInstall | PackageExecutableCapture | PackageExecutableValidate | PackageExecutableAttach
            );
            assert_eq!(spans.len(), usize::from(name == "full" || !executable_only), "{name} {phase:?}");
        }
        println!("product={name} elapsed_ms={:.3}", perf.elapsed_ns as f64 / 1e6);
        report
    };

    #[cfg(feature = "perf-observability")]
    let full_report = measure("full", &full);
    #[cfg(not(feature = "perf-observability"))]
    let full_report = build(&full, true);
    let full_bytes = std::fs::read(&full_path).unwrap();
    let full_manifest = state.read_manifest(&full_report.generation).unwrap();

    #[cfg(feature = "perf-observability")]
    let compiler_report = measure("compiler", &compiler);
    #[cfg(not(feature = "perf-observability"))]
    let compiler_report = build(&compiler, true);
    let compiler_bytes = std::fs::read(&compiler_path).unwrap();
    let compiler_manifest = state.read_manifest(&compiler_report.generation).unwrap();
    assert_ne!(full_manifest.profile, compiler_manifest.profile);
    assert_ne!(full_report.generation, compiler_report.generation);
    assert_ne!(full_report.artifact_digest, compiler_report.artifact_digest);
    assert!(full_report.stats.executable_modules_rebuilt > 0);
    assert_eq!(compiler_report.stats.executable_modules_rebuilt, 0);
    assert_eq!(compiler_report.stats.executable_modules_reused, 0);

    let full_view = TeloscContainerView::parse(&full_bytes, &fixture.limits).unwrap();
    let compiler_view = TeloscContainerView::parse(&compiler_bytes, &fixture.limits).unwrap();
    assert!(full_view.get_section(SectionKind::Executable).is_some());
    assert!(compiler_view.get_section(SectionKind::Executable).is_none());
    for section in compiler_view.directory() {
        assert_eq!(
            compiler_view.get_section(section.kind),
            full_view.get_section(section.kind),
            "{:?}",
            section.kind
        );
    }
    assert_eq!(compiler_view.header().interface_digest, full_view.header().interface_digest);
    assert_eq!(compiler_view.header().semantic_digest, full_view.header().semantic_digest);
    assert_eq!(compiler_view.header().query_digest, full_view.header().query_digest);
    assert_eq!(compiler_view.header().metadata_digest, full_view.header().metadata_digest);
    let deps = std::slice::from_ref(&fixture.keys_bytes);
    let loaded = telos_core::modules::load_package_telosc_from_bytes(&compiler_bytes, &fixture.universe, deps, &fixture.limits).unwrap();
    let loaded_full = telos_core::modules::load_package_telosc_from_bytes(&full_bytes, &fixture.universe, deps, &fixture.limits).unwrap();
    assert!(!loaded.is_executable());
    assert!(loaded_full.is_executable());
    assert_eq!(loaded.identity, loaded_full.identity);
    assert_eq!(
        loaded.modules().into_iter().collect::<std::collections::BTreeSet<_>>(),
        loaded_full.modules().into_iter().collect::<std::collections::BTreeSet<_>>()
    );
    assert_eq!(std::fs::read(&full_path).unwrap(), full_bytes);
    assert_eq!(state.read_current(&full_manifest.profile), Some(full_report.generation));

    let unchanged = build(&compiler, false);
    assert_eq!(unchanged.disposition, Disposition::Unchanged);
    assert_eq!(unchanged.generation, compiler_report.generation);
    assert_eq!(unchanged.stats.executable_modules_rebuilt, 0);
    assert_eq!(unchanged.stats.executable_modules_reused, 0);
    let runnable = build(&full, false);
    assert_eq!(runnable.disposition, Disposition::Unchanged);
    assert_eq!(runnable.generation, full_report.generation);
    assert_eq!(std::fs::read(&full_path).unwrap(), full_bytes);
    println!("full_bytes={} compiler_bytes={}", full_bytes.len(), compiler_bytes.len());
}

#[test]
fn package_state_fingerprints_realized_source_entry() {
    use telos_core::incremental::Disposition;
    let fixture = Fixture::new();
    std::fs::write(fixture.app_dir.join("src/.telos"), "expose .main\nexpose .other\n").unwrap();
    std::fs::write(fixture.app_dir.join("src/other.telos"), "System.print(\"other entry\")\n").unwrap();
    let destination = fixture._scratch.path().join("entry-app.telosc");
    let state = fixture.app_dir.join(".telos");
    let mut plan = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    plan.request.target.target = RequestedTarget::Package;
    plan.request.target.entry = None;
    plan.outputs = OutputRequest::FreezePackageArtifact { artifact: destination.clone() };
    let options = telos_core::modules::PackageBuildOptions::default();
    let first = ValidatedBuildPlan::new(plan.clone()).unwrap();
    let first = build_package_artifact_incremental(&first, &fixture.universe, &fixture.limits, &options, &state, false).unwrap();
    let ProjectInputAuthority::Source(source) = &mut plan.projects[0].input else {
        panic!("source root")
    };
    source.entry = ModulePath::from_components(vec![component("other")]);
    let second = ValidatedBuildPlan::new(plan).unwrap();
    let second = build_package_artifact_incremental(&second, &fixture.universe, &fixture.limits, &options, &state, false).unwrap();
    assert_ne!(
        second.disposition,
        Disposition::Unchanged,
        "the realized entry is a compilation input even for package-wide requests"
    );
    assert_ne!(second.generation, first.generation);
    assert!(second.stats.executable_modules_rebuilt > 0);
}

#[test]
fn package_container_change_reuses_validated_products() {
    use telos_compiler_artifact::ArtifactDigest;
    use telos_core::incremental::{Disposition, PackageStateDir};

    let fixture = Fixture::new();
    let destination = fixture._scratch.path().join("incremental-app.telosc");
    let state_path = fixture.app_dir.join(".telos");
    let mut plan = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    plan.outputs = OutputRequest::FreezePackageArtifact { artifact: destination.clone() };
    let plan = ValidatedBuildPlan::new(plan).unwrap();
    let options = telos_core::modules::PackageBuildOptions::default();
    let initial = build_package_artifact_incremental(&plan, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert!(matches!(initial.disposition, Disposition::Cold(_)));
    assert!(initial.stats.executable_modules_rebuilt > 0);
    let cold = std::fs::read(&destination).unwrap();
    let modified = std::fs::metadata(&destination).unwrap().modified().unwrap();

    // Model a prior producer differing only in its container implementation.
    let state = PackageStateDir::open(&state_path).unwrap();
    let mut manifest = state.read_manifest(&initial.generation).unwrap();
    manifest.producer_fingerprints.container = ArtifactDigest([0x57; 32]);
    state.write_manifest(&manifest).unwrap();
    let reassembled = build_package_artifact_incremental(&plan, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert_eq!(reassembled.disposition, Disposition::Reassembled);
    assert_eq!(reassembled.stats.executable_modules_rebuilt, 0);
    assert_eq!(reassembled.stats.executable_modules_reused, initial.stats.executable_modules_rebuilt);
    assert_eq!(std::fs::read(&destination).unwrap(), cold);
    assert_eq!(
        std::fs::metadata(&destination).unwrap().modified().unwrap(),
        modified,
        "identical reassembled bytes preserve the output file"
    );
    let unchanged = build_package_artifact_incremental(&plan, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert_eq!(unchanged.disposition, Disposition::Unchanged);

    // A valid compiler-only container is still not the requested executable.
    // Even self-consistent disposable state must not make it a cache hit.
    let view = TeloscContainerView::parse(&cold, &fixture.limits).unwrap();
    let mut header = view.header().clone();
    header.capabilities &= !telos_compiler_artifact::header::TeloscCapabilities::PORTABLE_EXECUTABLE;
    header.section_count -= 1;
    let mut container = telos_compiler_artifact::container::TeloscContainerBuilder::new(header);
    for section in view
        .directory()
        .iter()
        .filter(|section| section.kind != telos_compiler_artifact::section::SectionKind::Executable)
    {
        container.add_section(
            section.kind,
            section.schema_version,
            section.flags,
            view.require_section(section.kind).unwrap().to_vec(),
        );
    }
    let compiler_only = container.build().unwrap();
    let loaded =
        telos_core::modules::load_package_telosc_from_bytes(&compiler_only, &fixture.universe, std::slice::from_ref(&fixture.keys_bytes), &fixture.limits)
            .unwrap();
    assert!(!loaded.is_executable());
    let mut manifest = state.read_manifest(&unchanged.generation).unwrap();
    manifest.artifact_digest = ArtifactDigest::digest(&compiler_only);
    state.publish_object(&manifest.artifact_digest, &compiler_only).unwrap();
    state.write_manifest(&manifest).unwrap();
    telos_core::incremental::set_failpoint(Some(telos_core::incremental::FailPoint::BeforeBuild));
    let failed = build_package_artifact_incremental(&plan, &fixture.universe, &fixture.limits, &options, &state_path, false);
    assert!(matches!(
        failed,
        Err(PlanExecutionError::Incremental(telos_core::incremental::BuildError::InjectedCrash(_)))
    ));
    assert_eq!(std::fs::read(&destination).unwrap(), cold, "cache rejection must precede output projection");
    let repaired = build_package_artifact_incremental(&plan, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert!(matches!(repaired.disposition, Disposition::Cold(_)));
    assert_eq!(std::fs::read(&destination).unwrap(), cold);
}

#[test]
fn plan_and_manifest_paths_produce_byte_identical_artifacts() {
    let fixture = Fixture::new();
    let legacy = build_full_package_telosc(&fixture.app_dir, &fixture.universe, std::slice::from_ref(&fixture.keys_bytes), &fixture.limits)
        .expect("manifest-driven build")
        .bytes;

    let plan = ValidatedBuildPlan::new(fixture.plan(fixture.keys_digest(), fixture.keys_path.clone())).expect("valid plan");
    let planned = freeze_package_artifact(&plan, &fixture.universe, &fixture.limits)
        .expect("plan-driven build")
        .bytes;
    assert_eq!(legacy, planned, "the plan path must not change the artifact");

    // Without any Archon.toml the plan path still builds: it never reads one.
    std::fs::remove_file(fixture.app_dir.join("Archon.toml")).expect("remove app manifest");
    let manifestless = freeze_package_artifact(&plan, &fixture.universe, &fixture.limits)
        .expect("build without a manifest")
        .bytes;
    assert_eq!(legacy, manifestless);
}

#[test]
fn corrupt_or_foreign_artifact_authority_fails_without_source_fallback() {
    let fixture = Fixture::new();

    let wrong_digest = ValidatedBuildPlan::new(fixture.plan(telos_compiler_artifact::digest::ArtifactDigest([5; 32]), fixture.keys_path.clone()))
        .expect("structurally valid plan");
    let error = freeze_package_artifact(&wrong_digest, &fixture.universe, &fixture.limits).expect_err("digest mismatch must fail");
    assert!(matches!(error, PlanExecutionError::ArtifactDigestMismatch { .. }), "{error}");

    let mut corrupt = fixture.keys_bytes.clone();
    let middle = corrupt.len() / 2;
    corrupt[middle] ^= 0xff;
    let corrupt_path = fixture.keys_path.with_file_name("keys-corrupt.telosc");
    std::fs::write(&corrupt_path, corrupt).expect("write corrupt artifact");
    let corrupt_plan = ValidatedBuildPlan::new(fixture.plan(fixture.keys_digest(), corrupt_path)).expect("structurally valid plan");
    let error = freeze_package_artifact(&corrupt_plan, &fixture.universe, &fixture.limits).expect_err("corrupt artifact must fail");
    assert!(
        matches!(error, PlanExecutionError::Build(_)),
        "corrupt bytes must fail validation, not fall back to source: {error}"
    );

    let missing =
        ValidatedBuildPlan::new(fixture.plan(fixture.keys_digest(), fixture.keys_path.with_file_name("absent.telosc"))).expect("structurally valid plan");
    let error = freeze_package_artifact(&missing, &fixture.universe, &fixture.limits).expect_err("missing artifact must fail");
    assert!(matches!(error, PlanExecutionError::ArtifactRead { .. }), "{error}");
}

#[test]
#[ignore = "qualification requires the pinned Universe artifact"]
fn qualified_universe_has_verified_intrinsic_authority() {
    let universe = shared_universe(&ValidationLimits::default());
    assert!(telos_semantic::RuntimeIntrinsicRegistry::verified_artifact_authority(&universe.formal_image).is_some());
}

#[test]
fn shared_universe_fingerprints_charge_the_original_copy_budget() {
    use telos_semantic::canonical_image::CanonicalDependencyFingerprints;
    use telos_type_meta::allocation::AllocationBudget;

    let universe = shared_universe(&ValidationLimits::default());
    let image = &universe.formal_image;
    let reference = image.dependency_fingerprints();
    let mut budget = AllocationBudget::new(usize::MAX);
    let expected = reference.clone_with_allocation_budget(&mut budget).unwrap();
    let charge = budget.requested();
    assert!(charge > 0);
    for _ in 0..2 {
        let mut exact = AllocationBudget::new(charge);
        let actual = image.share_dependency_fingerprints(&mut exact).unwrap();
        assert_eq!(exact.remaining(), 0);
        assert!(actual.iter().eq(expected.iter()));
    }
    let mut exact = AllocationBudget::new(charge);
    let shared = image.share_dependency_fingerprints(&mut exact).unwrap();
    let (CanonicalDependencyFingerprints::Frozen(a), CanonicalDependencyFingerprints::Frozen(b)) = (reference, shared) else {
        panic!("artifact evidence must be frozen");
    };
    assert!(Arc::ptr_eq(a, &b));
    let mut cold = AllocationBudget::new(charge - 1);
    let mut warm = cold.clone();
    let expected = reference.clone_with_allocation_budget(&mut cold).unwrap_err();
    let actual = image.share_dependency_fingerprints(&mut warm).unwrap_err();
    assert_eq!(expected.to_string(), actual.to_string());
    assert_eq!(warm.requested(), cold.requested());
    eprintln!("fingerprint copy charge={charge} rows={}", reference.iter().count());
}

#[test]
fn authenticated_transport_is_local_to_one_admission_and_limit_policy() {
    use telos_core::modules::package_executable::load_package_telosc;

    let fixture = Fixture::new();
    let transaction = telos_core::toolchain::ArtifactDecodeTransaction::default();
    let _guard = transaction.enter();
    let load = |limits: &ValidationLimits| load_package_telosc(&fixture.keys_path, &fixture.universe, &[], limits);
    let admitted = load(&fixture.limits).expect("first valid admission");
    assert!(admitted.is_executable());
    let modules = admitted.modules();

    let mut wrong_version = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    wrong_version.request.action = BuildAction::Check;
    wrong_version.outputs = OutputRequest::CheckOnly;
    wrong_version.projects[1].package.version = "0.2.0".into();
    let ProjectInputAuthority::Artifact(claim) = &mut wrong_version.projects[1].input else {
        unreachable!();
    };
    claim.authorized_version = "0.2.0".into();
    let foreign = ValidatedBuildPlan::new(wrong_version).expect("consistent claim for a different package version");
    let wrong_claim = || {
        check_package(&foreign, &fixture.universe, &fixture.limits)
            .expect_err("a portable hit cannot authorize a different version")
            .to_string()
    };
    let cached_error = wrong_claim();
    drop(_guard);
    assert_eq!(cached_error, wrong_claim());
    let _guard = transaction.enter();

    let repeated = load(&fixture.limits).expect("shared portable decode still composes against the receiving graph");
    assert_eq!(repeated.modules(), modules);
    assert_eq!(repeated.project, admitted.project);
    std::fs::write(&fixture.keys_path, &fixture.keys_bytes[..fixture.keys_bytes.len() - 1]).unwrap();
    assert!(load(&fixture.limits).is_err(), "a truncated file cannot reuse the cached wire");

    // The same path after mutation is a new admission, not a reusable receipt.
    let mut corrupt = fixture.keys_bytes.clone();
    let middle = corrupt.len() / 2;
    corrupt[middle] ^= 0xff;
    std::fs::write(&fixture.keys_path, corrupt).expect("replace fixture artifact with corrupt bytes");
    assert!(load(&fixture.limits).is_err());
    std::fs::write(&fixture.keys_path, &fixture.keys_bytes).expect("restore fixture artifact");

    let smaller = ValidationLimits {
        max_artifact_bytes: fixture.keys_bytes.len() as u64 - 1,
        ..fixture.limits
    };
    assert!(load(&smaller).is_err(), "prior admission cannot authorize a lower size limit");
    let allocation_limited = ValidationLimits {
        max_total_allocation_bytes: 1,
        ..fixture.limits
    };
    assert!(load(&allocation_limited).is_err(), "prior admission cannot authorize a lower allocation limit");

    let restored = load(&fixture.limits).expect("valid bytes still admit after failure");
    assert_eq!(restored.modules(), modules);
    assert_eq!(restored.project, admitted.project);
    assert!(restored.is_executable());
}

#[test]
fn plan_naming_a_different_universe_is_rejected() {
    let fixture = Fixture::new();
    let mut plan = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    if let UniverseAuthority::Artifact(universe) = &mut plan.universe {
        universe.digest = telos_compiler_artifact::digest::ArtifactDigest([8; 32]);
    }
    let plan = ValidatedBuildPlan::new(plan).expect("structurally valid plan");
    let error = freeze_package_artifact(&plan, &fixture.universe, &fixture.limits).expect_err("universe mismatch must fail");
    assert!(matches!(error, PlanExecutionError::UniverseDigestMismatch), "{error}");
}

#[test]
fn retained_package_check_revalidates_bytes_and_recovers_after_failure() {
    let fixture = Fixture::new();
    let mut request = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    request.request.action = BuildAction::Check;
    request.outputs = OutputRequest::CheckOnly;
    let plan = ValidatedBuildPlan::new(request).unwrap();
    let mut owner = RetainedPackageCheck::new(&fixture.universe, fixture.limits);
    let main = fixture.app_dir.join("src/main.telos");
    let original = std::fs::read_to_string(&main).unwrap();
    let edited = original.replace("Key.call(3)", "Key.call(4)");
    assert_ne!(original, edited);
    let check = |owner: &mut RetainedPackageCheck<'_>| {
        let fresh = check_package(&plan, &fixture.universe, &fixture.limits);
        #[cfg(feature = "perf-observability")]
        let recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
            "retained-check",
            telos_observability::ObservabilityLevel::Detailed,
        ));
        let start = std::time::Instant::now();
        let retained = {
            #[cfg(feature = "perf-observability")]
            let _guard = recorder.context().install_current_thread();
            owner.check(&plan)
        };
        let elapsed = start.elapsed();
        assert_eq!(fresh.as_ref().err().map(ToString::to_string), retained.as_ref().err().map(ToString::to_string));
        #[cfg(feature = "perf-observability")]
        if let Ok(disposition) = &retained {
            use telos_observability::PerfPhase::*;
            let report = recorder.report();
            let count = |phase| report.spans.iter().filter(|s| s.phase == phase).count();
            eprintln!(
                "{disposition:?}: {elapsed:?}, admissions={}, decodes={}, generations={}, updates={}, providers={}",
                count(ArtifactAdmissionSet),
                count(ArtifactAdmissionDecode),
                count(ArtifactAdmissionSemanticGeneration),
                count(SemanticUpdate),
                count(CallableBodyChecker),
            );
            if matches!(disposition, CheckDisposition::Exact | CheckDisposition::Updated) {
                for phase in [
                    ArtifactAdmissionSet,
                    ArtifactAdmissionDecode,
                    ArtifactAdmissionSemanticGeneration,
                    PackageExecutableValidate,
                    UniverseArtifactExecutableValidate,
                    UniverseArtifactSemanticImport,
                ] {
                    assert_eq!(count(phase), 0, "retained request repeated {phase:?}");
                }
            }
            if *disposition == CheckDisposition::Exact {
                assert_eq!(count(SemanticUpdate), 0);
                assert_eq!(count(CallableBodyChecker), 0);
            }
        }
        #[cfg(not(feature = "perf-observability"))]
        eprintln!("retained check took {elapsed:?}");
        retained
    };
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Initialized);
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Exact);
    std::fs::write(&main, &edited).unwrap();
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Updated);
    // Changing the source inventory requires discovery even with an identical plan.
    let entry = fixture.app_dir.join("src/.telos");
    let helper = fixture.app_dir.join("src/helper.telos");
    std::fs::write(&entry, "expose .main\nexpose .helper\n").unwrap();
    std::fs::write(&helper, "export value\nlet value = 1\n").unwrap();
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Initialized);
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Exact);
    std::fs::write(&helper, "export value\nlet value = 2\n").unwrap();
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Updated);
    std::fs::remove_file(&helper).unwrap();
    std::fs::write(&entry, "expose .main\n").unwrap();
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Initialized);
    std::fs::write(&main, "from keys.key import Key\nlet broken: Int = \"wrong\"\n").unwrap();
    assert!(check(&mut owner).is_err());
    std::fs::write(&main, &edited).unwrap();
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Exact);
    std::fs::write(&main, &original).unwrap();
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Initialized);
    std::fs::write(&fixture.keys_path, &fixture.keys_bytes[..64]).unwrap();
    assert!(check(&mut owner).is_err());
    std::fs::write(&fixture.keys_path, &fixture.keys_bytes).unwrap();
    assert_eq!(check(&mut owner).unwrap(), CheckDisposition::Exact);
    assert!(!fixture.app_dir.join(".telos").exists());
}

#[cfg(feature = "perf-observability")]
#[test]
fn retained_body_edit_checks_only_the_changed_provider() {
    use telos_observability::{ObservabilityLevel, PerfPhase, PerfRecorder, PerfRunMetadata};

    let fixture = Fixture::new();
    let mut request = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    request.request.action = BuildAction::Check;
    request.outputs = OutputRequest::CheckOnly;
    let plan = ValidatedBuildPlan::new(request).unwrap();
    let mut owner = RetainedPackageCheck::new(&fixture.universe, fixture.limits);
    let src = fixture.app_dir.join("src");
    std::fs::write(src.join(".telos"), "expose .main\nexpose .sibling\n").unwrap();
    std::fs::write(src.join("sibling.telos"), "class Sibling { untouched() -> Int { 2 } }\nexport Sibling\n").unwrap();
    for (value, expected) in [
        (1, CheckDisposition::Initialized),
        (1, CheckDisposition::Exact),
        (3, CheckDisposition::Updated),
        (1, CheckDisposition::Updated),
    ] {
        std::fs::write(src.join("main.telos"), format!("class Main {{ edited() -> Int {{ {value} }} }}\nexport Main\n")).unwrap();
        check_package(&plan, &fixture.universe, &fixture.limits).expect("cold check");
        let recorder = PerfRecorder::new(PerfRunMetadata::new("independent-sibling", ObservabilityLevel::Detailed));
        let actual = {
            let _guard = recorder.context().install_current_thread();
            owner.check(&plan).unwrap()
        };
        assert_eq!(actual, expected);
        let report = recorder.report();
        let by_id = report.spans.iter().map(|span| (span.id, span)).collect::<std::collections::BTreeMap<_, _>>();
        let mut providers = Vec::new();
        for check in report.spans.iter().filter(|span| span.phase == PerfPhase::CallableBodyChecker) {
            let mut parent = check;
            while parent.phase != PerfPhase::CallableBodyRequest {
                parent = by_id[&parent.parent_id.expect("checker has an owning request")];
            }
            providers.push(&parent.tags["callable_key"]);
        }
        eprintln!("{actual:?} value={value} providers={providers:?}");
        let edited = providers.iter().filter(|key| key.contains("edited")).count();
        let sibling = providers.iter().filter(|key| key.contains("untouched")).count();
        assert_eq!(edited > 0, actual != CheckDisposition::Exact);
        assert_eq!(sibling > 0, actual == CheckDisposition::Initialized);
        if actual == CheckDisposition::Exact {
            assert!(providers.is_empty());
        }
    }
}

#[test]
fn package_incremental_reconstruction_matches_cold_across_edits() {
    use telos_core::incremental::{ColdCause, Disposition};

    let fixture = Fixture::new();
    std::fs::write(fixture.app_dir.join("src/.telos"), "expose .main\nexpose .helper\n").unwrap();
    std::fs::write(
        fixture.app_dir.join("src/helper.telos"),
        "class Helper {\n  Self.value -> Int { 40 }\n}\nexport Helper\n",
    )
    .unwrap();
    std::fs::write(
        fixture.app_dir.join("src/main.telos"),
        "import app.helper\nlet answer = helper.Helper.value.toString()\nSystem.print(answer)\n",
    )
    .unwrap();

    let destination = fixture._scratch.path().join("inc-app.telosc");
    let cold_destination = fixture._scratch.path().join("cold-app.telosc");
    let state_path = fixture.app_dir.join(".telos");
    let cold_state_path = fixture._scratch.path().join("cold-state");
    let mut plan = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    plan.outputs = OutputRequest::FreezePackageArtifact { artifact: destination.clone() };
    let validated = ValidatedBuildPlan::new(plan.clone()).unwrap();
    let options = telos_core::modules::PackageBuildOptions::default();

    // 1. Initial cold build.
    let initial = build_package_artifact_incremental(&validated, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert!(matches!(initial.disposition, Disposition::Cold(_)));
    let initial_bytes = std::fs::read(&destination).unwrap();

    // Check-only capture may acquire the prior typed generation, but must not
    // bless changed source or replace the full-build generation.
    check_package_with_state(&validated, &fixture.universe, &fixture.limits, &state_path).unwrap();
    let main_path = fixture.app_dir.join("src/main.telos");
    let original_main = std::fs::read(&main_path).unwrap();
    std::fs::write(&main_path, "import app.helper\nlet answer: Int = \"not an int\"\nSystem.print(answer)\n").unwrap();
    assert!(check_package(&validated, &fixture.universe, &fixture.limits).is_err());
    assert!(check_package_with_state(&validated, &fixture.universe, &fixture.limits, &state_path).is_err());
    assert!(check_package_with_state_and_prior_reuse(&validated, &fixture.universe, &fixture.limits, &state_path).is_err());
    std::fs::write(&main_path, &original_main).unwrap();
    assert_eq!(std::fs::read(&destination).unwrap(), initial_bytes);
    check_package_with_state(&validated, &fixture.universe, &fixture.limits, &state_path).unwrap();

    // 2. No-op rebuild.
    let noop = build_package_artifact_incremental(&validated, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert_eq!(noop.disposition, Disposition::Unchanged);
    assert_eq!(std::fs::read(&destination).unwrap(), initial_bytes);

    // 3. Body edit in main.telos (helper.telos unchanged -> queries reused).
    std::fs::write(
        fixture.app_dir.join("src/main.telos"),
        "import app.helper\nlet answer = helper.Helper.value.toString() + \"!\"\nSystem.print(answer)\n",
    )
    .unwrap();
    check_package(&validated, &fixture.universe, &fixture.limits).unwrap();
    check_package_with_state(&validated, &fixture.universe, &fixture.limits, &state_path).unwrap();
    #[cfg(feature = "perf-observability")]
    let prior_check_recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
        "changed-source-prefix-reuse",
        telos_observability::ObservabilityLevel::Detailed,
    ));
    #[cfg(feature = "perf-observability")]
    let prior_check_context = prior_check_recorder.context().install_current_thread();
    check_package_with_state_and_prior_reuse(&validated, &fixture.universe, &fixture.limits, &state_path).unwrap();
    #[cfg(feature = "perf-observability")]
    {
        drop(prior_check_context);
        let report = prior_check_recorder.report();
        let admissions = report
            .spans
            .iter()
            .filter(|span| span.phase == telos_observability::PerfPhase::ArtifactAdmissionSet)
            .collect::<Vec<_>>();
        eprintln!(
            "changed-source check: {} admission sets, tags={:?}",
            admissions.len(),
            admissions.iter().map(|span| &span.tags).collect::<Vec<_>>()
        );
        assert_eq!(admissions.len(), 1, "exact admitted prior dependency prefix should not be admitted twice");
        assert_eq!(
            admissions[0].tags.get("artifact_count").map(String::as_str),
            Some("2"),
            "prior root and dependency must both be admitted"
        );
        assert!(
            report.spans.iter().any(|span| span.phase == telos_observability::PerfPhase::PackageCapture),
            "changed source must execute semantic capture"
        );
    }
    assert_eq!(std::fs::read(&destination).unwrap(), initial_bytes, "check must not publish a new executable");
    let body_inc = build_package_artifact_incremental(&validated, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert_eq!(
        body_inc.disposition,
        Disposition::Incremental,
        "expected incremental disposition, got {:?}",
        body_inc.disposition
    );
    assert!(
        !body_inc.stats.queries_revalidated.is_empty() || !body_inc.stats.queries_reused.is_empty(),
        "expected reused or revalidated queries on body edit, got recomputed={:?} revalidated={:?} reused={:?}",
        body_inc.stats.queries_recomputed,
        body_inc.stats.queries_revalidated,
        body_inc.stats.queries_reused
    );
    let body_inc_bytes = std::fs::read(&destination).unwrap();
    let mut cold_plan = plan.clone();
    cold_plan.outputs = OutputRequest::FreezePackageArtifact {
        artifact: cold_destination.clone(),
    };
    let cold_validated = ValidatedBuildPlan::new(cold_plan.clone()).unwrap();
    build_package_artifact_incremental(&cold_validated, &fixture.universe, &fixture.limits, &options, &cold_state_path, true).unwrap();
    assert_eq!(body_inc_bytes, std::fs::read(&cold_destination).unwrap(), "body edit incremental != cold");

    // 4. Signature edit in helper.telos.
    std::fs::write(
        fixture.app_dir.join("src/helper.telos"),
        "class Helper {\n  Self.value -> Bool { true }\n}\nexport Helper\n",
    )
    .unwrap();
    let sig_inc = build_package_artifact_incremental(&validated, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert_eq!(sig_inc.disposition, Disposition::Incremental);
    let sig_inc_bytes = std::fs::read(&destination).unwrap();
    build_package_artifact_incremental(&cold_validated, &fixture.universe, &fixture.limits, &options, &cold_state_path, true).unwrap();
    assert_eq!(sig_inc_bytes, std::fs::read(&cold_destination).unwrap(), "signature edit incremental != cold");

    // 5. Add module extra.telos.
    std::fs::write(fixture.app_dir.join("src/.telos"), "expose .main\nexpose .helper\nexpose .extra\n").unwrap();
    std::fs::write(
        fixture.app_dir.join("src/extra.telos"),
        "class Extra {\n  Self.value -> Int { 7 }\n}\nexport Extra\n",
    )
    .unwrap();
    let add_inc = build_package_artifact_incremental(&validated, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert_eq!(add_inc.disposition, Disposition::Incremental);
    let add_inc_bytes = std::fs::read(&destination).unwrap();
    build_package_artifact_incremental(&cold_validated, &fixture.universe, &fixture.limits, &options, &cold_state_path, true).unwrap();
    assert_eq!(add_inc_bytes, std::fs::read(&cold_destination).unwrap(), "add module incremental != cold");

    // 6. Remove module extra.telos.
    std::fs::write(fixture.app_dir.join("src/.telos"), "expose .main\nexpose .helper\n").unwrap();
    std::fs::remove_file(fixture.app_dir.join("src/extra.telos")).unwrap();
    let remove_inc = build_package_artifact_incremental(&validated, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert_eq!(remove_inc.disposition, Disposition::Restored);
    assert!(remove_inc.stats.queries_recomputed.is_empty());
    let remove_inc_bytes = std::fs::read(&destination).unwrap();
    build_package_artifact_incremental(&cold_validated, &fixture.universe, &fixture.limits, &options, &cold_state_path, true).unwrap();
    assert_eq!(remove_inc_bytes, std::fs::read(&cold_destination).unwrap(), "remove module incremental != cold");

    // 7. Failed edit preserves prior valid artifact and recovers on repair.
    std::fs::write(
        fixture.app_dir.join("src/main.telos"),
        "import app.helper\nlet answer: Int = \"not an int\"\nSystem.print(answer.toString())\n",
    )
    .unwrap();
    let failed = build_package_artifact_incremental(&validated, &fixture.universe, &fixture.limits, &options, &state_path, false);
    assert!(failed.is_err(), "semantic error edit must fail");
    assert_eq!(std::fs::read(&destination).unwrap(), remove_inc_bytes, "failed edit must not corrupt output");
    std::fs::write(
        fixture.app_dir.join("src/main.telos"),
        "import app.helper\nlet answer = helper.Helper.value.toString() + \"!\"\nSystem.print(answer)\n",
    )
    .unwrap();
    let recovered = build_package_artifact_incremental(&validated, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert_eq!(recovered.disposition, Disposition::Unchanged, "reverting failed edit must match retained state");

    // 8. Dependency change triggers explicit cold fallback.
    let updated_keys_dir = fixture._scratch.path().join("keys-updated");
    std::fs::create_dir_all(updated_keys_dir.join("src")).unwrap();
    std::fs::write(
        updated_keys_dir.join("Archon.toml"),
        "[package]\nname = \"keys\"\nnamespace = \"keys\"\nversion = \"0.1.0\"\n[lib]\n",
    )
    .unwrap();
    std::fs::write(updated_keys_dir.join("src/.telos"), "expose .key\nexpose .main\n").unwrap();
    std::fs::write(
        updated_keys_dir.join("src/key.telos"),
        "class Key {\n  Self.value -> String { \"updated-key\" }\n}\nexport Key\n",
    )
    .unwrap();
    std::fs::write(updated_keys_dir.join("src/main.telos"), "System.print(\"updated keys\")\n").unwrap();
    let new_keys = build_full_package_telosc(&updated_keys_dir, &fixture.universe, &[], &fixture.limits).unwrap();
    let new_keys_path = fixture._scratch.path().join("keys-updated.telosc");
    std::fs::write(&new_keys_path, &new_keys.bytes).unwrap();
    let new_keys_digest = telos_compiler_artifact::TeloscContainerView::parse(&new_keys.bytes, &fixture.limits)
        .unwrap()
        .header()
        .artifact_digest;
    let dep_plan = ValidatedBuildPlan::new(fixture.plan(new_keys_digest, new_keys_path)).unwrap();
    let mut dep_plan_raw = dep_plan.plan().clone();
    dep_plan_raw.outputs = OutputRequest::FreezePackageArtifact { artifact: destination.clone() };
    let dep_validated = ValidatedBuildPlan::new(dep_plan_raw).unwrap();
    let dep_rebuild = build_package_artifact_incremental(&dep_validated, &fixture.universe, &fixture.limits, &options, &state_path, false).unwrap();
    assert!(
        matches!(dep_rebuild.disposition, Disposition::Cold(ColdCause::WarmStartRejected(_))),
        "expected warm-start rejection on dependency change, got {:?}",
        dep_rebuild.disposition
    );
}

#[test]
fn compile_session_module_lowering_cache_reuses_unchanged_module() {
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().expect("standalone session");
    let path = std::path::Path::new("cache_fixture.telos");
    let source = "let value = 42\nSystem.print(value.toString())\n";
    let first = session.compile_fixture(path, source).expect("first compile");
    let second = session.compile_fixture(path, source).expect("second compile");
    assert_eq!(first.modules.keys().collect::<Vec<_>>(), second.modules.keys().collect::<Vec<_>>());
    assert!(
        std::sync::Arc::ptr_eq(
            &first.modules.values().next().unwrap().lowering,
            &second.modules.values().next().unwrap().lowering
        ),
        "unchanged module lowering must be reused from cache"
    );
}
