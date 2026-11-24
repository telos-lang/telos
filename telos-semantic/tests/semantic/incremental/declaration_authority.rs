//! Architectural ownership regressions for canonical declaration knowledge.

#[test]
fn callable_signature_query_never_reconstructs_semantics_from_dispatch_surface() {
    let query = include_str!("../../../src/db/query.rs");
    assert!(
        !query.contains("semantic_signature_from_surface"),
        "CallableSignature must be computed from declaration-owned semantic facts; DeclarationSurface/dispatch is a projection, never an input authority"
    );
}

#[test]
fn standalone_body_checker_reuses_published_callable_signatures() {
    let declaration = include_str!("../../../src/checker/declaration.rs");
    assert!(
        declaration.contains("let signatures = register_class_surface(ctx, class_def);")
            && declaration.contains("check_class_bodies(ctx, class_def, &signatures);")
    );

    let body = declaration
        .split_once("fn check_callable_body")
        .map(|(_, body)| body)
        .expect("standalone callable body checker");
    assert!(body.contains("parameter_at(index)"), "parameters must come from canonical signature");
    assert!(body.contains("signature.declared_return"), "return contract must come from canonical signature");
    assert!(
        !body.contains("resolve_type_annotation"),
        "standalone body checking must not reconstruct declaration annotations"
    );
}

#[test]
fn advisory_and_return_refresh_read_canonical_signatures_not_dispatch_surfaces() {
    let session = include_str!("../../../src/session.rs");
    assert!(
        !session.contains("dispatch.get_surface(&callable.owner)?.get_callable(callable.side, &callable.selector)?"),
        "advisory formal return knowledge must come from CallableSignatureTable, not DeclarationSurface"
    );
    assert!(
        !session.contains("let surface = dispatch.surfaces().get(&callable.owner)?;"),
        "inferred-return refresh must decide canonical knowledge from CallableSignatureTable before projecting to dispatch"
    );
    assert!(
        session.contains("callable_signatures.get_for_body"),
        "constructor bodies and ordinary bodies must resolve their declaration-owned callable signature through the canonical table"
    );
}

#[test]
fn native_import_builds_canonical_signature_before_dispatch_projection() {
    let native = include_str!("../../../src/types/native.rs");
    assert!(
        !native.contains("surface.get_callable(side, &callable_id.selector)"),
        "native metadata must build CallableSemanticSignature directly; it must never reconstruct declaration truth by reading the dispatch surface it just projected"
    );
    assert!(
        native.contains("project_semantic_signature(&canonical_signature)"),
        "native dispatch must be a projection of the canonical native callable signature"
    );
}

#[test]
fn formal_field_lookup_never_reads_type_from_dispatch_surface() {
    let context = include_str!("../../../src/checker/context.rs");
    assert!(
        !context.contains("surface.get_field(side, name)"),
        "formal field lookup must consume FieldSignatureTable; DeclarationSurface may describe structural membership but must not be field type authority"
    );
    assert!(
        context.contains("field_signatures"),
        "checker context must receive canonical field declaration knowledge rather than reconstructing it from dispatch"
    );
}

#[test]
fn field_signature_is_a_first_class_incremental_product() {
    let key = include_str!("../../../src/db/key.rs");
    let product = include_str!("../../../src/db/product.rs");
    let query = include_str!("../../../src/db/query.rs");
    let analysis = include_str!("../../../src/checker/analysis.rs");

    assert!(
        key.contains("FieldSignature(FieldId)"),
        "canonical field declaration knowledge needs its own QueryKey rather than borrowing DeclarationSurface invalidation"
    );
    assert!(
        product.contains("FieldSignature(Arc<FieldSignatureProduct>)"),
        "the semantic DB must publish the same canonical FieldSemanticSignature consumed by formal analysis"
    );
    assert!(
        query.contains("query_field_signature"),
        "field signatures must be computed as declaration-owned query products"
    );
    assert!(
        analysis.contains("FieldSignature(FieldId)"),
        "body analyses must be able to record exact canonical field dependencies"
    );
}

#[test]
fn editor_type_hint_eligibility_is_compiler_owned() {
    let editor = include_str!("../../../src/editor.rs");
    let scope = include_str!("../../../src/source_index/scope.rs");

    assert!(
        scope.contains("has_explicit_annotation"),
        "explicit annotation truth for lexical bindings must be retained by the compiler-owned source index"
    );
    assert!(
        editor.contains("pub fn type_hints("),
        "EditorSemanticQuery must decide which canonical type hints exist before the LSP presentation layer runs"
    );
}

