use telos_ast::parser::parse;
use telos_modules::{
    ImportSurface, InterfaceBuilder, InterfaceError, ModuleBindingAccess, ModuleBindingSemantics, ModuleComponent, ModuleId, ModuleKind, ModulePath,
    UnlinkedModuleRouteTarget,
};

fn make_test_id(name: &str) -> ModuleId {
    ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]))
}

/// IFACE-01 — Declaration becomes exportable
#[test]
fn iface_01_declaration_becomes_exportable() {
    let id = make_test_id("test_mod");
    let src = "class Foo {}\nexport Foo\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty());

    let iface = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program).expect("build interface");
    assert!(iface.declarations.contains_key("Foo"));
    assert_eq!(
        iface.getter_route("Foo").map(|e| &e.target),
        Some(&UnlinkedModuleRouteTarget::LocalBinding {
            name: "Foo".into(),
            semantics: ModuleBindingSemantics::Declaration,
            access: ModuleBindingAccess::Get,
        })
    );
}

/// IFACE-02 — Module-import binding collision with declaration is rejected
#[test]
fn iface_02_module_import_declaration_collision_rejected() {
    let id = make_test_id("test_mod");
    let src = "import other\nlet other = 1\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty());

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program);
    assert!(
        matches!(result, Err(InterfaceError::DuplicateBinding { ref name, .. }) if name == "other"),
        "expected DuplicateBinding for 'other', got {:?}",
        result
    );
}

/// IFACE-03 — Selective import items appear in namespace but not in exports unless re-exported
#[test]
fn iface_03_selective_import_not_in_exports_or_declarations() {
    let id = make_test_id("test_mod");
    let src = "from other import Foo\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty());

    let iface = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program).expect("build interface");
    assert_eq!(iface.imports.len(), 1);
    assert!(matches!(iface.imports[0], ImportSurface::Selective(_)));
    assert!(iface.routes.is_empty());
    assert!(!iface.declarations.contains_key("Foo"));
}

/// IFACE-04 — expose on a non-package module is rejected
#[test]
fn iface_04_expose_on_non_package_rejected() {
    let id = make_test_id("test_mod");
    let src = "expose .child\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty());

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program);
    assert!(
        matches!(result, Err(InterfaceError::ExposeOutsidePackage(_))),
        "expected ExposeOutsidePackage, got {:?}",
        result
    );
}

/// IFACE-05 — expose on a Package accumulates exposed_children
#[test]
fn iface_05_expose_on_package_accumulates_children() {
    let id = make_test_id("test_pkg");
    let src = "expose .alpha\nexpose .beta\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty());

    let iface = InterfaceBuilder::build(id, ModuleKind::Package, &parse_result.program).expect("build interface");
    let alpha = ModuleComponent::from_identifier("alpha").unwrap();
    let beta = ModuleComponent::from_identifier("beta").unwrap();
    assert!(iface.exposed_children.contains(&alpha));
    assert!(iface.exposed_children.contains(&beta));
    assert_eq!(iface.exposed_children.len(), 2);
}

/// IFACE-06 — Re-export produces export surface with ReExport target
#[test]
fn iface_06_reexport_produces_reexport_target() {
    let id = make_test_id("test_mod");
    let src = "export Foo from other\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty());

    let iface = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program).expect("build interface");
    let export_foo = iface.getter_route("Foo").expect("Foo export exists");
    match &export_foo.target {
        UnlinkedModuleRouteTarget::ReExport { remote, .. } => {
            assert_eq!(remote.name(), Some("Foo"));
        }
        other => panic!("expected ReExport target, got {:?}", other),
    }
    assert!(iface.imports.iter().any(|imp| matches!(imp, ImportSurface::ReExport(_))));
}

/// IFACE-07 — Duplicate export name is rejected
#[test]
fn iface_07_duplicate_export_rejected() {
    let id = make_test_id("test_mod");
    let src = "class Foo {}\nclass Bar {}\nexport Foo\nexport Foo\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty());

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program);
    assert!(
        matches!(result, Err(InterfaceError::DuplicateExportRoute { ref selector, .. }) if selector == "Foo"),
        "expected DuplicateExportRoute for 'Foo', got {:?}",
        result
    );
}

