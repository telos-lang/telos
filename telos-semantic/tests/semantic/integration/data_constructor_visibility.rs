use std::collections::BTreeMap;
use std::sync::Arc;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::interface::LinkedModuleInterface;
use telos_modules::linker::{GlobalBindingId, ImportBindingId, LinkedModule, LinkedProgram, LinkedReadSpec, ModuleBindingLayout, SymbolId};
use telos_modules::metadata::ModuleMetadata;
use telos_modules::project::ProjectUniverse;
use telos_modules::source::{ModuleKind, ParsedModuleUnit};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::{SemanticWorkspaceInput, analyze_workspace};

fn component(name: &str) -> ModuleComponent {
    ModuleComponent::from_identifier(name).expect("valid module component")
}

fn module(project: u32, path: &[&str]) -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(project),
        ModulePath::from_components(path.iter().map(|part| component(part)).collect::<Vec<_>>()),
    )
}

#[allow(clippy::too_many_arguments)]
fn analyze_imported_constructor(
    data_project: u32,
    data_path: &[&str],
    data_kind: ModuleKind,
    consumer_project: u32,
    consumer_path: &[&str],
    package_paths: &[(u32, &[&str], ModuleKind)],
    declaration: &str,
    reexport: bool,
) -> telos_semantic::SemanticAnalysis {
    let data_module = module(data_project, data_path);
    let consumer_module = module(consumer_project, consumer_path);
    let mut sources = BTreeMap::new();
    let mut linked_modules = BTreeMap::new();

    for (project, path, kind) in package_paths {
        let package_module = module(*project, path);
        let source: Arc<str> = Arc::from("");
        let program = Arc::new(telos_ast::parse(&source, 0).program);
        sources.insert(
            package_module.clone(),
            Arc::new(ParsedModuleUnit::new(package_module.clone(), *kind, None, source, program)),
        );
        linked_modules.insert(
            package_module.clone(),
            LinkedModule {
                interface: LinkedModuleInterface {
                    module: package_module,
                    kind: *kind,
                    routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
                    metadata: ModuleMetadata::default(),
                },
                bindings: ModuleBindingLayout::default(),
                linked_reads: Vec::new(),
                runtime_dependencies: Vec::new(),
            },
        );
    }

    let data_source: Arc<str> = Arc::from(format!("{declaration}\nexport Secret\n"));
    let data_program = Arc::new(telos_ast::parse(&data_source, 0).program);
    sources.insert(
        data_module.clone(),
        Arc::new(ParsedModuleUnit::new(data_module.clone(), data_kind, None, data_source, data_program)),
    );
    linked_modules.insert(
        data_module.clone(),
        LinkedModule {
            interface: LinkedModuleInterface {
                module: data_module.clone(),
                kind: data_kind,
                routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(
                    "Secret".into(),
                    crate::route_fixture::binding_getter(
                        "Secret",
                        SymbolId {
                            module: data_module.clone(),
                            name: "Secret".into(),
                        },
                        telos_modules::interface::ModuleBindingSemantics::Declaration,
                        Default::default(),
                    ),
                )]))),
                metadata: ModuleMetadata::default(),
            },
            bindings: ModuleBindingLayout {
                local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("Secret".into(), GlobalBindingId(0))])),
                imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
                import_writes: Default::default(),
            },
            linked_reads: Vec::new(),
            runtime_dependencies: Vec::new(),
        },
    );

    let import_path = data_path.join(".");
    let reexport_source = if reexport { "export Secret\n" } else { "" };
    let consumer_source: Arc<str> = Arc::from(format!(
        "import {import_path}.Secret\n{reexport_source}class Caller {{ Self.make() -> Secret {{ Secret(42) }} }}\n"
    ));
    let consumer_program = Arc::new(telos_ast::parse(&consumer_source, 0).program);
    sources.insert(
        consumer_module.clone(),
        Arc::new(ParsedModuleUnit::new(
            consumer_module.clone(),
            ModuleKind::Module,
            None,
            consumer_source,
            consumer_program,
        )),
    );
    linked_modules.insert(
        consumer_module.clone(),
        LinkedModule {
            interface: LinkedModuleInterface {
                module: consumer_module.clone(),
                kind: ModuleKind::Module,
                routes: crate::route_fixture::getter_routes(if reexport {
                    telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(
                        "Secret".into(),
                        crate::route_fixture::binding_getter(
                            "Secret",
                            SymbolId {
                                module: module(data_project, data_path),
                                name: "Secret".into(),
                            },
                            telos_modules::interface::ModuleBindingSemantics::Declaration,
                            Default::default(),
                        ),
                    )]))
                } else {
                    telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())
                }),
                metadata: ModuleMetadata::default(),
            },
            bindings: ModuleBindingLayout {
                local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
                imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("Secret".into(), ImportBindingId(0))])),
                import_writes: Default::default(),
            },
            linked_reads: vec![LinkedReadSpec::Binding(SymbolId {
                module: data_module,
                name: "Secret".into(),
            })],
            runtime_dependencies: vec![module(data_project, data_path)],
        },
    );

    let linked = Arc::new(LinkedProgram {
        universe: Arc::new(ProjectUniverse::new()),
        modules: telos_modules::authority::ModuleAuthorityMap::Source(linked_modules),
        graphs: telos_modules::graph::ModuleGraphs::default(),
        entry: consumer_module,
        initialization_order: sources.keys().cloned().collect(),
    });
    analyze_workspace(SemanticWorkspaceInput::new(linked, sources, 1)).expect("semantic test analysis should succeed")
}

