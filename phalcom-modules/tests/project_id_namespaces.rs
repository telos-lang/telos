//! The stable and ephemeral halves of the `ResolvedProjectId` space, and the
//! rule that decides which half a project is numbered from.

use phalcom_modules::{ProjectIdNamespace, ProjectUniverse, ResolvedProjectId, StableProjectIdError, package_project_id, stable_project_id};
use phalcom_type_meta::fingerprint::Fingerprint128;
use phalcom_type_meta::identity::StableProjectRef;
use std::path::Path;

fn package(name: &str, version: &str, fingerprint: u8) -> StableProjectRef {
    StableProjectRef::Package {
        package: name.into(),
        version: version.into(),
        artifact_fingerprint: Fingerprint128([fingerprint; 16]),
    }
}

fn source(uri: &str, fingerprint: u8) -> StableProjectRef {
    StableProjectRef::SourceArtifact {
        logical_uri: uri.into(),
        source_fingerprint: Fingerprint128([fingerprint; 16]),
    }
}

/// Writes `root/Archon.toml` (and the `src/package.ph` it needs) for `name`.
fn manifest_project(root: &Path, name: &str, version: &str) -> std::path::PathBuf {
    let dir = root.join(name);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/package.ph"), "").unwrap();
    std::fs::write(
        dir.join("Archon.toml"),
        format!("[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"{version}\"\n\n[lib]\n"),
    )
    .unwrap();
    dir.join("Archon.toml")
}

#[test]
fn package_ids_are_pinned_to_an_independent_fnv_oracle() {
    // FNV-1a over "app\0" "1.0.0" with the top bit forced, computed outside
    // Rust. Every persisted fingerprint hashes ids like this one, so a drift
    // here silently renumbers every published package.
    assert_eq!(package_project_id("app", "1.0.0").raw(), 0xc18c_173f);
}

#[test]
fn stable_ids_come_from_the_identity_not_the_artifact_fingerprint() {
    let id = stable_project_id(&package("app", "1.0.0", 1)).unwrap();
    assert_eq!(id, package_project_id("app", "1.0.0"));
    assert_eq!(
        id,
        stable_project_id(&package("app", "1.0.0", 2)).unwrap(),
        "rebuilding the artifact must not renumber the package"
    );
    assert_ne!(id, stable_project_id(&package("app", "1.0.1", 1)).unwrap());
    assert_eq!(id.namespace(), ProjectIdNamespace::Stable);
}

#[test]
fn source_ids_follow_the_logical_uri_alone() {
    let id = stable_project_id(&source("phalcom://workspace/app", 1)).unwrap();
    assert_eq!(id.namespace(), ProjectIdNamespace::Stable);
    assert_eq!(
        id,
        stable_project_id(&source("phalcom://workspace/app", 2)).unwrap(),
        "an edit changes the source fingerprint, not the id"
    );
    assert_ne!(id, stable_project_id(&source("phalcom://workspace/other", 1)).unwrap());
    assert_ne!(
        stable_project_id(&source("pkg:app", 1)).unwrap(),
        package_project_id("pkg:app", ""),
        "source and package ids hash disjoint domains"
    );
}

#[test]
fn physical_locations_are_not_logical_uris() {
    for physical in [
        "/Users/someone/proj",
        "relative/path",
        "C:\\proj",
        "file:///Users/someone/proj",
        "FILE:///x",
        "phalcom:",
        "",
    ] {
        assert!(
            matches!(stable_project_id(&source(physical, 1)), Err(StableProjectIdError::PhysicalLocation(_))),
            "{physical:?} must be rejected"
        );
    }
}

#[test]
fn builtin_and_session_identities_have_no_project_id() {
    let builtin = StableProjectRef::Builtin {
        namespace: "universe".into(),
        version: "0.1.0".into(),
    };
    let session = StableProjectRef::Session {
        session_fingerprint: Fingerprint128([3; 16]),
    };
    assert_eq!(stable_project_id(&builtin), Err(StableProjectIdError::NotAllocated));
    assert_eq!(stable_project_id(&session), Err(StableProjectIdError::NotAllocated));
}

#[test]
fn ephemeral_slots_cannot_reach_the_stable_namespace() {
    assert_eq!(ResolvedProjectId::ephemeral(1).namespace(), ProjectIdNamespace::Ephemeral);
    assert_eq!(ResolvedProjectId::ephemeral(0x7fff_ffff).namespace(), ProjectIdNamespace::Ephemeral);
    let overflow = std::panic::catch_unwind(|| ResolvedProjectId::ephemeral(0x8000_0000));
    assert!(overflow.is_err(), "an ephemeral slot must never pose as a stable id");
}

#[test]
fn manifest_projects_are_stable_and_synthetic_or_standalone_roots_are_ephemeral() {
    let temp = tempfile::tempdir().unwrap();
    let versioned = manifest_project(temp.path(), "versioned", "1.0.0");
    let other = manifest_project(temp.path(), "other", "2.0.0");

    // Every manifest names a version, so it always has a (name, version)
    // identity to derive a durable id from.
    let mut session = ProjectUniverse::new();
    assert_eq!(session.load_root(&versioned).unwrap(), package_project_id("versioned", "1.0.0"));
    assert_eq!(session.load_root(&other).unwrap(), package_project_id("other", "2.0.0"));
    assert!(session.is_durable_numbered());
    assert_eq!(session.ephemeral_projects().count(), 0);

    // Synthetic and standalone roots are always ephemeral.
    let mut roots = ProjectUniverse::new();
    let synthetic = roots.load_synthetic_root("synthetic", temp.path().join("versioned/src"), "main").unwrap();
    let standalone = roots.load_standalone_package(temp.path().join("other/src"), None).unwrap();
    assert_eq!(synthetic.namespace(), ProjectIdNamespace::Ephemeral);
    assert_eq!(standalone.namespace(), ProjectIdNamespace::Ephemeral);
    assert!(!roots.is_durable_numbered());
}

#[test]
fn artifact_locator_cannot_alias_another_package() {
    let namespace = phalcom_modules::ModuleComponent::from_identifier("alpha").unwrap();
    let mut projects = ProjectUniverse::new();
    let id = projects
        .register_artifact_package("alpha", "1.0.0", namespace.clone(), "local-artifact")
        .unwrap();
    assert_eq!(
        projects
            .register_artifact_package("alpha", "1.0.0", namespace.clone(), "local-artifact")
            .unwrap(),
        id
    );
    for (name, version) in [("beta", "1.0.0"), ("alpha", "2.0.0")] {
        assert!(projects.register_artifact_package(name, version, namespace.clone(), "local-artifact").is_err());
    }
    assert_eq!(projects.projects().len(), 1);
}

#[test]
fn versioned_manifest_ids_do_not_depend_on_load_order() {
    let temp = tempfile::tempdir().unwrap();
    let alpha = manifest_project(temp.path(), "alpha", "1.0.0");
    let beta = manifest_project(temp.path(), "beta", "1.0.0");
    let mut forward = ProjectUniverse::new();
    let a = forward.load_root(&alpha).unwrap();
    let b = forward.load_root(&beta).unwrap();
    let mut reversed = ProjectUniverse::new();
    assert_eq!(reversed.load_root(&beta).unwrap(), b);
    assert_eq!(reversed.load_root(&alpha).unwrap(), a);
}
