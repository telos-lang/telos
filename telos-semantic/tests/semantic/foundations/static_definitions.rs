use telos_ast::ast::{
    ClassifierSyntax, Expr, GenericConstraintSyntax, ImplementationKind, PathSegment, StaticDefinitionBody, StaticParameterSyntax, StaticSymbolRef,
    TypeAnnotation, TypeAnnotationExpr, TypeDefinitionDef, VarianceSyntax, WhereClauseSyntax,
};
use telos_common::range::SourceRange;
use telos_modules::identity::ModuleId;
use telos_semantic::declarations::{DeclarationTypeTable, bootstrap_universe_declarations};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DeclarationId;
use telos_semantic::static_definition::resolve_static_definition;
use telos_semantic::static_domain::StaticValueDomain;
use telos_semantic::types::annotation::{SimpleTypeResolver, TypeFormationSite};
use telos_semantic::types::id::KindId;
use telos_semantic::types::store::TypeStore;

const RANGE: SourceRange = SourceRange { start: 0, end: 1 };

struct TestEnv {
    store: TypeStore,
    declarations: DeclarationTypeTable,
    resolver: SimpleTypeResolver,
    site: TypeFormationSite,
    module: ModuleId,
}

fn setup() -> TestEnv {
    use telos_native_meta::universe::UniverseKey;
    use telos_semantic::core_surface::universe_declaration;

    let mut store = TypeStore::new();
    let module = ModuleId::universe_root();
    let declarations = bootstrap_universe_declarations(&mut store, &universe_declaration);
    let mut resolver = SimpleTypeResolver::new();
    for key in [
        UniverseKey::Int,
        UniverseKey::String,
        UniverseKey::Bool,
        UniverseKey::Symbol,
        UniverseKey::List,
        UniverseKey::Map,
        UniverseKey::Object,
        UniverseKey::Tuple,
    ] {
        resolver.insert(key.name(), universe_declaration(key));
    }
    TestEnv {
        store,
        declarations,
        resolver,
        site: TypeFormationSite::module(module.clone()),
        module,
    }
}

fn domain_syntax(name: &str) -> ClassifierSyntax {
    let form = TypeAnnotation {
        expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
            root: name.into(),
            root_range: RANGE,
            members: Vec::<PathSegment>::new(),
            range: RANGE,
        }),
        range: RANGE,
    };
    ClassifierSyntax::Form(Box::new(form))
}

fn static_param(name: &str, domain: &str) -> StaticParameterSyntax {
    StaticParameterSyntax {
        mode: None,
        mode_range: None,
        variance: VarianceSyntax::Invariant,
        name: name.into(),
        name_range: RANGE,
        domain: Some(domain_syntax(domain)),
        bounds: Vec::new(),
        range: RANGE,
    }
}

fn type_form_body(name: &str) -> StaticDefinitionBody {
    let form = TypeAnnotation {
        expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
            root: name.into(),
            root_range: RANGE,
            members: Vec::<PathSegment>::new(),
            range: RANGE,
        }),
        range: RANGE,
    };
    StaticDefinitionBody::Expression(Box::new(Expr::TypeForm(Box::new(form))))
}

#[test]
fn static_definition_kind_parameter_retains_type_parameter_id() {
    let mut env = setup();
    let mut diagnostics = Vec::new();

    let def = TypeDefinitionDef {
        name: "Identity".into(),
        export_range: None,
        name_range: RANGE,
        parameters: vec![static_param("T", "Type")],
        where_clause: None,
        result_domain: Some(domain_syntax("Type")),
        body: type_form_body("T"),
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        range: RANGE,
    };

    let product = resolve_static_definition(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &def,
        &env.module,
        Box::new([]),
        &mut diagnostics,
    )
    .expect("ordinary type definition has an executable static body");

    assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:?}");
    assert_eq!(product.definition.signature.parameters.len(), 1);
    let param = &product.definition.signature.parameters[0];
    assert_eq!(param.name, "T");
    assert_eq!(param.domain, StaticValueDomain::Kind(KindId::TYPE));
    assert!(param.type_parameter_id.is_some(), "kind parameter must have TypeParameterId");
    assert!(product.definition.signature.generic_signature.is_some());
    assert!(product.alias_info.is_some(), "Type-valued alias must have alias_info projection");
}

