use std::collections::BTreeMap;
use std::sync::Arc;
use telos_ast::ast::DependencyDecl;
use telos_ast::parser::parse;
use telos_modules::{
    ModuleComponent, ModuleId, ModuleKind, ModuleLinker, ModuleLoadError, ModulePath, ModuleResolutionError, ProjectUniverse, SymbolId, UNIVERSE_NODES,
    UniverseSourceProvider,
};

fn make_universe_id(path: &[&str]) -> ModuleId {
    let components: Vec<ModuleComponent> = path.iter().map(|s| ModuleComponent::from_identifier(s).expect("valid identifier")).collect();
    ModuleId::universe(ModulePath::from_components(components))
}

/// BCAT-01 — Every path in UNIVERSE_NODES has a source_text arm (catalog/source parity)
#[test]
fn bcat_01_universe_nodes_source_parity() {
    let provider = UniverseSourceProvider::new();
    for node in UNIVERSE_NODES {
        let id = make_universe_id(node.path);
        let src = provider.source_text(&id);
        assert!(src.is_ok(), "source_text failed for node with path {:?}: {:?}", node.path, src.err());
        let text = src.unwrap();
        assert!(!text.is_empty(), "empty source text for path {:?}", node.path);
    }
}

/// BCAT-02 — Every path exposed in reflect/.telos has a node in UNIVERSE_NODES
#[test]
fn bcat_02_reflection_exposed_children_in_nodes() {
    let provider = UniverseSourceProvider::new();
    let reflection_pkg_id = make_universe_id(&["reflect"]);
    let src = provider.source_text(&reflection_pkg_id).expect("reflection package source");
    let parse_result = parse(&src, 0);
    assert!(parse_result.errors.is_empty(), "parse errors in reflect/.telos: {:?}", parse_result.errors);

    let mut exposed = Vec::new();
    for dep in &parse_result.program.preamble.dependencies {
        if let DependencyDecl::Expose(expose_decl) = dep {
            exposed.push(expose_decl.child.name.clone());
        }
    }

    assert_eq!(exposed.len(), 32, "expected 32 expose declarations in reflect/.telos");

    for child in &exposed {
        let path = &["reflect", child.as_str()];
        let node = UNIVERSE_NODES.iter().find(|n| n.path == path);
        assert!(
            node.is_some(),
            "exposed child {:?} has no corresponding UniverseNodeSpec in UNIVERSE_NODES",
            path
        );
        let node = node.unwrap();
        let expected_kind = if child == "typing" { ModuleKind::Package } else { ModuleKind::Module };
        assert_eq!(node.kind, expected_kind, "expected {:?} for exposed child {:?}", expected_kind, path);
    }
}

/// BCAT-03 — contains returns false for a path not in the catalog
#[test]
fn bcat_03_contains_false_for_missing_path() {
    let provider = UniverseSourceProvider::new();
    let path = ModulePath::from_components(vec![
        ModuleComponent::from_identifier("reflect").unwrap(),
        ModuleComponent::from_identifier("nonexistent").unwrap(),
    ]);
    assert!(!provider.contains(&path));
}

/// BCAT-04 — load_interface for a missing path returns ModuleNotFound
#[test]
fn bcat_04_load_interface_missing_path_returns_module_not_found() {
    let provider = UniverseSourceProvider::new();
    let id = make_universe_id(&["reflect", "nonexistent"]);
    let result = provider.load_interface(&id);
    assert!(
        matches!(result, Err(ModuleLoadError::Resolution(ModuleResolutionError::ModuleNotFound(_)))),
        "expected ModuleNotFound error, got {:?}",
        result
    );
}

/// BCAT-05 — load_interface for universe.diagnostic.unimplemented returns an interface with Unimplemented in exports
#[test]
fn bcat_05_load_interface_selector_exports_selector() {
    let provider = UniverseSourceProvider::new();
    let id = make_universe_id(&["diagnostic", "unimplemented"]);
    let iface = provider.load_interface(&id).expect("load unimplemented interface");
    assert!(
        iface.getter_route("Unimplemented").is_some(),
        "Unimplemented missing from exports of universe.diagnostic.unimplemented: {:?}",
        iface.routes.keys().collect::<Vec<_>>()
    );
}

/// BCAT-06 — load_interface for universe (root) has all native bindings from UNIVERSE_BINDINGS in exports
#[test]
fn bcat_06_load_interface_root_exports_universe_bindings() {
    let provider = UniverseSourceProvider::new();
    let id = make_universe_id(&[]);
    let iface = provider.load_interface(&id).expect("load universe root interface");

    for binding in telos_native_meta::UNIVERSE_BINDINGS.iter().filter(|b| b.exported) {
        assert!(
            iface.getter_route(binding.name).is_some(),
            "native binding {:?} missing from universe root exports",
            binding.name
        );
    }
}

/// BCAT-07 — source_text for a pure-native package root returns Ok (no source panic)
#[test]
fn bcat_07_source_text_root_ok() {
    let provider = UniverseSourceProvider::new();
    let id = make_universe_id(&[]);
    let src = provider.source_text(&id).expect("root source text");
    assert!(src.contains("expose"), "root source text should contain expose declarations");
}

