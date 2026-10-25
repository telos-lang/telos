//! The resolved-plan build path is an authority refactor, not a second compiler.
//!
//! The same package, Universe, and dependency artifact are built twice: once
//! through the manifest-driven `build_full_package_telosc` and once through an
//! explicit `ResolvedBuildPlan`. The artifacts must be byte-identical. Failures
//! of the plan's named objects must fail closed rather than read source.

use phalcom_compiler_artifact::container::TeloscContainerView;
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_core::compiler::attributes::CompileMode;
use phalcom_core::modules::canonical_artifact::{
    LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc, load_universe_telosc_from_bytes, write_full_universe_telosc,
};
use phalcom_core::modules::canonical_universe::canonical_universe_program;
use phalcom_core::modules::build_full_package_telosc;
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
    let mut manifest = format!("[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n\n[dependencies]\n");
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
                ("key.ph", "class Key {\n  mut _n: Int\n\n  @constructor\n  call(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int { _n }\n}\n\nexport Key\n"),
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
        TeloscContainerView::parse(&self.keys_bytes, &self.limits).expect("parse keys").header().artifact_digest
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
fn plan_and_manifest_paths_produce_byte_identical_artifacts() {
    let fixture = Fixture::new();
    let legacy = build_full_package_telosc(&fixture.app_dir, &fixture.universe, &[fixture.keys_bytes.clone()], &fixture.limits)
        .expect("manifest-driven build")
        .bytes;

    let plan = ValidatedBuildPlan::new(fixture.plan(fixture.keys_digest(), fixture.keys_path.clone())).expect("valid plan");
    let planned = freeze_package_artifact(&plan, &fixture.universe, &fixture.limits).expect("plan-driven build").bytes;
    assert_eq!(legacy, planned, "the plan path must not change the artifact");

    // Without any Archon.toml the plan path still builds: it never reads one.
    std::fs::remove_file(fixture.app_dir.join("Archon.toml")).expect("remove app manifest");
    let manifestless = freeze_package_artifact(&plan, &fixture.universe, &fixture.limits).expect("build without a manifest").bytes;
    assert_eq!(legacy, manifestless);
}

#[test]
fn corrupt_or_foreign_artifact_authority_fails_without_source_fallback() {
    let fixture = Fixture::new();

    let wrong_digest = ValidatedBuildPlan::new(fixture.plan(phalcom_compiler_artifact::digest::ArtifactDigest([5; 32]), fixture.keys_path.clone()))
        .expect("structurally valid plan");
    let error = freeze_package_artifact(&wrong_digest, &fixture.universe, &fixture.limits).err().expect("digest mismatch must fail");
    assert!(matches!(error, PlanExecutionError::ArtifactDigestMismatch { .. }), "{error}");

    let mut corrupt = fixture.keys_bytes.clone();
    let middle = corrupt.len() / 2;
    corrupt[middle] ^= 0xff;
    let corrupt_path = fixture.keys_path.with_file_name("keys-corrupt.telosc");
    std::fs::write(&corrupt_path, corrupt).expect("write corrupt artifact");
    let corrupt_plan = ValidatedBuildPlan::new(fixture.plan(fixture.keys_digest(), corrupt_path)).expect("structurally valid plan");
    let error = freeze_package_artifact(&corrupt_plan, &fixture.universe, &fixture.limits).err().expect("corrupt artifact must fail");
    assert!(matches!(error, PlanExecutionError::Build(_)), "corrupt bytes must fail validation, not fall back to source: {error}");

    let missing = ValidatedBuildPlan::new(fixture.plan(fixture.keys_digest(), fixture.keys_path.with_file_name("absent.telosc"))).expect("structurally valid plan");
    let error = freeze_package_artifact(&missing, &fixture.universe, &fixture.limits).err().expect("missing artifact must fail");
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
    let error = freeze_package_artifact(&plan, &fixture.universe, &fixture.limits).err().expect("universe mismatch must fail");
    assert!(matches!(error, PlanExecutionError::UniverseDigestMismatch), "{error}");
}
