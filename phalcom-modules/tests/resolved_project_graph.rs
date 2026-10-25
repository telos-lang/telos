//! `ProjectUniverse::register_resolved_project_graph` builds a native graph
//! from already-resolved authority without reading any manifest.

use phalcom_modules::{
    ImportRootTarget, ModuleComponent, ProjectError, ProjectIdNamespace, ProjectUniverse, ResolvedProjectRealization, ResolvedProjectSpec, package_project_id,
};
use std::path::Path;

fn component(name: &str) -> ModuleComponent {
    ModuleComponent::from_identifier(name).expect("component")
}

/// Writes a package tree that deliberately has no manifest of any kind.
fn package_tree(root: &Path, name: &str) -> std::path::PathBuf {
    let dir = root.join(name);
    std::fs::create_dir_all(dir.join("src")).expect("create src");
    std::fs::write(dir.join("src/package.ph"), "").expect("write package.ph");
    dir
}

fn source_spec(name: &str, dir: &Path, dependencies: Vec<(ModuleComponent, usize)>) -> ResolvedProjectSpec {
    ResolvedProjectSpec {
        name: name.into(),
        version: "1.0.0".into(),
        namespace: component(name),
        realization: ResolvedProjectRealization::Source {
            root_dir: dir.to_path_buf(),
            source_root: dir.join("src"),
            entry: None,
        },
        dependencies,
    }
}

#[test]
fn ids_derive_from_package_identity_not_spec_order() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = package_tree(temp.path(), "app");
    let util = package_tree(temp.path(), "util");

    let mut forward = ProjectUniverse::new();
    let ids = forward
        .register_resolved_project_graph(&[source_spec("app", &app, vec![(component("util"), 1)]), source_spec("util", &util, vec![])])
        .expect("register");
    assert_eq!(ids[0], package_project_id("app", "1.0.0"));
    assert_eq!(ids[1], package_project_id("util", "1.0.0"));

    let mut reversed = ProjectUniverse::new();
    let ids = reversed
        .register_resolved_project_graph(&[source_spec("util", &util, vec![]), source_spec("app", &app, vec![(component("util"), 0)])])
        .expect("register reversed");
    assert_eq!(ids[0], package_project_id("util", "1.0.0"));
    assert_eq!(ids[1], package_project_id("app", "1.0.0"));

    let project = forward.get_project(ids[1]).expect("app");
    assert!(project.persistent_project);
    assert!(project.manifest.is_none(), "no manifest is synthesized");
    assert_eq!(project.import_roots[&component("util")], (ImportRootTarget::Resolved(ids[0]), false));
    assert_eq!(project.dependencies[&component("util")], ids[0]);
}

#[test]
fn malformed_graphs_are_rejected_without_changing_the_universe() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = package_tree(temp.path(), "app");
    let util = package_tree(temp.path(), "util");
    let mut universe = ProjectUniverse::new();

    let dangling = universe.register_resolved_project_graph(&[source_spec("app", &app, vec![(component("util"), 5)])]);
    assert!(matches!(dangling, Err(ProjectError::InvalidResolvedGraph(_))), "{dangling:?}");

    let cyclic = universe.register_resolved_project_graph(&[
        source_spec("app", &app, vec![(component("util"), 1)]),
        source_spec("util", &util, vec![(component("app"), 0)]),
    ]);
    assert!(matches!(cyclic, Err(ProjectError::ProjectDependencyCycle { .. })), "{cyclic:?}");

    let reserved = universe.register_resolved_project_graph(&[source_spec("app", &app, vec![(component("universe"), 0)])]);
    assert!(matches!(reserved, Err(ProjectError::ImportRootCollision { .. })), "{reserved:?}");

    let duplicate_alias = universe.register_resolved_project_graph(&[
        source_spec("app", &app, vec![(component("util"), 1), (component("util"), 1)]),
        source_spec("util", &util, vec![]),
    ]);
    assert!(matches!(duplicate_alias, Err(ProjectError::InvalidResolvedGraph(_))), "{duplicate_alias:?}");

    let twice = universe.register_resolved_project_graph(&[source_spec("util", &util, vec![]), source_spec("util", &util, vec![])]);
    assert!(matches!(twice, Err(ProjectError::PackageProjectIdCollision { .. })), "{twice:?}");

    assert!(universe.projects().is_empty(), "failed registrations leave the universe unchanged");
}

#[test]
fn source_root_without_package_ph_is_rejected() {
    let temp = tempfile::tempdir().expect("tempdir");
    let bare = temp.path().join("bare");
    std::fs::create_dir_all(bare.join("src")).expect("create src");
    let mut universe = ProjectUniverse::new();
    let result = universe.register_resolved_project_graph(&[source_spec("bare", &bare, vec![])]);
    assert!(matches!(result, Err(ProjectError::MissingRootPackage(_))), "{result:?}");
}

#[test]
fn artifact_node_must_already_be_admitted() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = package_tree(temp.path(), "app");
    let artifact = ResolvedProjectSpec {
        name: "text".into(),
        version: "1.0.0".into(),
        namespace: component("text"),
        realization: ResolvedProjectRealization::Artifact,
        dependencies: vec![],
    };

    let mut universe = ProjectUniverse::new();
    let missing = universe.register_resolved_project_graph(&[source_spec("app", &app, vec![(component("text"), 1)]), artifact.clone()]);
    assert!(matches!(missing, Err(ProjectError::InvalidResolvedGraph(_))), "{missing:?}");

    let admitted = universe
        .register_artifact_package("text", "1.0.0", component("text"), "telos-artifact://text@1.0.0/test")
        .expect("admit artifact");
    let ids = universe
        .register_resolved_project_graph(&[source_spec("app", &app, vec![(component("text"), 1)]), artifact])
        .expect("register over admitted artifact");
    assert_eq!(ids[1], admitted);
    let project = universe.get_project(ids[0]).expect("app");
    assert_eq!(project.dependencies[&component("text")], admitted);
}

#[test]
fn registration_is_idempotent_for_the_same_source() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = package_tree(temp.path(), "app");
    let mut universe = ProjectUniverse::new();
    let first = universe.register_resolved_project_graph(&[source_spec("app", &app, vec![])]).expect("first");
    let second = universe.register_resolved_project_graph(&[source_spec("app", &app, vec![])]).expect("second");
    assert_eq!(first, second);
    assert_eq!(universe.projects().len(), 1);
}

#[test]
fn durable_numbering_holds_for_package_ids_and_fails_for_sequential_ones() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = package_tree(temp.path(), "app");
    let util = package_tree(temp.path(), "util");

    assert!(ProjectUniverse::new().is_durable_numbered(), "an empty universe has nothing sequential");

    let mut packages = ProjectUniverse::new();
    packages
        .register_resolved_project_graph(&[source_spec("app", &app, vec![]), source_spec("util", &util, vec![])])
        .expect("register");
    assert!(packages.is_durable_numbered());
    assert_eq!(packages.ephemeral_projects().count(), 0);

    let mut mixed = packages.clone();
    let synthetic = mixed.load_synthetic_root("synthetic", app.join("src"), "main").expect("synthetic root");
    assert_eq!(synthetic.namespace(), ProjectIdNamespace::Ephemeral, "synthetic roots take an ephemeral id");
    assert!(!mixed.is_durable_numbered());
    let offenders = mixed.ephemeral_projects().map(|project| project.id).collect::<Vec<_>>();
    assert_eq!(offenders, vec![synthetic]);
}
