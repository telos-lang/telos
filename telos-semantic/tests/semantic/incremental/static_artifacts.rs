//! Incremental static artifact and constant dependency verification (P8.T11 / G11).

use super::support::single_module_input;
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::interface::LinkedModuleInterface;
use telos_modules::linker::SymbolId;
use telos_modules::linker::{GlobalBindingId, ImportBindingId, LinkedModule, LinkedProgram, LinkedReadSpec, ModuleBindingLayout};
use telos_modules::project::ProjectUniverse;
use telos_modules::source::{ModuleKind, ParsedModuleUnit};
use telos_semantic::SemanticWorkspaceSession;
use telos_semantic::static_constant::StaticConstantId;
use telos_semantic::static_value::{StaticInt, StaticValueData};
use telos_semantic::workspace::SemanticWorkspaceInput;

struct ModulePair {
    #[allow(dead_code)]
    provider: ModuleId,
    consumer: ModuleId,
}

fn artifact_input(provider_source: &str, consumer_source: &str, generation: u64) -> (SemanticWorkspaceInput, ModulePair) {
    let project = ResolvedProjectId::from_raw(88);
    let module_id = |name: &str| ModuleId::resolved(project, ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]));
    let provider = module_id("provider");
    let consumer = module_id("consumer");
    let provider_src: Arc<str> = Arc::from(provider_source);
    let consumer_src: Arc<str> = Arc::from(consumer_source);
    let provider_prog = Arc::new(telos_ast::parse(&provider_src, 0).program);
    let consumer_prog = Arc::new(telos_ast::parse(&consumer_src, 0).program);
    let sources = BTreeMap::from([
        (
            provider.clone(),
            Arc::new(ParsedModuleUnit::new(provider.clone(), ModuleKind::Module, None, provider_src, provider_prog)),
        ),
        (
            consumer.clone(),
            Arc::new(ParsedModuleUnit::new(consumer.clone(), ModuleKind::Module, None, consumer_src, consumer_prog)),
        ),
    ]);
    let symbol = SymbolId {
        module: provider.clone(),
        name: "exported_const".into(),
    };
    let export = crate::route_fixture::binding_getter(
        "exported_const",
        symbol.clone(),
        telos_modules::interface::ModuleBindingSemantics::StaticConstant,
        Default::default(),
    );
    let provider_linked = LinkedModule {
        interface: LinkedModuleInterface {
            module: provider.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(
                "exported_const".into(),
                export,
            )]))),
            metadata: Default::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("exported_const".into(), GlobalBindingId(0))])),
            imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            import_writes: Default::default(),
        },
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };
    let consumer_linked = LinkedModule {
        interface: LinkedModuleInterface {
            module: consumer.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
            metadata: Default::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("imported_const".into(), ImportBindingId(0))])),
            import_writes: Default::default(),
        },
        linked_reads: vec![LinkedReadSpec::Binding(symbol)],
        runtime_dependencies: vec![provider.clone()],
    };
    let program = LinkedProgram {
        universe: Arc::new(ProjectUniverse::new()),
        modules: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([
            (provider.clone(), provider_linked),
            (consumer.clone(), consumer_linked),
        ])),
        graphs: Default::default(),
        entry: consumer.clone(),
        initialization_order: vec![provider.clone(), consumer.clone()],
    };
    (
        SemanticWorkspaceInput::new(Arc::new(program), sources, generation),
        ModulePair { provider, consumer },
    )
}