#[test]
fn static_definition_kinded_capture_domain_agrees_with_generic_parameter() {
    use telos_ast::ast::ExpansionMode;
    let mut env = setup();
    for (name, mode, aggregate, expected) in [
        ("Positional", ExpansionMode::Positional, None, KindId::TYPE_PACK),
        ("LabeledDefault", ExpansionMode::Labeled, None, KindId::LABELED_TYPE_PACK),
        ("LabeledExplicit", ExpansionMode::Labeled, Some("LabeledTypePack"), KindId::LABELED_TYPE_PACK),
        ("Complete", ExpansionMode::Complete, None, KindId::COMPLETE_TYPE_PACK),
        ("Row", ExpansionMode::Labeled, Some("RecordFields"), KindId::RECORD_ROW),
    ] {
        let mut parameter = static_param("Ps", "Type");
        parameter.mode = Some(mode);
        parameter.mode_range = Some(RANGE);
        let where_clause = aggregate.map(|kind| WhereClauseSyntax {
            constraints: vec![GenericConstraintSyntax::KindFact {
                subject: "Ps".into(),
                subject_range: RANGE,
                kind: domain_syntax(kind),
                range: RANGE,
            }],
            range: RANGE,
        });
        // A constant type body isolates binder formation from expansion and
        // evaluation. In particular a phantom row still has row semantics.
        let def = TypeDefinitionDef {
            name: name.into(),
            export_range: None,
            name_range: RANGE,
            parameters: vec![parameter],
            where_clause,
            result_domain: Some(domain_syntax("Type")),
            body: type_form_body("Int"),
            implementation: ImplementationKind::Telos,
            implementation_range: None,
            range: RANGE,
        };
        let mut diagnostics = Vec::new();
        let product = resolve_static_definition(
            &mut env.store,
            &env.declarations,
            &env.resolver,
            &env.site,
            &def,
            &env.module,
            Box::new([]),
            &mut diagnostics,
        )
        .expect("static definition");
        assert!(diagnostics.is_empty(), "{name}: {diagnostics:?}");
        let signature = &product.definition.signature;
        let parameter = &signature.parameters[0];
        let id = parameter.type_parameter_id.expect("kinded capture");
        assert_eq!(signature.generic_signature.as_ref().unwrap().parameters[0], id);
        assert_eq!(parameter.domain, StaticValueDomain::Kind(expected));
        assert_eq!(env.store.type_parameter(id).kind, expected);
        assert_eq!(env.store.type_parameter(id).mode, parameter.mode);
    }
}

#[test]
fn static_definition_value_parameter_has_no_fake_type_parameter_id() {
    let mut env = setup();
    let mut diagnostics = Vec::new();

    let def = TypeDefinitionDef {
        name: "SizeOf".into(),
        export_range: None,
        name_range: RANGE,
        parameters: vec![static_param("N", "Int")],
        where_clause: None,
        result_domain: Some(domain_syntax("Int")),
        body: type_form_body("Int"),
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        range: RANGE,
    };

    let product = resolve_static_definition(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &def,
        &env.module,
        Box::new([]),
        &mut diagnostics,
    )
    .expect("ordinary type definition has an executable static body");

    assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:?}");
    assert_eq!(product.definition.signature.parameters.len(), 1);
    let param = &product.definition.signature.parameters[0];
    assert_eq!(param.name, "N");
    let int_id = telos_semantic::core_surface::universe_declaration(telos_native_meta::universe::UniverseKey::Int);
    let int_type = env.store.nominal_type(int_id);
    assert_eq!(param.domain, StaticValueDomain::ValueType(int_type));
    assert_eq!(param.type_parameter_id, None, "value parameter must have no TypeParameterId");
    assert_eq!(product.definition.signature.generic_signature, None);
    // Value result domain -> alias_info must be None
    assert!(product.alias_info.is_none(), "value-valued definition must not project TypeAliasInfo");
}

#[test]
fn static_definition_variadic_value_parameter_has_pack_mode_and_no_fake_type_parameter_id() {
    let mut env = setup();
    let mut diagnostics = Vec::new();

    let def = TypeDefinitionDef {
        name: "SumPacks".into(),
        export_range: None,
        name_range: RANGE,
        parameters: vec![StaticParameterSyntax {
            mode: Some(telos_ast::ast::ExpansionMode::Positional),
            mode_range: Some(RANGE),
            variance: VarianceSyntax::Invariant,
            name: "Nums".into(),
            name_range: RANGE,
            domain: Some(domain_syntax("Int")),
            bounds: Vec::new(),
            range: RANGE,
        }],
        where_clause: None,
        result_domain: Some(domain_syntax("Int")),
        body: type_form_body("Int"),
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        range: RANGE,
    };

    let product = resolve_static_definition(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &def,
        &env.module,
        Box::new([]),
        &mut diagnostics,
    )
    .expect("ordinary type definition has an executable static body");

    assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:?}");
    assert_eq!(product.definition.signature.parameters.len(), 1);
    let param = &product.definition.signature.parameters[0];
    assert_eq!(param.name, "Nums");
    let int_id = telos_semantic::core_surface::universe_declaration(telos_native_meta::universe::UniverseKey::Int);
    let int_type = env.store.nominal_type(int_id);
    assert_eq!(param.domain, StaticValueDomain::ValueType(int_type));
    assert_eq!(param.mode, telos_semantic::types::parameter::GenericParameterMode::PositionalPack);
    assert_eq!(param.type_parameter_id, None, "variadic value parameter must have no TypeParameterId");
    assert_eq!(product.definition.signature.generic_signature, None);
    assert!(product.alias_info.is_none());
}