#[test]
fn package_constructor_access_uses_canonical_topology() {
    let analysis = analyze_imported_constructor(
        1,
        &["pkg", "model"],
        ModuleKind::Module,
        1,
        &["pkg", "client"],
        &[(1, &["pkg"], ModuleKind::Package)],
        "data Secret package(_ value: Int)",
        false,
    );
    assert!(
        !analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
        "same-package construction should be allowed: {:?}",
        analysis.snapshot.diagnostics
    );
}

#[test]
fn module_constructor_access_requires_the_exact_defining_module() {
    let same_module = telos_modules::identity::ModuleId::universe_root();
    let source: Arc<str> = Arc::from("data Secret module(_ value: Int)\nclass Caller { Self.make() -> Secret { Secret(42) } }\n");
    let parsed = telos_ast::parse(&source, 0);
    let same_analysis = telos_semantic::analyze_single_module(same_module, source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    assert!(
        !same_analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
        "same-module construction should be allowed: {:?}",
        same_analysis.snapshot.diagnostics
    );

    let other_analysis = analyze_imported_constructor(1, &["api"], ModuleKind::Module, 1, &["client"], &[], "data Secret module(_ value: Int)", false);
    assert!(
        other_analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
        "other-module construction should be denied: {:?}",
        other_analysis.snapshot.diagnostics
    );
}

#[test]
fn private_constructor_access_requires_the_exact_declaring_owner() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from("data Secret private(_ value: Int)\nclass Caller { Self.make() -> Secret { Secret(42) } }\n");
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);

    let analysis = telos_semantic::analyze_single_module(module, source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    assert!(
        analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
        "a different declaration in the same module must not call a private data constructor: {:?}",
        analysis.snapshot.diagnostics
    );
}

#[test]
fn package_constructor_access_rejects_nested_and_sibling_packages() {
    for (consumer_path, packages) in [
        (
            &["pkg", "nested", "client"][..],
            vec![(1, &["pkg"][..], ModuleKind::Package), (1, &["pkg", "nested"][..], ModuleKind::Package)],
        ),
        (
            &["other", "client"][..],
            vec![(1, &["pkg"][..], ModuleKind::Package), (1, &["other"][..], ModuleKind::Package)],
        ),
    ] {
        let analysis = analyze_imported_constructor(
            1,
            &["pkg", "model"],
            ModuleKind::Module,
            1,
            consumer_path,
            &packages,
            "data Secret package(_ value: Int)",
            false,
        );
        assert!(
            analysis
                .snapshot
                .all_diagnostics()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
            "package boundary should deny {:?}: {:?}",
            consumer_path,
            analysis.snapshot.diagnostics
        );
    }
}