#[test]
fn defining_source_preserves_canonical_constructor_contract_on_replay() {
    use crate::semantic::incremental::support::single_module_input;
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
    use telos_semantic::ConstructorOrigin;
    use telos_semantic::SemanticWorkspaceSession;
    use telos_semantic::declaration_type::DeclaredTypeBasis;
    use telos_semantic::dispatch::CallableSemanticKind;
    use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(309),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").expect("valid module component")]),
    );
    let box_decl = DeclarationId::new(module.clone(), "Box".into());
    let factory_selector = Selector::method("call", [SelectorSlot::Positional]).unwrap();
    let factory = CallableId::new(box_decl.clone(), factory_selector.clone(), DispatchSide::Class);
    let probe_make = CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("make", []).unwrap(),
        DispatchSide::Class,
    );
    let source = r#"
class Box<T: Type> {
  _value: T
  init Self(_ value: T) {
    self._value = value
  }
}

class Probe {
  Self.make() -> Box<Int> {
    Box<Int>(1)
  }
}
"#;
    let edited = source.replace(
        "self._value = value",
        "let copied = value\n    self._value = copied",
    );
    assert_ne!(source, edited);
    let mut session = SemanticWorkspaceSession::new();
    for (revision, src) in [(1, source), (2, edited.as_str())] {
        let update = session
            .update(single_module_input(module.clone(), src, revision))
            .expect("publish canonical constructor source");
        assert!(
            !update.snapshot.has_errors(),
            "revision {revision} diagnostics: {:?}",
            update.snapshot.diagnostics
        );
        let init_product = update
            .snapshot
            .constructor_initializations
            .get(&factory)
            .expect("published constructor initialization product");
        assert_eq!(init_product.origin, ConstructorOrigin::SourceInitializer);

        let init_signature = update
            .snapshot
            .callable_signatures
            .get(&init_product.initializer)
            .expect("published initializer signature");
        assert_eq!(init_signature.declared_return.basis, DeclaredTypeBasis::ConstructorSemantics);

        let factory_signature = update
            .snapshot
            .callable_signatures
            .get(&factory)
            .expect("published factory signature");
        assert!(factory_signature.source.is_some(), "source provenance must survive replay");
        assert_eq!(factory_signature.declared_return.basis, DeclaredTypeBasis::ConstructorSemantics);
        assert_eq!(
            factory_signature.parameters.first().and_then(|param| param.declared_type.canonical_type()),
            init_signature.parameters.first().and_then(|param| param.declared_type.canonical_type()),
            "factory parameter contract must agree with initializer parameter contract"
        );
        let factory_result = factory_signature
            .published_return_knowledge()
            .ty()
            .expect("canonical factory result");
        let projected = update
            .snapshot
            .dispatch
            .surface(&box_decl)
            .unwrap()
            .get_callable(DispatchSide::Class, &factory_selector)
            .unwrap();
        assert_eq!(projected.kind, CallableSemanticKind::Constructor);
        assert_eq!(projected.return_type.ty(), Some(factory_result));

        let probe_analysis = update
            .snapshot
            .callable_analyses
            .get(&probe_make)
            .expect("Probe.make analysis");
        let call_expr = probe_analysis
            .expressions
            .values()
            .find(|expr| source.get(expr.range.start..expr.range.end) == Some("Box<Int>(1)"))
            .expect("Box<Int>(1) call expression");
        let call_ty = call_expr.knowledge.ty().expect("specialized constructor result");
        assert!(
            matches!(
                update.snapshot.store.applied_nominal_static_parts(call_ty),
                Some((decl, args)) if decl == box_decl && args.len() == 1
            ),
            "specialized constructor call must preserve generic arguments: {:?}",
            update.snapshot.store.get(call_ty)
        );
    }
}

#[test]
fn user_class_new_method_does_not_gain_allocator_constructor_contract() {
    use crate::semantic::support::Fixture;
    use telos_semantic::declaration_type::DeclaredTypeBasis;
    use telos_semantic::dispatch::CallableSemanticKind;
    use telos_semantic::identity::DispatchSide;

    let fixture = Fixture::new("class Class { new() -> Dynamic { 42 } }\n");
    let callable = &fixture.callable("Class", "new", DispatchSide::Instance).callable;
    let signature = fixture.analysis.snapshot.callable_signatures.get(callable).unwrap();
    assert_ne!(signature.declared_return.basis, DeclaredTypeBasis::ConstructorSemantics);
    let projected = fixture
        .analysis
        .snapshot
        .dispatch
        .surface(callable.declaration_owner())
        .unwrap()
        .get_callable(callable.side, &callable.selector)
        .unwrap();
    assert_eq!(projected.kind, CallableSemanticKind::Ordinary);
}
