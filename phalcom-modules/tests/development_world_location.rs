//! A directory declared as a development world by its package's `Archon.toml`
//! locates, classifies and loads as that world, never as the production one.

use phalcom_modules::manifest::{DevelopmentKind, World};
use phalcom_modules::project::ProjectUniverse;
use phalcom_modules::source::{EntryOwnership, classify_entry_ownership};
use phalcom_modules::{discover_owning_project, locate_project};
use std::fs;
use std::path::Path;

const MANIFEST: &str = r#"[package]
name = "slot-map"
namespace = "slotmap"
version = "0.1.0"

[lib]

[tests]
namespace = "slotmap_tests"
path = "tests/runtime/src"

[[test]]
name = "runtime"
entry = "slotmap_tests.main"
"#;

fn write(root: &Path, relative: &str, text: &str) {
    let file = root.join(relative);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn package() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    write(temp.path(), "Archon.toml", MANIFEST);
    write(temp.path(), "src/package.ph", "expose .main\n");
    write(temp.path(), "src/main.ph", "System.print(\"prod\")\n");
    write(temp.path(), "tests/runtime/src/package.ph", "expose .main\n");
    write(temp.path(), "tests/runtime/src/main.ph", "System.print(\"test\")\n");
    temp
}

#[test]
fn a_package_directory_and_its_manifest_locate_the_production_world() {
    let temp = package();
    let root = temp.path().canonicalize().unwrap();
    for location in [root.clone(), root.join("Archon.toml")] {
        let (manifest, world) = locate_project(&location).expect("production world locates");
        assert_eq!(manifest, root.join("Archon.toml"));
        assert_eq!(world, World::Production);
    }
}

#[test]
fn a_declared_world_directory_locates_the_development_world() {
    let temp = package();
    let root = temp.path().canonicalize().unwrap();
    let (manifest, world) = locate_project(&root.join("tests/runtime")).expect("world locates");
    assert_eq!(manifest, root.join("Archon.toml"));
    assert_eq!(world, World::Development(DevelopmentKind::Tests));
    let (_, world) = locate_project(&root.join("tests/runtime/src")).expect("world source locates");
    assert_eq!(world, World::Development(DevelopmentKind::Tests));
}

#[test]
fn an_undeclared_directory_is_not_a_project() {
    let temp = package();
    let root = temp.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("scratch")).unwrap();
    assert!(locate_project(&root.join("scratch")).is_err());
}

#[test]
fn files_under_a_declared_world_classify_to_that_world() {
    let temp = package();
    let root = temp.path().canonicalize().unwrap();
    let test_file = root.join("tests/runtime/src/main.ph");
    assert_eq!(discover_owning_project(&test_file).unwrap(), Some(root.join("tests/runtime/src")));
    assert_eq!(discover_owning_project(&root.join("src/main.ph")).unwrap(), Some(root.clone()));

    let mut universe = ProjectUniverse::new();
    let EntryOwnership::ProjectOwned { project: development } = classify_entry_ownership(&test_file, &mut universe).unwrap() else {
        panic!("test file is project owned");
    };
    let EntryOwnership::ProjectOwned { project: production } = classify_entry_ownership(&root.join("src/main.ph"), &mut universe).unwrap() else {
        panic!("production file is project owned");
    };
    assert_ne!(development, production);
    let development = universe.get_project(development).unwrap();
    assert_eq!(development.name, "slotmap_tests");
    let production = universe.get_project(production).unwrap();
    assert_eq!(production.name, "slot_map");
    assert_eq!(production.manifest.as_ref().unwrap().raw_name, "slot-map");
}
