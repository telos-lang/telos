//! Regression coverage for DB-owned hierarchy, declaration-surface, and callable-signature queries.

use std::collections::BTreeMap;
use std::sync::Arc;
use telos_common::selector::{Selector, SelectorSlot};
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::interface::LinkedModuleInterface;
use telos_modules::linker::{LinkedModule, LinkedProgram, ModuleBindingLayout};
use telos_modules::metadata::ModuleMetadata;
use telos_modules::source::ModuleKind;
use telos_native_meta::UniverseKey;
use telos_semantic::db::{
    CallableBodyQuery, CancellationToken, DeclarationSurfaceQuery, FormalQueryInputs, QueryBudget, QueryKey, query_callable_body_with_formal_inputs,
    query_declaration_surface,
};
use telos_semantic::declarations::{DeclarationTypeInfo, bootstrap_universe_declarations};
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::source::ParsedModuleUnit;
use telos_semantic::type_alias::TypeAliasTable;
use telos_semantic::types::annotation::SimpleTypeResolver;
use telos_semantic::types::id::KindId;
use telos_semantic::types::relation::MapTypeHierarchy;
use telos_semantic::types::store::TypeStore;
use telos_semantic::workspace::SemanticWorkspaceInput;

fn module_id() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    )
}

fn single_module_input(module: ModuleId, source_code: &str, generation: u64) -> SemanticWorkspaceInput {
    let program = Arc::new(telos_ast::parse_source(source_code, 0).expect("query ownership fixture must parse cleanly"));

    let linked_module = LinkedModule {
        interface: LinkedModuleInterface {
            module: module.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout::default(),
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };

    let mut modules = BTreeMap::new();
    modules.insert(module.clone(), linked_module);

    let linked = Arc::new(LinkedProgram {
        universe: Arc::new(telos_modules::project::ProjectUniverse::new()),
        modules: modules.into(),
        graphs: telos_modules::graph::ModuleGraphs::default(),
        entry: module.clone(),
        initialization_order: vec![module.clone()],
    });

    let mut sources = BTreeMap::new();
    sources.insert(
        module.clone(),
        Arc::new(ParsedModuleUnit::new(module, ModuleKind::Module, None, Arc::from(source_code), program)),
    );

    SemanticWorkspaceInput::new(linked, sources, generation)
}

fn dependency_keys(session: &SemanticWorkspaceSession, key: &QueryKey) -> Vec<QueryKey> {
    session
        .db()
        .index()
        .dependencies_of(key)
        .map(|dependencies| dependencies.iter())
        .into_iter()
        .flatten()
        .map(|edge| edge.dependency.clone())
        .collect()
}

#[test]
fn formal_products_are_query_owned_and_record_prerequisites() {
    let module = module_id();
    let source = r#"
base class Base {}

class Child is Base {
  Self.identity(_ value: Int) -> Int { value }
}

"#;
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let child = DeclarationId::new(module.clone(), "Child".into());
    let hierarchy_key = QueryKey::HierarchyEdge(child.clone());
    let surface_key = QueryKey::DeclarationSurface(child.clone());
    let selector = Selector::method("identity", [SelectorSlot::Positional]).unwrap();
    let callable = CallableId::new(child.clone(), selector, DispatchSide::Class);
    let signature_key = QueryKey::CallableSignature(callable.clone());

    let hierarchy = session
        .db()
        .product(&hierarchy_key)
        .and_then(|product| product.as_hierarchy_edge())
        .expect("hierarchy query product");
    assert_eq!(hierarchy.class_decl, child);
    assert_eq!(hierarchy.super_decl.as_ref().map(|decl| decl.name.as_ref()), Some("Base"));

    let hierarchy_dependencies = dependency_keys(&session, &hierarchy_key);
    assert!(
        !hierarchy_dependencies.contains(&QueryKey::ParsedModule(module.clone())),
        "hierarchy source syntax is a direct query input, not a whole-module product dependency"
    );
    assert!(
        !hierarchy_dependencies.contains(&QueryKey::LinkedInterface(module.clone())),
        "hierarchy edge must not use owner linked interface as its only semantic dependency: {hierarchy_dependencies:?}"
    );
    assert!(
        hierarchy_dependencies.contains(&QueryKey::LinkedName(module.clone(), "Base".into())),
        "hierarchy edge must retain exact superclass-name dependency: {hierarchy_dependencies:?}"
    );
    assert!(
        hierarchy_dependencies.contains(&QueryKey::DeclarationShell(DeclarationId::new(module.clone(), "Base".into()))),
        "hierarchy edge must retain resolved superclass shell dependency: {hierarchy_dependencies:?}"
    );

    let surface = session
        .db()
        .product(&surface_key)
        .and_then(|product| product.as_declaration_surface())
        .expect("declaration-surface query product");
    assert!(surface.get_callable(DispatchSide::Class, &callable.selector).is_some());

    let surface_dependencies = dependency_keys(&session, &surface_key);
    assert!(
        !surface_dependencies.contains(&QueryKey::ParsedModule(module.clone())),
        "declaration syntax is a direct query input so body-only parse changes do not invalidate the surface"
    );
    assert!(
        !surface_dependencies.contains(&QueryKey::LinkedInterface(module)),
        "declaration surface may require current linker state but must not retain it as a coarse consumer edge"
    );
    assert!(surface_dependencies.contains(&QueryKey::DeclarationShell(child.clone())));
    assert!(
        !surface_dependencies.contains(&surface_key),
        "declaration surface must never record itself as a dependency"
    );

    let signature = session
        .db()
        .product(&signature_key)
        .and_then(|product| product.as_callable_signature())
        .expect("callable-signature query product");
    assert_eq!(signature.callable, callable);
    assert_eq!(signature.parameter_count(), 1);
    assert!(signature.generics.is_none());

    let signature_dependencies = dependency_keys(&session, &signature_key);
    assert!(
        !signature_dependencies.contains(&surface_key),
        "callable signature is declaration-owned and must not depend on its dispatch projection"
    );
    assert!(
        !signature_dependencies.contains(&QueryKey::LinkedInterface(child.module.clone())),
        "callable signature must not retain its linked interface precondition as a coarse dependency"
    );
}

#[test]
fn transparent_alias_shell_records_complete_alias_dependency_edge() {
    let module = module_id();
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module.clone(), "type Base = Int\ntype Derived = Base\n", 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let base = DeclarationId::new(module.clone(), "Base".into());
    let derived = DeclarationId::new(module, "Derived".into());
    let key = QueryKey::DeclarationShell(derived);
    let dependencies = session.db().index().dependencies_of(&key).expect("alias shell dependencies");
    let edge = dependencies
        .iter()
        .find(|edge| edge.dependency == QueryKey::DeclarationShell(base.clone()))
        .expect("alias must depend on referenced alias shell");
    assert_ne!(
        edge.observed_fingerprint,
        Default::default(),
        "dependency edge must carry published product fingerprint"
    );
}

#[test]
fn generic_annotation_records_referenced_declaration_shell_dependency() {
    let module = module_id();
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(
            module.clone(),
            "class Holder<T> {}\nclass Consumer {\n  Self.use(_ value: Holder<Int>) -> Int { 1 }\n}\n",
            1,
        ))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let holder = DeclarationId::new(module.clone(), "Holder".into());
    let consumer = DeclarationId::new(module, "Consumer".into());
    let callable = CallableId::new(consumer, Selector::method("use", [SelectorSlot::Positional]).unwrap(), DispatchSide::Class);
    let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
    let signature_key = QueryKey::CallableSignature(callable);
    let contract_dependencies = dependency_keys(&session, &contract_key);
    assert!(
        contract_dependencies.contains(&QueryKey::DeclarationShell(holder.clone())),
        "generic annotation contract must depend on referenced declaration shell: {contract_dependencies:?}"
    );
    let signature_dependencies = dependency_keys(&session, &signature_key);
    assert!(signature_dependencies.contains(&contract_key));
    assert!(
        !signature_dependencies.contains(&QueryKey::DeclarationShell(holder)),
        "effective signature must observe annotation authority through the declaration contract"
    );
}

