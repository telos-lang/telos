//! The resolved-plan build path is an authority refactor, not a second compiler.
//!
//! The same package, Universe, and dependency artifact are built twice: once
//! through the manifest-driven `build_full_package_telosc` and once through an
//! explicit `ResolvedBuildPlan`. The artifacts must be byte-identical. Failures
//! of the plan's named objects must fail closed rather than read source.

use phalcom_compiler_artifact::container::TeloscContainerView;
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_core::compiler::attributes::CompileMode;
use phalcom_core::modules::build_full_package_telosc;
use phalcom_core::modules::canonical_artifact::{
    LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc, load_universe_telosc_from_bytes, write_full_universe_telosc,
};
use phalcom_core::modules::canonical_universe::canonical_universe_program;
use phalcom_core::toolchain::*;
use phalcom_modules::{ModuleComponent, ModulePath};
use std::path::{Path, PathBuf};
use std::sync::Arc;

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
    let path = std::env::var_os("PHALCOM_TEST_FULL_TELOSC_PATH")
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
                ("package.ph", "expose .key\nexpose .main\n"),
                (
                    "key.ph",
                    "class Key {\n  mut _n: Int\n\n  @constructor\n  call(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int { _n }\n}\n\nexport Key\n",
                ),
                ("main.ph", "System.print(\"keys loaded\")\n"),
            ],
        );
        let app_dir = package(
            &root,
            "app",
            &["keys"],
            &[
                ("package.ph", "expose .main\n"),
                ("main.ph", "from keys.key import Key\n\nSystem.print(\"app \\(Key.call(3).value)\")\n"),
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

    fn keys_digest(&self) -> phalcom_compiler_artifact::digest::ArtifactDigest {
        TeloscContainerView::parse(&self.keys_bytes, &self.limits)
            .expect("parse keys")
            .header()
            .artifact_digest
    }

    fn plan(&self, keys_digest: phalcom_compiler_artifact::digest::ArtifactDigest, keys_path: PathBuf) -> ResolvedBuildPlan {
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
fn package_state_fingerprints_realized_source_entry() {
    use phalcom_core::incremental::Disposition;
    let fixture = Fixture::new();
    std::fs::write(fixture.app_dir.join("src/package.ph"), "expose .main\nexpose .other\n").unwrap();
    std::fs::write(fixture.app_dir.join("src/other.ph"), "System.print(\"other entry\")\n").unwrap();
    let destination = fixture._scratch.path().join("entry-app.telosc");
    let state = fixture.app_dir.join(".telos");
    let mut plan = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    plan.request.target.target = RequestedTarget::Package;
    plan.request.target.entry = None;
    plan.outputs = OutputRequest::FreezePackageArtifact { artifact: destination.clone() };
    let options = phalcom_core::modules::PackageBuildOptions::default();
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
    use phalcom_compiler_artifact::ArtifactDigest;
    use phalcom_core::incremental::{Disposition, PackageStateDir};

    let fixture = Fixture::new();
    let destination = fixture._scratch.path().join("incremental-app.telosc");
    let state_path = fixture.app_dir.join(".telos");
    let mut plan = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    plan.outputs = OutputRequest::FreezePackageArtifact { artifact: destination.clone() };
    let plan = ValidatedBuildPlan::new(plan).unwrap();
    let options = phalcom_core::modules::PackageBuildOptions::default();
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
    header.capabilities &= !phalcom_compiler_artifact::header::TeloscCapabilities::PORTABLE_EXECUTABLE;
    header.section_count -= 1;
    let mut container = phalcom_compiler_artifact::container::TeloscContainerBuilder::new(header);
    for section in view
        .directory()
        .iter()
        .filter(|section| section.kind != phalcom_compiler_artifact::section::SectionKind::Executable)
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
        phalcom_core::modules::load_package_telosc_from_bytes(&compiler_only, &fixture.universe, std::slice::from_ref(&fixture.keys_bytes), &fixture.limits)
            .unwrap();
    assert!(!loaded.is_executable());
    let mut manifest = state.read_manifest(&unchanged.generation).unwrap();
    manifest.artifact_digest = ArtifactDigest::digest(&compiler_only);
    state.publish_object(&manifest.artifact_digest, &compiler_only).unwrap();
    state.write_manifest(&manifest).unwrap();
    phalcom_core::incremental::set_failpoint(Some(phalcom_core::incremental::FailPoint::BeforeBuild));
    let failed = build_package_artifact_incremental(&plan, &fixture.universe, &fixture.limits, &options, &state_path, false);
    assert!(matches!(
        failed,
        Err(PlanExecutionError::Incremental(phalcom_core::incremental::BuildError::InjectedCrash(_)))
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

    let wrong_digest = ValidatedBuildPlan::new(fixture.plan(phalcom_compiler_artifact::digest::ArtifactDigest([5; 32]), fixture.keys_path.clone()))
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
fn plan_naming_a_different_universe_is_rejected() {
    let fixture = Fixture::new();
    let mut plan = fixture.plan(fixture.keys_digest(), fixture.keys_path.clone());
    if let UniverseAuthority::Artifact(universe) = &mut plan.universe {
        universe.digest = phalcom_compiler_artifact::digest::ArtifactDigest([8; 32]);
    }
    let plan = ValidatedBuildPlan::new(plan).expect("structurally valid plan");
    let error = freeze_package_artifact(&plan, &fixture.universe, &fixture.limits).expect_err("universe mismatch must fail");
    assert!(matches!(error, PlanExecutionError::UniverseDigestMismatch), "{error}");
}
