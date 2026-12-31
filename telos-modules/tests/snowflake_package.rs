use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use telos_ast::parse;
use telos_common::source_layout::is_telos_source_file_name;
use telos_modules::project::ProjectUniverse;
use telos_modules::source::{FilesystemSourceProvider, ModuleKind, SourceProvider};
use telos_modules::{InterfaceBuilder, ModuleComponent, ModuleId, ModuleLinker, ModulePath, ModuleResolver, SymbolId};

#[test]
fn snowflake_package_sources_and_conformance_fixtures_parse_and_export() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packages/snowflake");
    let mut universe = ProjectUniverse::new();
    let project_id = universe.load_root(root.join("Archon.toml")).expect("Snowflake manifest loads");
    let project = universe.get_project(project_id).expect("Snowflake project exists");
    assert_eq!(project.manifest.as_ref().unwrap().namespace.as_str(), "snowflake");
    let unit = FilesystemSourceProvider::new()
        .locate(project, &ModulePath::root())
        .expect("Snowflake root locates");
    assert_eq!(unit.kind, ModuleKind::Package);
    let tests_id = universe.load_root(root.join("tests")).expect("Snowflake conformance project loads");

    for (dir, project_id) in [(root.join("src"), project_id), (root.join("tests/src"), tests_id)] {
        for entry in fs::read_dir(dir).expect("source directory") {
            let path = entry.expect("source entry").path();
            if path.file_name().and_then(|name| name.to_str()).is_some_and(is_telos_source_file_name) {
                let parsed = parse(&fs::read_to_string(&path).unwrap(), 0);
                assert!(parsed.errors.is_empty(), "{}: {:?}", path.display(), parsed.errors);
                let kind = if path.file_name().is_some_and(|name| name == ".telos") {
                    ModuleKind::Package
                } else {
                    ModuleKind::Module
                };
                let module_path = if kind == ModuleKind::Package {
                    ModulePath::root()
                } else {
                    ModulePath::from_components(vec![ModuleComponent::from_physical(path.file_stem().unwrap().to_str().unwrap()).unwrap()])
                };
                let interface = InterfaceBuilder::build(ModuleId::resolved(project_id, module_path), kind, &parsed.program).expect("source interface builds");
                if path == root.join("src/.telos") {
                    for name in [
                        "SnowflakeId",
                        "SnowflakeNode",
                        "SnowflakeLayout",
                        "SnowflakeParseError",
                        "SnowflakeGenerationError",
                        "TypedSnowflake",
                        "TypedSnowflakeNode",
                    ] {
                        assert!(interface.getter_route(name).is_some(), "missing Snowflake export {name}");
                    }
                }
            }
        }
    }
}

#[test]
fn snowflake_package_and_fixtures_link_against_authored_bytes_interface() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packages/snowflake");
    let mut universe = ProjectUniverse::new();
    let package_id = universe.load_root(root.join("Archon.toml")).expect("Snowflake project loads");
    let tests_id = universe.load_root(root.join("tests")).expect("conformance project loads");
    let bytes_id = ModuleId::universe(ModulePath::from_components(vec![
        ModuleComponent::from_identifier("collection").unwrap(),
        ModuleComponent::from_identifier("bytes").unwrap(),
    ]));
    let filesystem = FilesystemSourceProvider::new();
    let mut resolver = ModuleResolver::new(&universe, &filesystem);
    let mut pending = vec![bytes_id.clone()];
    for (project, dir) in [(package_id, root.join("src")), (tests_id, root.join("tests/src"))] {
        for entry in fs::read_dir(&dir).expect("source directory") {
            let file = entry.expect("source entry").path();
            if !file.file_name().and_then(|name| name.to_str()).is_some_and(is_telos_source_file_name) {
                continue;
            }
            let relative = file.strip_prefix(&dir).expect("source file is under source root");
            let mapping = telos_modules::layout::map_relative_source_path(relative).expect("source file maps to a module");
            pending.push(ModuleId::resolved(project, mapping.module_path));
        }
    }

    let mut interfaces = BTreeMap::new();
    let mut resolved = BTreeMap::new();
    while let Some(id) = pending.pop() {
        if interfaces.contains_key(&id) {
            continue;
        }
        let interface = resolver.load_interface(&id).unwrap_or_else(|error| panic!("{id}: {error}"));
        for import in &interface.imports {
            let path = import.path();
            let target = resolver
                .resolve_import(&id, path)
                .unwrap_or_else(|error| panic!("{id} importing {path}: {error}"));
            resolved.insert((id.clone(), path.to_string()), target.id.clone());
            pending.push(target.id);
        }
        interfaces.insert(id, interface);
    }

    let entry = ModuleId::resolved(
        tests_id,
        ModulePath::from_components(vec![ModuleComponent::from_identifier("layout_test").unwrap()]),
    );
    let linked = ModuleLinker::new(Arc::new(universe), interfaces)
        .link_semantic(entry.clone(), &resolved)
        .expect("Snowflake imports and exports link against the canonical Universe dependency closure");
    assert!(linked.modules.contains_key(&entry));
    assert!(linked.modules.contains_key(&bytes_id));
    for name in ["codec", "id"] {
        let module = ModuleId::resolved(package_id, ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]));
        assert_eq!(
            linked.modules[&module].imports.get("Bytes").expect("Snowflake imports Bytes").target.symbol(),
            Some(&SymbolId {
                module: bytes_id.clone(),
                name: "Bytes".into()
            })
        );
    }
    let fixture = ModuleId::resolved(
        tests_id,
        ModulePath::from_components(vec![ModuleComponent::from_identifier("conversion_test").unwrap()]),
    );
    let id_module = ModuleId::resolved(package_id, ModulePath::from_components(vec![ModuleComponent::from_identifier("id").unwrap()]));
    assert_eq!(
        linked.modules[&fixture]
            .imports
            .get("SnowflakeId")
            .expect("fixture imports SnowflakeId")
            .target
            .symbol(),
        Some(&SymbolId {
            module: id_module,
            name: "SnowflakeId".into()
        })
    );
}