/// IFACE-08 — Export of undeclared name is rejected
#[test]
fn iface_08_export_undeclared_rejected() {
    let id = make_test_id("test_mod");
    let src = "export GhostName\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty());

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program);
    assert!(
        matches!(result, Err(InterfaceError::UnknownExport { ref name, .. }) if name == "GhostName"),
        "expected UnknownExport for 'GhostName', got {:?}",
        result
    );
}

/// IFACE-09 — Data declaration becomes exportable
#[test]
fn iface_09_data_becomes_exportable() {
    let id = make_test_id("test_mod");
    let src = "data Option {\n    Some(_ value: Object)\n    None\n}\nexport Option\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty(), "parse errors: {:?}", parse_result.errors);

    let iface = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program).expect("build interface");
    assert!(iface.declarations.contains_key("Option"));
    assert_eq!(
        iface.getter_route("Option").map(|e| &e.target),
        Some(&UnlinkedModuleRouteTarget::LocalBinding {
            name: "Option".into(),
            semantics: ModuleBindingSemantics::Declaration,
            access: ModuleBindingAccess::Get,
        })
    );
}

/// IFACE-10 — Duplicate class and data Getter selector is rejected
#[test]
fn iface_10_data_and_class_duplicate_name_rejected() {
    let id = make_test_id("test_mod");
    let src = "class Option {}\ndata Option {\n    None\n}\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty(), "parse errors: {:?}", parse_result.errors);

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program);
    assert!(
        matches!(result, Err(InterfaceError::DuplicateBehaviorSelector { ref selector, .. }) if selector == "Option"),
        "expected an exact Getter selector collision for 'Option', got {:?}",
        result
    );
}

#[test]
fn iface_trait_declaration_is_exportable() {
    let id = make_test_id("trait_mod");
    let parsed = parse("trait Display {\n  render() -> String\n}\nexport Display\n", 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);

    let iface = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program).expect("build interface");
    assert!(iface.declarations.contains_key("Display"));
    assert_eq!(
        iface.getter_route("Display").map(|export| &export.target),
        Some(&UnlinkedModuleRouteTarget::LocalBinding {
            name: "Display".into(),
            semantics: ModuleBindingSemantics::Declaration,
            access: ModuleBindingAccess::Get,
        })
    );
}

#[test]
fn iface_trait_can_be_named_by_a_selective_import() {
    let id = make_test_id("trait_importer");
    let parsed = parse("from contracts import Display\n", 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);

    let iface = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program).expect("build interface");
    assert!(matches!(iface.imports.first(), Some(ImportSurface::Selective(_))));
}

#[test]
fn iface_trait_collides_with_other_named_declaration() {
    let id = make_test_id("trait_collision");
    let parsed = parse("trait Display {}\nclass Display {}\n", 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program);
    assert!(matches!(result, Err(InterfaceError::DuplicateBehaviorSelector { ref selector, .. }) if selector == "Display"));
}

#[test]
fn module_behavior_exact_selector_collision_is_rejected() {
    let id = make_test_id("selector_collision");
    let parsed = parse("class Foo {}\nfn Foo -> Int { 1 }\n", 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program);
    assert!(
        matches!(result, Err(InterfaceError::DuplicateBehaviorSelector { ref selector, .. }) if selector == "Foo"),
        "expected an exact Getter selector collision, got {:?}",
        result
    );
}

#[test]
fn distinct_same_base_selectors_and_binding_method_coexist() {
    let id = make_test_id("same_base_routes");
    let parsed = parse(
        "class Foo {}\nfn Foo(_ value: Int) -> Int { value }\nlet parse = 1\nfn parse(_ value: Int) -> Int { value }\nexport Foo\nexport Foo(_)\nexport parse\nexport parse(_)\n",
        0,
    );
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);

    let interface = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program).expect("distinct selectors coexist");
    assert!(interface.getter_route("Foo").is_some());
    assert!(
        interface
            .route(&telos_common::selector::Selector::method("Foo", [telos_common::selector::SelectorSlot::Positional]).unwrap())
            .is_some()
    );
    assert!(interface.getter_route("parse").is_some());
    assert!(
        interface
            .route(&telos_common::selector::Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap())
            .is_some()
    );
}

#[test]
fn mutable_binding_setter_collision_is_rejected_by_exact_selector() {
    let id = make_test_id("setter_collision");
    let parsed = parse("let mut value = 1\nfn value=(_ next: Int) -> Unit { }\n", 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program);
    assert!(
        matches!(result, Err(InterfaceError::DuplicateBehaviorSelector { ref selector, .. }) if selector == "value=(_)"),
        "expected an exact Setter selector collision, got {:?}",
        result
    );
}