#[test]
fn static_definition_mixed_parameters_and_nominal_shape_domain() {
    let mut env = setup();
    let mut diagnostics = Vec::new();

    let shape_decl = DeclarationId::new(env.module.clone(), "Shape".into());
    let shape_domain = env.store.nominal_static_domain(shape_decl.clone());
    let shape_kind = env.store.static_domain_kind(shape_domain);
    env.declarations.register_intrinsic_static_domain(shape_decl.clone(), shape_kind);
    env.resolver.insert("Shape", shape_decl);

    let def = TypeDefinitionDef {
        name: "MixedDef".into(),
        export_range: None,
        name_range: RANGE,
        parameters: vec![
            static_param("N", "Int"),
            static_param("T", "Type"),
            static_param("Flag", "Bool"),
            static_param("S", "Shape"),
        ],
        where_clause: None,
        result_domain: Some(domain_syntax("Type")),
        body: type_form_body("T"),
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        range: RANGE,
    };

    let product = resolve_static_definition(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &def,
        &env.module,
        Box::new([]),
        &mut diagnostics,
    )
    .expect("ordinary type definition has an executable static body");

    assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:?}");
    let params = &product.definition.signature.parameters;
    assert_eq!(params.len(), 4);

    // 0: N: Int (value)
    assert_eq!(params[0].name, "N");
    assert_eq!(params[0].type_parameter_id, None);

    // 1: T: Type (kind)
    assert_eq!(params[1].name, "T");
    assert!(params[1].type_parameter_id.is_some());

    // 2: Flag: Bool (value)
    assert_eq!(params[2].name, "Flag");
    assert_eq!(params[2].type_parameter_id, None);

    // 3: S: Shape (kind)
    assert_eq!(params[3].name, "S");
    assert!(params[3].type_parameter_id.is_some());

    // Generic signature has exactly 2 parameters (T and S)
    let gen_sig = product.definition.signature.generic_signature.as_ref().unwrap();
    assert_eq!(gen_sig.parameters.len(), 2);
    assert_eq!(params[1].type_parameter_id.unwrap(), gen_sig.parameters[0]);
    assert_eq!(params[3].type_parameter_id.unwrap(), gen_sig.parameters[1]);

    // Mixed parameters cannot project TypeAliasInfo (C3 only supports kinded parameters)
    assert!(product.alias_info.is_none());
}

#[test]
fn static_definition_diagnoses_value_parameter_in_where_clause() {
    let mut env = setup();
    let mut diagnostics = Vec::new();

    let def = TypeDefinitionDef {
        name: "Constrained".into(),
        export_range: None,
        name_range: RANGE,
        parameters: vec![static_param("N", "Int"), static_param("T", "Type")],
        where_clause: Some(WhereClauseSyntax {
            constraints: vec![GenericConstraintSyntax::Subtype {
                lower: TypeAnnotation {
                    expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
                        root: "N".into(),
                        root_range: RANGE,
                        members: Vec::<PathSegment>::new(),
                        range: RANGE,
                    }),
                    range: RANGE,
                },
                upper: TypeAnnotation {
                    expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
                        root: "Int".into(),
                        root_range: RANGE,
                        members: Vec::<PathSegment>::new(),
                        range: RANGE,
                    }),
                    range: RANGE,
                },
                range: RANGE,
            }],
            range: RANGE,
        }),
        result_domain: Some(domain_syntax("Type")),
        body: type_form_body("T"),
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        range: RANGE,
    };

    let _product = resolve_static_definition(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &def,
        &env.module,
        Box::new([]),
        &mut diagnostics,
    )
    .expect("ordinary type definition has an executable static body");

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, DiagnosticCode::AnnotationUnsupported);
    assert!(diagnostics[0].message.contains("value parameter `N` cannot appear in type-level constraints"));
}

#[test]
fn static_definition_legacy_alias_compatibility_projection() {
    let mut env = setup();
    let mut diagnostics = Vec::new();

    // type MyInt = Int
    let def = TypeDefinitionDef {
        name: "MyInt".into(),
        export_range: None,
        name_range: RANGE,
        parameters: vec![],
        where_clause: None,
        result_domain: None, // defaults to Kind(Type)
        body: type_form_body("Int"),
        implementation: ImplementationKind::Telos,
        implementation_range: None,
        range: RANGE,
    };

    let product = resolve_static_definition(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &def,
        &env.module,
        Box::new([]),
        &mut diagnostics,
    )
    .expect("ordinary type definition has an executable static body");

    assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:?}");
    assert_eq!(product.definition.signature.result_domain, StaticValueDomain::Kind(KindId::TYPE));
    assert!(product.alias_info.is_some(), "legacy alias must have alias_info projection");
    let info = product.alias_info.as_ref().unwrap();
    assert_eq!(info.declaration.name.as_ref(), "MyInt");
    assert_eq!(info.kind, KindId::TYPE);
    assert_eq!(info.generic_signature, None);
    let int_id = telos_semantic::core_surface::universe_declaration(telos_native_meta::universe::UniverseKey::Int);
    let expected_type = env.store.nominal_type(int_id);
    assert_eq!(info.form, expected_type);
}