#[test]
fn alias_body_semantic_edit_invalidates_consumer_signature() {
    let module = module_id();
    let mut session = SemanticWorkspaceSession::new();
    let source1 = "type Alias = Int\nclass Consumer {\n  Self.use(_ value: Alias) -> Int { 1 }\n}\n";
    let first = session
        .update(single_module_input(module.clone(), source1, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "diagnostics: {:?}", first.snapshot.diagnostics);

    let alias = DeclarationId::new(module.clone(), "Alias".into());
    let consumer = DeclarationId::new(module.clone(), "Consumer".into());
    let callable = CallableId::new(consumer, Selector::method("use", [SelectorSlot::Positional]).unwrap(), DispatchSide::Class);
    let alias_key = QueryKey::DeclarationShell(alias);
    let signature_key = QueryKey::CallableSignature(callable);
    let alias_fp1 = session.db().ready_product_fingerprint(&alias_key).expect("alias shell product");
    let signature_revision1 = session.db().query_state(&signature_key).expect("consumer signature").revision();

    let source2 = "type Alias = String\nclass Consumer {\n  Self.use(_ value: Alias) -> Int { 1 }\n}\n";
    let second = session
        .update(single_module_input(module, source2, 2))
        .expect("semantic test update should succeed");
    assert!(!second.snapshot.has_errors(), "diagnostics: {:?}", second.snapshot.diagnostics);

    let alias_fp2 = session.db().ready_product_fingerprint(&alias_key).expect("updated alias shell product");
    let signature_revision2 = session.db().query_state(&signature_key).expect("updated consumer signature").revision();
    assert_ne!(alias_fp1, alias_fp2, "alias body semantic edit must change alias shell product");
    assert_ne!(signature_revision1, signature_revision2, "alias-dependent signature must recompute");
}

#[test]
fn body_query_demands_declaration_contract_without_effective_signature_prewarm() {
    let module = module_id();
    let source = r#"
class Owner {
  Self.read() -> Int { 1 }
}
"#;
    let input = single_module_input(module.clone(), source, 1);
    let unit = input.sources.get(&module).cloned().expect("source unit");
    let linked_interface = Arc::new(input.linked.modules[&module].interface.clone());

    let mut store = TypeStore::new();
    let mut declarations = bootstrap_universe_declarations(&mut store, &telos_semantic::core_surface::universe_declaration);
    let owner = DeclarationId::new(module.clone(), "Owner".into());
    declarations.insert(DeclarationTypeInfo {
        declaration: owner.clone(),
        form: store.nominal_type(owner.clone()),
        class_object_type: Some(store.class_object_type(owner.clone())),
        kind: KindId::TYPE,
        binding: telos_semantic::declarations::DeclarationTypeBinding::ordinary(),
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    });

    let int = telos_semantic::core_surface::universe_declaration(UniverseKey::Int);
    let mut resolver = SimpleTypeResolver::new();
    resolver.insert("Int", int);
    let hierarchy = MapTypeHierarchy::new();
    let mut db = telos_semantic::db::SemanticDb::new();
    for info in declarations.iter().map(|(_, info)| info) {
        let _ = telos_semantic::db::query_declaration_shell(&mut db, Arc::new(telos_semantic::TypeDeclarationShell::Nominal(info.clone())), &store);
    }

    let selector = Selector::method("read", []).unwrap();
    let callable = CallableId::new(owner.clone(), selector, DispatchSide::Class);
    let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
    let signature_key = QueryKey::CallableSignature(callable.clone());
    let surface_key = QueryKey::DeclarationSurface(owner.clone());
    let body_key = QueryKey::CallableBody(callable.clone());

    // A surface is not allowed to synthesize an explicit member's contract.
    let outcome = query_declaration_surface(
        &mut db,
        DeclarationSurfaceQuery {
            decl_id: owner.clone(),
            unit: unit.clone(),
            linked_interface: linked_interface.clone(),
            store: &mut store,
            hierarchy: &hierarchy,
            resolver: &resolver,
            declarations: &declarations,
            field_signatures: None,
            callable_signatures: None,
            type_aliases: None,
            linked: Some(&input.linked),
            import_products: Some(&input.import_products),
        },
    );
    assert!(matches!(
        outcome,
        telos_semantic::db::QueryOutcome::Blocked(
            telos_semantic::types::outcome::BlockReason::UnavailableSemanticOwner(missing)
        ) if *missing == contract_key
    ));
    assert!(db.product(&surface_key).is_none());
    assert!(db.product(&contract_key).is_none());
    assert!(db.product(&signature_key).is_none());

    // The literal body has no dispatch prerequisite. Request it directly
    // with neither a surface nor a contract nor an effective signature.
    let dispatch = telos_semantic::dispatch::SurfaceDispatchResolver::new();

    let type_aliases = TypeAliasTable::new();
    let static_values = Default::default();
    let formal_inputs = FormalQueryInputs {
        module_behaviors: None,
        static_values: &static_values,
        imported_static_constants: None,
        sources: &input.sources,
        source_resolution_input: telos_semantic::db::fingerprint::source_resolution_input_fingerprint(&input.interfaces),
        linked_component_product: telos_semantic::db::fingerprint::semantic_component_product_fingerprint(&input.linked),
        linked: &input.linked,
        topology: input.topology.as_deref().expect("workspace input carries canonical topology"),
        import_products: &input.import_products,
        hierarchy: &hierarchy,
        base_resolver: &resolver,
        declarations: &declarations,
        type_member_declarations: None,
        type_aliases: &type_aliases,
        field_signatures: None,
        field_lifecycle: None,
        constructor_initializations: None,
        callable_signatures: None,
        enum_semantics: None,
        data_semantics: None,
        associated_families: None,
        conformance_semantics: None,
        module_values: None,
        semantic_linked: None,
    };
    let class_def = unit
        .program
        .statements
        .iter()
        .find_map(|statement| match statement {
            telos_ast::ast::Statement::Class(class_def) => Some(class_def),
            _ => None,
        })
        .expect("class declaration");
    let method = match &class_def.members[0] {
        telos_ast::ast::ClassMember::Method(method) => method,
        member => panic!("expected method, got {member:?}"),
    };
    let body = method.body.statements().expect("method body");
    let cancel = CancellationToken::new();
    let outcome = query_callable_body_with_formal_inputs(
        &mut db,
        CallableBodyQuery {
            callable: callable.clone(),
            body,
            body_range: method.range,
            declared_contract: None,
            owner_generic_signature: None,
            receiver_value_override: None,
            instance_self_override: None,
            trait_surface: None,
            store: &mut store,
            hierarchy: &hierarchy,
            resolver: &resolver,
            declarations: &declarations,
            dispatch: &dispatch,
            module: module.clone(),
            budget: QueryBudget::default(),
            cancel: &cancel,
            formal_inputs: Some(&formal_inputs),
        },
    );
    let analysis = match outcome {
        telos_semantic::db::QueryOutcome::Ready(analysis) => analysis,
        outcome => panic!("body outcome: {outcome:?}"),
    };
    assert_eq!(analysis.status, telos_semantic::checker::analysis::CallableAnalysisStatus::Complete);
    assert!(db.is_current(&QueryKey::DeclarationShell(owner.clone())));
    assert!(db.is_current(&QueryKey::LinkedInterface(module.clone())));
    assert!(db.is_current(&contract_key));
    assert!(db.is_current(&body_key));
    assert!(db.product(&signature_key).is_none());
    assert!(db.product(&surface_key).is_none());

    let contract = db
        .product(&contract_key)
        .and_then(|product| product.as_callable_declaration_contract())
        .expect("body must demand its declaration contract");
    let int_ty = declarations
        .form(&telos_semantic::core_surface::universe_declaration(UniverseKey::Int))
        .expect("canonical Int type");
    assert_eq!(contract.declared_return.canonical_type(), Some(int_ty));
    let edges = db.index().dependencies_of(&body_key).expect("body dependencies");
    assert!(edges.iter().any(|edge| edge.dependency == contract_key));
    assert!(edges.iter().all(|edge| edge.dependency != signature_key && edge.dependency != surface_key));

    // Once the member contract is present, the surface can be constructed.
    let outcome = query_declaration_surface(
        &mut db,
        DeclarationSurfaceQuery {
            decl_id: owner,
            unit,
            linked_interface,
            store: &mut store,
            hierarchy: &hierarchy,
            resolver: &resolver,
            declarations: &declarations,
            field_signatures: None,
            callable_signatures: None,
            type_aliases: Some(&type_aliases),
            linked: Some(&input.linked),
            import_products: Some(&input.import_products),
        },
    );
    assert!(matches!(outcome, telos_semantic::db::QueryOutcome::Ready(_)), "surface outcome: {outcome:?}");
    assert!(db.is_current(&surface_key));
}

#[test]
fn declaration_surface_reports_exact_missing_computed_signature_owner() {
    let module = module_id();
    let source = "const Key: Symbol = #token\nclass Box {\n  _value: { [Key]: Int }\n}\n";
    let input = single_module_input(module.clone(), source, 1);
    let unit = input.sources.get(&module).cloned().expect("source unit");
    let linked_interface = Arc::new(input.linked.modules[&module].interface.clone());

    let mut store = TypeStore::new();
    let mut declarations = bootstrap_universe_declarations(&mut store, &telos_semantic::core_surface::universe_declaration);
    let owner = DeclarationId::new(module.clone(), "Box".into());
    declarations.insert(DeclarationTypeInfo {
        declaration: owner.clone(),
        form: store.nominal_type(owner.clone()),
        class_object_type: Some(store.class_object_type(owner.clone())),
        kind: KindId::TYPE,
        binding: telos_semantic::declarations::DeclarationTypeBinding::ordinary(),
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    });
    let resolver = SimpleTypeResolver::new();
    let hierarchy = MapTypeHierarchy::new();
    let mut db = telos_semantic::db::SemanticDb::new();
    let key = QueryKey::FieldSignature(telos_semantic::identity::FieldId::new(owner.clone(), "_value", DispatchSide::Instance));

    let outcome = query_declaration_surface(
        &mut db,
        DeclarationSurfaceQuery {
            decl_id: owner.clone(),
            unit,
            linked_interface,
            store: &mut store,
            hierarchy: &hierarchy,
            resolver: &resolver,
            declarations: &declarations,
            field_signatures: None,
            callable_signatures: None,
            type_aliases: None,
            linked: Some(&input.linked),
            import_products: Some(&input.import_products),
        },
    );
    assert!(matches!(
        outcome,
        telos_semantic::db::QueryOutcome::Blocked(
            telos_semantic::types::outcome::BlockReason::UnavailableSemanticOwner(missing)
        ) if *missing == key
    ));
    assert!(db.product(&QueryKey::DeclarationSurface(owner)).is_none());
}

#[test]
fn source_contract_is_canonical_and_body_depends_on_it() {
    let module = module_id();
    let source = r#"
class Api {
  Self.value(_ input: Int) -> Int { 1 }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let owner = DeclarationId::new(module.clone(), "Api".into());
    let selector = Selector::method("value", [SelectorSlot::Positional]).unwrap();
    let body_callable = CallableId::new(owner.clone(), selector, DispatchSide::Class);
    let contract_key = QueryKey::CallableDeclarationContract(body_callable.clone());
    let signature_key = QueryKey::CallableSignature(body_callable.clone());
    let body_key = QueryKey::CallableBody(body_callable);

    let signature = session
        .db()
        .product(&signature_key)
        .and_then(|product| product.as_callable_signature())
        .expect("declaration must publish a canonical callable signature");
    assert_eq!(signature.parameter_count(), 1);
    assert!(signature.parameters[0].declared_type.canonical_type().is_some());

    let contract = session
        .db()
        .product(&contract_key)
        .and_then(|product| product.as_callable_declaration_contract())
        .expect("declaration must publish a canonical callable contract");
    assert_eq!(contract.parameters.len(), 1);
    assert_eq!(
        contract.parameters[0].declared_type.canonical_type(),
        signature.parameters[0].declared_type.canonical_type()
    );
    assert_eq!(contract.declared_return.canonical_type(), signature.declared_return.canonical_type());
    assert!(dependency_keys(&session, &signature_key).contains(&contract_key));

    let body_dependencies = dependency_keys(&session, &body_key);
    assert!(body_dependencies.contains(&contract_key));
    assert!(
        !body_dependencies.contains(&signature_key),
        "nonrecursive body must not depend on its own effective signature"
    );
    assert!(
        !body_dependencies.contains(&QueryKey::DeclarationSurface(owner)),
        "body declaration constraints come from CallableDeclarationContract, not dispatch surface"
    );
}