#[test]
fn function_parameter_types_do_not_create_distinct_selectors() {
    let id = make_test_id("typed_overload_entry");
    let parsed = parse(
        "export fn parse(_ value: Int) -> Int { value }\nexport fn parse(_ value: Bool) -> Bool { value }\n",
        0,
    );
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);

    let contributions = telos_modules::module_source_contributions(&parsed.program);
    let selector = telos_common::selector::Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    assert!(contributions.collisions.is_empty());
    assert_eq!(contributions.callable_candidates(&selector).count(), 2);
    let interface = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program).expect("typed arms share one public route");
    assert_eq!(interface.routes.len(), 1);
    assert_eq!(
        &interface.route(&selector).expect("exact public route").target,
        &UnlinkedModuleRouteTarget::LocalFunction { selector }
    );
}

#[test]
fn source_contribution_classifier_covers_declarations_bindings_functions_and_exposures() {
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_modules::{ModuleSourceContributionKind, module_source_contributions};

    let parsed = parse(
        "expose .child\nclass Foo {}\ndata Point(x: Int, y: Int)\ntrait Render {}\ntype UserId = Int\nlet value = 1\nlet mut count = 0\nconst limit = 42\nfn parse(_ text: Int) -> Int { text }\n",
        0,
    );
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);

    let contributions = module_source_contributions(&parsed.program);
    assert!(contributions.collisions.is_empty());
    assert!(contributions.invalid_functions.is_empty());
    let routes = contributions
        .routes()
        .map(|contribution| contribution.selector.as_ref().unwrap().encode())
        .collect::<std::collections::BTreeSet<_>>();
    let expected = [
        Selector::getter("Foo").unwrap().encode(),
        Selector::getter("Point").unwrap().encode(),
        Selector::getter("Render").unwrap().encode(),
        Selector::getter("UserId").unwrap().encode(),
        Selector::getter("value").unwrap().encode(),
        Selector::getter("count").unwrap().encode(),
        Selector::setter("count").unwrap().encode(),
        Selector::getter("limit").unwrap().encode(),
        Selector::method("parse", [SelectorSlot::Positional]).unwrap().encode(),
    ]
    .into_iter()
    .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(routes, expected);
    assert!(contributions.contributions().iter().any(|contribution| {
        matches!(contribution.kind, ModuleSourceContributionKind::ChildModuleExposure { ref name } if name.as_ref() == "child")
            && contribution.selector.is_none()
    }));
}

#[test]
fn iface_11_type_alias_is_declaration_and_exportable() {
    let id = make_test_id("test_mod");
    let src = "type UserId = Int\nexport UserId\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty(), "parse errors: {:?}", parse_result.errors);

    let iface = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program).expect("build interface");
    assert!(iface.declarations.contains_key("UserId"));
    assert_eq!(
        iface.getter_route("UserId").map(|e| &e.target),
        Some(&UnlinkedModuleRouteTarget::LocalBinding {
            name: "UserId".into(),
            semantics: ModuleBindingSemantics::Declaration,
            access: ModuleBindingAccess::Get,
        })
    );
}

#[test]
fn iface_12_type_alias_collides_with_class() {
    let id = make_test_id("test_mod");
    let src = "class UserId {}\ntype UserId = Int\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty(), "parse errors: {:?}", parse_result.errors);

    let result = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program);
    assert!(matches!(result, Err(InterfaceError::DuplicateBehaviorSelector { ref selector, .. }) if selector == "UserId"));
}

#[test]
fn iface_13_reexport_overloaded_selectors_from_distinct_sources() {
    let id = make_test_id("test_mod");
    let src = "export fromIndex(_) from .sequential\nexport fromIndex(_, _) from .indexed\n";
    let parse_result = parse(src, 0);
    assert!(parse_result.errors.is_empty(), "parse errors: {:?}", parse_result.errors);

    let iface = InterfaceBuilder::build(id, ModuleKind::Module, &parse_result.program).expect("overloaded re-exports should succeed");
    let selectors: Vec<String> = iface.routes.keys().map(|s| s.encode()).collect();
    assert_eq!(selectors.len(), 2, "expected 2 distinct routes, got {selectors:?}");
}
