use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_core::modules::build_full_package_telosc;
use phalcom_core::modules::canonical_artifact::{TeloscArtifactError, load_universe_telosc};
use phalcom_core::modules::compile::ProgramCompileError;
use phalcom_core::modules::package_image::PackageCompilerImageError;
use std::path::Path;

#[test]
fn package_build_retains_semantic_snapshot_until_the_executable_boundary() {
    let scratch = tempfile::tempdir().expect("create temporary package");
    let root = scratch.path().join("diagnostic-package");
    let source = root.join("src");
    std::fs::create_dir_all(&source).expect("create package source root");
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"diagnostic-package\"\nnamespace = \"diagnostic_package\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"diagnostic-package\"\nentry = \"diagnostic_package.main\"\n",
    )
    .expect("write package manifest");
    std::fs::write(source.join("package.ph"), "expose .main\n").expect("write package descriptor");
    std::fs::write(source.join("main.ph"), "const count: String = 1\n").expect("write invalid package source");

    let universe_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc");
    let universe = load_universe_telosc(&universe_path, &ValidationLimits::default()).expect("load reusable Universe artifact");
    assert!(universe.has_portable_executable());

    let error = build_full_package_telosc(&root, &universe, &[], &ValidationLimits::default()).expect_err("semantic mismatch must reject the package build");
    let TeloscArtifactError::PackageCompilerImage(PackageCompilerImageError::Compile(ProgramCompileError::Semantic(diagnostics))) = error else {
        panic!("expected the typed semantic error, got {error:?}");
    };
    assert!(diagnostics.has_errors());
    assert!(diagnostics.snapshot.is_some(), "semantic snapshot must survive package image capture");
}
