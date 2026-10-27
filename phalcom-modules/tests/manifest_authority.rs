use phalcom_modules::{Manifest, ManifestAuthority, ManifestError, manifest_authority_for};
use std::path::PathBuf;

#[test]
fn ordinary_package_cannot_claim_reserved_namespaces() {
    for reserved in ["universe", "core", "std"] {
        let manifest_text = format!(
            r#"[package]
name = "my-package"
namespace = "{reserved}"
version = "0.1.0"

[lib]
"#
        );
        let result = Manifest::parse(&manifest_text);
        assert!(
            matches!(result, Err(ManifestError::Invalid { ref field, .. }) if field == "package.namespace"),
            "expected rejection of reserved namespace '{reserved}', got: {result:?}"
        );
    }
}

#[test]
fn ordinary_package_name_may_be_universe() {
    let manifest_text = r#"[package]
name = "universe"
namespace = "example_universe"
version = "0.1.0"

[lib]
"#;
    let manifest = Manifest::parse(manifest_text).expect("the package name is not a reserved namespace");

    assert_eq!(manifest.package.name.as_str(), "universe");
    assert_eq!(manifest.package.namespace.as_str(), "example_universe");
}

#[test]
fn authorized_builtin_universe_succeeds() {
    let manifest_text = r#"[package]
name = "universe"
namespace = "universe"
version = "0.1.0"

[lib]
"#;
    let ordinary_result = Manifest::parse(manifest_text);
    assert!(
        matches!(ordinary_result, Err(ManifestError::Invalid { ref field, .. }) if field == "package.namespace"),
        "ordinary parse of universe manifest must fail: {ordinary_result:?}"
    );

    let builtin_result = Manifest::parse_with_authority(manifest_text, ManifestAuthority::CompilerBuiltin);
    assert!(
        builtin_result.is_ok(),
        "compiler builtin authority must accept universe manifest: {builtin_result:?}"
    );
    let manifest = builtin_result.unwrap();
    assert_eq!(manifest.package.name.as_str(), "universe");
    assert_eq!(manifest.package.namespace.as_str(), "universe");
}

#[test]
fn imposter_universe_rejected_under_compiler_builtin() {
    let manifest_text = r#"[package]
name = "imposter"
namespace = "universe"
version = "0.1.0"

[lib]
"#;
    let result = Manifest::parse_with_authority(manifest_text, ManifestAuthority::CompilerBuiltin);
    assert!(
        matches!(result, Err(ManifestError::Invalid { ref field, .. }) if field == "package.namespace"),
        "mismatched package name claiming universe namespace must be rejected: {result:?}"
    );
}

#[test]
fn other_reserved_namespaces_rejected_even_under_compiler_builtin() {
    for reserved in ["core", "std"] {
        let manifest_text = format!(
            r#"[package]
name = "{reserved}"
namespace = "{reserved}"
version = "0.1.0"

[lib]
"#
        );
        let result = Manifest::parse_with_authority(&manifest_text, ManifestAuthority::CompilerBuiltin);
        assert!(
            matches!(result, Err(ManifestError::Invalid { ref field, .. }) if field == "package.namespace"),
            "unauthorized reserved namespace '{reserved}' must be rejected even under CompilerBuiltin: {result:?}"
        );
    }
}

#[test]
fn dependencies_cannot_alias_reserved_namespaces() {
    for reserved in ["universe", "core", "std"] {
        let manifest_text = format!(
            r#"[package]
name = "my-package"
namespace = "my_pkg"
version = "0.1.0"

[lib]

[dependencies]
{reserved} = "1.0.0"
"#
        );
        let result = Manifest::parse(&manifest_text);
        assert!(
            matches!(result, Err(ManifestError::Invalid { ref field, .. }) if field.starts_with("dependencies.")),
            "dependency alias to '{reserved}' must be rejected: {result:?}"
        );
    }
}

#[test]
fn copied_universe_manifest_elsewhere_stays_ordinary_and_is_rejected() {
    let directory = std::env::temp_dir().join(format!("phalcom-manifest-authority-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("temporary package directory");
    let manifest = directory.join("Archon.toml");
    std::fs::write(
        &manifest,
        "[package]\nname = \"universe\"\nnamespace = \"universe\"\nversion = \"0.1.0\"\n\n[lib]\n",
    )
    .expect("write spoof manifest");

    assert_eq!(manifest_authority_for(&manifest), ManifestAuthority::Ordinary);
    let result = Manifest::load_file(&manifest);
    assert!(result.is_err(), "spoofed universe copy must not claim the reserved namespace: {result:?}");

    std::fs::remove_dir_all(&directory).expect("remove temporary package directory");
}

#[test]
fn compiler_universe_root_manifest_receives_builtin_authority() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packages/universe/Archon.toml");
    assert_eq!(manifest_authority_for(&manifest), ManifestAuthority::CompilerBuiltin);
    let loaded = Manifest::load_file(&manifest);
    assert!(loaded.is_ok(), "compiler Universe root must load through the project loader: {loaded:?}");
}