/// BCAT-08 — Root convenience aliases preserve their defining source owner.
#[test]
fn bcat_08_root_alias_does_not_create_synthetic_declaration() {
    let provider = UniverseSourceProvider::new();
    let mut root = provider.load_interface(&make_universe_id(&[])).expect("root interface");
    let root_id = root.id.clone();
    let aliases = [
        ("Int", make_universe_id(&["int"])),
        ("List", make_universe_id(&["collection", "list"])),
        ("Option", make_universe_id(&["option"])),
        ("Result", make_universe_id(&["result"])),
        ("Ordering", make_universe_id(&["ordering"])),
    ];
    root.exposed_children.clear();
    root.route_patterns.clear();
    root.imports.retain(|imp| {
        let segs: Vec<&str> = imp.path().segments.iter().map(|s| s.name.as_str()).collect();
        match segs.as_slice() {
            ["int"] | ["option"] | ["result"] | ["ordering"] => true,
            ["collection"] => matches!(imp, telos_modules::ImportSurface::ReExport(re) if re.items.iter().any(|i| i.local_or_remote_name == "List")),
            _ => false,
        }
    });
    for imp in &mut root.imports {
        if let telos_modules::ImportSurface::ReExport(re) = imp {
            let segs: Vec<&str> = re.path.segments.iter().map(|s| s.name.as_str()).collect();
            if segs.as_slice() == ["collection"] {
                re.items.retain(|i| i.local_or_remote_name == "List");
            }
        }
    }
    root.routes.retain(|sel, _| aliases.iter().any(|(alias, _)| sel.name() == Some(*alias)));

    let mut interfaces = BTreeMap::from([(root_id.clone(), root)]);
    let collection_id = make_universe_id(&["collection"]);
    let mut collection_iface = provider.load_interface(&collection_id).expect("collection interface");
    collection_iface.exposed_children.clear();
    collection_iface.route_patterns.clear();
    collection_iface.routes.retain(|sel, _| sel.name() == Some("List"));
    collection_iface.imports.retain(|imp| {
        let segs: Vec<&str> = imp.path().segments.iter().map(|s| s.name.as_str()).collect();
        matches!(segs.as_slice(), ["list"])
    });
    interfaces.insert(collection_id.clone(), collection_iface);
    for (name, owner) in &aliases {
        let mut source = provider.load_interface(owner).expect("canonical source interface");
        assert!(source.declarations.contains_key(*name), "{name} must be declared by {owner}");
        // This fixture isolates root alias ownership. Dependencies of the
        // canonical owner bodies are covered by component-linking tests.
        source.imports.clear();
        interfaces.insert(owner.clone(), source);
    }

    let root = &interfaces[&root_id];
    for (name, owner) in &aliases {
        assert!(root.getter_route(name).is_some(), "root convenience alias {name} must remain exported");
        assert!(
            !root.declarations.contains_key(*name),
            "root convenience alias {name} must not fabricate universe::<root>::{name}"
        );
        assert!(
            matches!(
                root.getter_route(name).unwrap().target,
                telos_modules::UnlinkedModuleRouteTarget::CanonicalBinding { ref module, name: ref target_name, .. }
                    if module == owner && target_name.as_ref() == *name
            ) || matches!(
                root.getter_route(name).unwrap().target,
                telos_modules::UnlinkedModuleRouteTarget::ReExport { .. }
            ),
            "root {name} export must target its canonical source declaration rather than a local root binding"
        );
    }

    let mut resolved = BTreeMap::new();
    for imp in &interfaces[&root_id].imports {
        let segs: Vec<&str> = imp.path().segments.iter().map(|s| s.name.as_str()).collect();
        let target = make_universe_id(&segs);
        resolved.insert((root_id.clone(), imp.path().to_string()), target);
    }
    resolved.insert((collection_id, ".list".to_string()), make_universe_id(&["collection", "list"]));

    let linked = ModuleLinker::new(Arc::new(ProjectUniverse::new()), interfaces)
        .link(root_id.clone(), &resolved)
        .expect("root aliases and source owners should link");
    for (name, owner) in aliases {
        assert_eq!(
            linked.modules[&root_id].interface.getter_route(name).and_then(|r| r.symbol()),
            Some(&SymbolId {
                module: owner,
                name: name.into(),
            }),
            "root convenience lookup must preserve its source-owner identity"
        );
    }
}

/// BCAT-09 — A Universe module's source declarations are private until source exports them.
#[test]
fn bcat_09_non_root_source_declarations_are_not_implicitly_exported() {
    let provider = UniverseSourceProvider::new();
    let iface = provider
        .load_interface(&make_universe_id(&["collection", "range"]))
        .expect("canonical range interface");

    assert!(iface.declarations.contains_key("RangeIter"), "source declaration must remain discoverable");
    assert!(
        iface.getter_route("RangeIter").is_none(),
        "universe.collection.range::RangeIter is not public without an ordinary source export"
    );
}