#[test]
fn exported_const_value_change_invalidates_importer() {
    let mut session = SemanticWorkspaceSession::new();
    let consumer_src = "from provider import exported_const as imported_const\nconst Derived: Int = imported_const + 2\n";

    // 1. Initial provider definition: 10
    let (input1, pair) = artifact_input("const exported_const: Int = 10\nexport exported_const\n", consumer_src, 1);
    let snap1 = session.update(input1).expect("update 1").snapshot;
    let derived_id = StaticConstantId::new(pair.consumer.clone(), "Derived");
    let prod1 = snap1.static_constant(&derived_id).cloned().expect("Derived rev 1");
    assert!(prod1.is_successful());
    let val1 = snap1.static_values().get(prod1.value().unwrap()).unwrap();
    assert_eq!(val1, &StaticValueData::Int(StaticInt::Small(12)));

    // 2. Provider value changes: 10 -> 25 (type is still Int)
    let (input2, _) = artifact_input("const exported_const: Int = 25\nexport exported_const\n", consumer_src, 2);
    let snap2 = session.update(input2).expect("update 2").snapshot;
    let prod2 = snap2.static_constant(&derived_id).cloned().expect("Derived rev 2");
    assert!(prod2.is_successful());
    assert!(!Arc::ptr_eq(&prod1, &prod2), "consumer must be invalidated when provider value changes");
    let val2 = snap2.static_values().get(prod2.value().unwrap()).unwrap();
    assert_eq!(val2, &StaticValueData::Int(StaticInt::Small(27)));

    // 3. Initializer changes but reduced value unchanged: 25 -> 20 + 5
    let (input3, _) = artifact_input("const exported_const: Int = 20 + 5\nexport exported_const\n", consumer_src, 3);
    let snap3 = session.update(input3).expect("update 3").snapshot;
    let prod3 = snap3.static_constant(&derived_id).cloned().expect("Derived rev 3");
    assert!(prod3.is_successful());
    let val3 = snap3.static_values().get(prod3.value().unwrap()).unwrap();
    assert_eq!(val3, &StaticValueData::Int(StaticInt::Small(27)));
    assert_eq!(prod2.value().unwrap(), prod3.value().unwrap(), "same reduced value retains value identity");

    // 4. Change unrelated private const: importer is reused
    let (input4, _) = artifact_input(
        "const exported_const: Int = 20 + 5\nconst private_const: Int = 999\nexport exported_const\n",
        consumer_src,
        4,
    );
    let snap4 = session.update(input4).expect("update 4").snapshot;
    let prod4 = snap4.static_constant(&derived_id).cloned().expect("Derived rev 4");
    assert!(prod4.is_successful());
    assert_eq!(prod3.value().unwrap(), prod4.value().unwrap());
}

#[test]
fn static_type_application_refreshes_when_same_typed_constant_changes() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(104),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("static_choice").unwrap()]),
    );
    let source_true = r#"
data Input()
data FirstChoice()
data SecondChoice()

const choose: Bool = true

type Pick<T: Type>: Type {
  if choose { return FirstChoice }
  return SecondChoice
}

let result: Pick<Input> = FirstChoice()
"#;
    let source_false = source_true.replace("const choose: Bool = true", "const choose: Bool = false");

    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source_true, 1))
        .expect("first semantic update should succeed");
    assert!(!first.snapshot.has_errors(), "first revision diagnostics: {:?}", first.snapshot.diagnostics);

    let second = incremental
        .update(single_module_input(module.clone(), &source_false, 2))
        .expect("second semantic update should succeed");
    assert!(
        second.snapshot.has_errors(),
        "changing choose to false must make the unchanged initializer mismatch"
    );
    let incremental_diagnostics = second.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(
        incremental_diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::BindingInitializerMismatch),
        "the false branch must select SecondChoice and reject FirstChoice(): {:?}",
        incremental_diagnostics
    );

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), &source_false, 1))
        .expect("cold semantic update should succeed");
    assert!(cold_final.snapshot.has_errors(), "cold false revision must report the same mismatch");
    let cold_diagnostics = cold_final.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert_eq!(
        incremental_diagnostics, cold_diagnostics,
        "incremental type application diagnostics must match cold analysis"
    );
}

#[test]
fn nested_static_definition_body_change_invalidates_outer_application() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(105),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("nested_static").unwrap()]),
    );
    let source_first = r#"
data Input()
data First()
data Second()

type Inner<T: Type>: Type {
  return First
}

type Outer<T: Type>: Type {
  return Inner<T>
}

let selected: Outer<Input> = First()
"#;
    let source_second = source_first.replace("  return First\n}", "  return Second\n}");

    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source_first, 1))
        .expect("initial nested resolver update should succeed");
    assert!(!first.snapshot.has_errors(), "initial diagnostics: {:?}", first.snapshot.diagnostics);

    let second = incremental
        .update(single_module_input(module.clone(), &source_second, 2))
        .expect("nested resolver body update should succeed");
    let incremental_diagnostics = second.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(
        incremental_diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::BindingInitializerMismatch),
        "changing Inner's body must invalidate Outer<Input> and reject the unchanged First() initializer: {incremental_diagnostics:#?}"
    );

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module, &source_second, 1))
        .expect("cold nested resolver update should succeed");
    let cold_diagnostics = cold_final.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert_eq!(
        incremental_diagnostics, cold_diagnostics,
        "incremental nested static-application diagnostics must match cold analysis"
    );
}