#[test]
fn internal_constructor_access_requires_the_same_project_identity() {
    let same_project = analyze_imported_constructor(
        1,
        &["api"],
        ModuleKind::Module,
        1,
        &["client"],
        &[],
        "data Secret internal(_ value: Int)",
        false,
    );
    assert!(
        !same_project
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
        "same-project construction should be allowed: {:?}",
        same_project.snapshot.diagnostics
    );

    let other_project = analyze_imported_constructor(
        1,
        &["api"],
        ModuleKind::Module,
        2,
        &["client"],
        &[],
        "data Secret internal(_ value: Int)",
        false,
    );
    assert!(
        other_project
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
        "other-project construction should be denied: {:?}",
        other_project.snapshot.diagnostics
    );
}

#[test]
fn explicit_initializer_access_uses_the_declaring_project_after_import() {
    for (consumer, allowed) in [(1, true), (2, false)] {
        let analysis = analyze_imported_constructor(
            1,
            &["api"],
            ModuleKind::Module,
            consumer,
            &["client"],
            &[],
            "class Secret { internal init Self(_ value: Int) {} }",
            false,
        );
        let inaccessible = analysis
            .snapshot
            .all_diagnostics()
            .filter(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible)
            .count();
        assert_eq!(inaccessible, usize::from(!allowed), "{:?}", analysis.snapshot.diagnostics);
        assert_eq!(analysis.snapshot.has_errors(), !allowed, "{:?}", analysis.snapshot.diagnostics);
    }
}

#[test]
fn explicit_initializer_access_preserves_private_owner_authority() {
    let source: Arc<str> = Arc::from(
        r#"
class Secret {
  private init Self(_ value: Int) {}
  Self.make() -> Secret { Secret(1) }
}
class Stranger {
  Self.make() -> Secret { Secret(2) }
}
"#,
    );
    let program = telos_ast::parse_source(&source, 0).unwrap();
    let analysis = telos_semantic::analyze_single_module(ModuleId::universe_root(), source.clone(), Arc::new(program)).unwrap();
    let inaccessible = analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible)
        .map(|diagnostic| &source[diagnostic.primary_range.start..diagnostic.primary_range.end])
        .collect::<Vec<_>>();
    assert_eq!(inaccessible, ["Secret(2)"], "{:?}", analysis.snapshot.diagnostics);
}

#[test]
fn explicit_initializer_access_checks_the_selected_parent_factory() {
    let source: Arc<str> = Arc::from(
        r#"
base class Parent {
  private init Self(_ value: Int) {}
  protected init Self.shared() {}
}
class Child is Parent {
  init Self() { super.shared() }
  init Self(_ value: Int) { super(value) }
}
"#,
    );
    let program = telos_ast::parse_source(&source, 0).unwrap();
    let analysis = telos_semantic::analyze_single_module(ModuleId::universe_root(), source.clone(), Arc::new(program)).unwrap();
    let inaccessible = analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible)
        .map(|diagnostic| &source[diagnostic.primary_range.start..diagnostic.primary_range.end])
        .collect::<Vec<_>>();
    assert_eq!(inaccessible, ["super(value)"], "{:?}", analysis.snapshot.diagnostics);
}

#[test]
fn reexported_data_name_does_not_widen_constructor_access() {
    let analysis = analyze_imported_constructor(1, &["api"], ModuleKind::Module, 1, &["facade"], &[], "data Secret private(_ value: Int)", true);
    assert!(
        analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::MemberInaccessible),
        "re-exported name must not widen constructor access: {:?}",
        analysis.snapshot.diagnostics
    );
}
