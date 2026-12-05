use crate::semantic::support::{setup_structural_type_member_env, structural_test_decl};
use telos_ast::ast::{StaticSymbolRef, TypeAnnotation, TypeAnnotationExpr, TypeMemberArgumentSyntax, TypeMemberSelectorSyntax, TypeTupleElement};
use telos_common::range::SourceRange;
use telos_modules::identity::ModuleId;
use telos_semantic::declarations::DeclarationTypeTable;
use telos_semantic::identity::DeclarationId;
use telos_semantic::types::annotation::{
    SimpleTypeResolver, TypeFormResolution, TypeFormationInvalid, TypeFormationSite, resolve_type_annotation, resolve_type_form,
};
use telos_semantic::types::row::RecordRowField;
use telos_semantic::types::store::{LabeledTypePackElement, TupleTypeElement, TypeData, TypeStore};

const RANGE: SourceRange = SourceRange { start: 0, end: 1 };

struct TestEnv {
    store: TypeStore,
    declarations: DeclarationTypeTable,
    resolver: SimpleTypeResolver,
    site: TypeFormationSite,
}

fn decl(name: &str) -> DeclarationId {
    structural_test_decl(name)
}

fn ref_ann(name: &str) -> TypeAnnotation {
    TypeAnnotation {
        expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
            root: name.into(),
            root_range: RANGE,
            members: vec![],
            range: RANGE,
        }),
        range: RANGE,
    }
}

fn tuple_ann(elements: Vec<(Option<&str>, TypeAnnotation)>) -> TypeAnnotation {
    TypeAnnotation {
        expr: TypeAnnotationExpr::Tuple {
            elements: elements
                .into_iter()
                .map(|(label, ty)| {
                    telos_ast::ast::TypeTupleItem::Element(TypeTupleElement {
                        label: label.map(Into::into),
                        ty,
                        range: RANGE,
                    })
                })
                .collect(),
            range: RANGE,
        },
        range: RANGE,
    }
}

fn record_ann(fields: Vec<(&str, TypeAnnotation)>) -> TypeAnnotation {
    TypeAnnotation {
        expr: TypeAnnotationExpr::Record {
            fields: fields
                .into_iter()
                .map(|(name, ty)| telos_ast::ast::RecordTypeField::symbol(name, ty, false, RANGE))
                .collect(),
            tail: None,
            range: RANGE,
        },
        range: RANGE,
    }
}

fn proj_ann(subject: TypeAnnotation, selector: &str, arguments: Vec<TypeMemberArgumentSyntax>) -> TypeAnnotation {
    TypeAnnotation {
        expr: TypeAnnotationExpr::TypeMemberProjection {
            subject: Box::new(subject),
            selector: TypeMemberSelectorSyntax::Named {
                name: selector.into(),
                range: RANGE,
            },
            arguments,
            range: RANGE,
        },
        range: RANGE,
    }
}

fn record_expansion_application(operand: TypeAnnotation) -> TypeAnnotation {
    TypeAnnotation {
        expr: TypeAnnotationExpr::Application {
            origin: Box::new(ref_ann("Record")),
            arguments: vec![telos_ast::ast::GenericArgumentSyntax::Expansion(telos_ast::ast::TypePackExpansionSyntax {
                mode: telos_ast::ast::ExpansionMode::Labeled,
                operator_range: RANGE,
                operand,
                range: RANGE,
            })],
            range: RANGE,
        },
        range: RANGE,
    }
}

fn subscript_ann(subject: TypeAnnotation, index: i64) -> TypeAnnotation {
    TypeAnnotation {
        expr: TypeAnnotationExpr::TypeMemberProjection {
            subject: Box::new(subject),
            selector: TypeMemberSelectorSyntax::Subscript { range: RANGE },
            arguments: vec![TypeMemberArgumentSyntax::IntLiteral { value: index, range: RANGE }],
            range: RANGE,
        },
        range: RANGE,
    }
}

#[test]
fn integer_type_member_arguments_use_canonical_exact_values() {
    let mut env = setup();
    let ann = subscript_ann(ref_ann("Tuple"), 3);
    let mut diags = Vec::new();
    let projection = match resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &ann, &mut diags) {
        TypeFormResolution::Ready(projection) => projection,
        other => panic!("abstract Tuple subscript should resolve symbolically, got {other:?}"),
    };

    let TypeData::TypeMemberProjection(projection_data) = env.store.get(projection) else {
        panic!("abstract Tuple subscript should remain a type-member projection");
    };
    let [telos_semantic::types::type_member::TypeMemberArgument::Type(argument)] = projection_data.arguments.as_ref() else {
        panic!("integer subscript argument should be represented by a canonical type term");
    };
    assert!(matches!(env.store.get(*argument), TypeData::Exact(_)));
    assert_eq!(env.store.exact_int_value(*argument), Some(telos_semantic::StaticInt::Small(3)));
    assert!(diags.is_empty());
}

#[test]
fn source_type_member_projection_uses_surface_identity_and_checks_argument_domain() {
    use telos_common::modifier::ImplementationKind;
    use telos_common::selector::SelectorBase;
    use telos_semantic::associated::{AssociatedFamilyInfo, AssociatedFamilyKind, AssociatedMemberId, AssociatedSurface};
    use telos_semantic::db::product::TypeMemberDeclarationProduct;
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberDomain, TypeMemberParameter, TypeMemberSelector, TypeMemberSignature};

    let mut env = setup();
    let owner = decl("Geometry");
    let header = telos_semantic::declarations::NominalDeclarationHeader::from_signature(&mut env.store, owner.clone(), None);
    env.declarations.insert(header.into_type_info(None));
    env.resolver.insert("Geometry", owner.clone());
    let selector = TypeMemberSelector::named("Choose");
    let member_id = TypeMemberDeclarationId::new(owner.clone(), selector.clone());
    let product = std::sync::Arc::new(TypeMemberDeclarationProduct {
        id: member_id.clone(),
        signature: TypeMemberSignature {
            selector: selector.clone(),
            parameters: Box::new([TypeMemberParameter {
                name: "candidate".into(),
                domain: TypeMemberDomain::Kind(telos_semantic::types::id::KindId::TYPE),
            }]),
            result_domain: TypeMemberDomain::Kind(telos_semantic::types::id::KindId::TYPE),
            intrinsic: None,
            implementation: ImplementationKind::Telos,
            associated_data: None,
        },
        source_range: RANGE,
    });
    let mut surface = AssociatedSurface::new(owner.clone());
    surface.families.insert(
        SelectorBase::Named("Choose".into()),
        AssociatedFamilyInfo {
            id: telos_semantic::identity::AssociatedFamilyId::new(owner.clone(), SelectorBase::Named("Choose".into())),
            kind: AssociatedFamilyKind::TypeMember,
            members: Box::new([AssociatedMemberId::TypeMember(member_id.clone())]),
        },
    );
    env.resolver.associated_surfaces.insert(owner, std::sync::Arc::new(surface));
    env.resolver.type_member_declarations.insert(member_id.clone(), product);

    let good = proj_ann(ref_ann("Geometry"), "Choose", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("Geometry"))]);
    let mut diagnostics = Vec::new();
    let projection = match resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &good, &mut diagnostics) {
        TypeFormResolution::Ready(projection) => projection,
        other => panic!("selected type member should resolve, got {other:?}; diagnostics: {diagnostics:?}"),
    };
    let TypeData::TypeMemberProjection(projection_data) = env.store.get(projection) else {
        panic!("source type member should remain a symbolic projection");
    };
    assert_eq!(projection_data.source_declaration.as_ref(), Some(&member_id));
    assert!(diagnostics.is_empty());

    let wrong = proj_ann(
        ref_ann("Geometry"),
        "Choose",
        vec![TypeMemberArgumentSyntax::IntLiteral { value: 1, range: RANGE }],
    );
    let mut diagnostics = Vec::new();
    assert!(matches!(
        resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &wrong, &mut diagnostics),
        TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch)
    ));
    assert!(!diagnostics.is_empty());
}

#[test]
fn canonical_universe_structural_domain_layout_matches_bootstrap_ownership() {
    use telos_semantic::core_surface::{StructuralDomainUniverseIds, StructuralUniverseIds};
    use telos_semantic::types::type_member::IntrinsicTypeOwner;

    let env = setup();
    let domain_ids = StructuralDomainUniverseIds::canonical();
    let structural_ids = StructuralUniverseIds::new();

    for (owner, expected_decl) in [
        (IntrinsicTypeOwner::Tuple, &domain_ids.tuple),
        (IntrinsicTypeOwner::Record, &domain_ids.record),
        (IntrinsicTypeOwner::TypePack, &domain_ids.type_pack),
        (IntrinsicTypeOwner::LabeledTypePack, &domain_ids.labeled_type_pack),
        (IntrinsicTypeOwner::CompleteTypePack, &domain_ids.complete_type_pack),
        (IntrinsicTypeOwner::RecordRow, &domain_ids.record_fields),
        (IntrinsicTypeOwner::UnorderedShape, &structural_ids.unordered_shape),
    ] {
        assert_eq!(
            env.declarations.intrinsic_type_owner_declaration(owner).as_ref(),
            Some(expected_decl),
            "canonical layout mismatch for {owner:?}"
        );
        assert_eq!(
            env.declarations.intrinsic_type_owner(expected_decl),
            Some(owner),
            "reverse lookup mismatch for {expected_decl:?}"
        );
    }
    assert_eq!(env.declarations.intrinsic_type_owner_declaration(IntrinsicTypeOwner::Behavioral), None);
    assert_eq!(env.declarations.intrinsic_type_owner_declaration(IntrinsicTypeOwner::Protocol), None);
}

#[test]
fn intrinsic_type_member_source_products_match_the_evaluator_catalog() {
    use telos_common::modifier::ImplementationKind;
    use telos_semantic::types::TypeResolver;
    use telos_semantic::types::type_member::{IntrinsicTypeOperation, lookup_intrinsic_type_operation};

    let mut env = setup();
    for operation in IntrinsicTypeOperation::ALL.into_iter().filter(|op| op.is_universe_declared()) {
        let mut matching = env
            .resolver
            .type_member_declarations
            .iter()
            .filter(|(_, product)| product.signature.intrinsic == Some(operation));
        let (member_id, product) = matching.next().unwrap_or_else(|| panic!("missing source member for {}", operation.name()));
        assert!(matching.next().is_none(), "multiple source members select {}", operation.name());
        let owner = env
            .declarations
            .intrinsic_type_owner(&member_id.owner)
            .unwrap_or_else(|| panic!("operation {} has an unregistered source owner: {:?}", operation.name(), member_id.owner));
        assert_eq!(lookup_intrinsic_type_operation(owner, &member_id.selector), Some(operation));
        let selected = env
            .resolver
            .resolve_associated_type_member(&member_id.owner, &member_id.selector)
            .expect("source member must be admitted by its AssociatedSurface");
        assert_eq!(selected.id, product.id);
        assert_eq!(selected.signature.intrinsic, Some(operation));

        match operation {
            IntrinsicTypeOperation::UnorderedShapeLookup => {
                assert_eq!(selected.signature.parameters.len(), 1);
                assert!(matches!(
                    selected.signature.parameters[0].domain,
                    telos_semantic::types::type_member::TypeMemberDomain::ValueType(_)
                ));
                assert!(matches!(
                    selected.signature.result_domain,
                    telos_semantic::types::type_member::TypeMemberDomain::ValueType(_)
                ));
            }
            IntrinsicTypeOperation::TupleAt => {
                let param_ok = selected.signature.parameters.len() == 1
                    && matches!(
                        selected.signature.parameters[0].domain,
                        telos_semantic::types::type_member::TypeMemberDomain::ValueType(_)
                    );
                let result_ok = matches!(
                    selected.signature.result_domain,
                    telos_semantic::types::type_member::TypeMemberDomain::Kind(telos_semantic::types::id::KindId::TYPE)
                );
                assert!(param_ok && result_ok, "{} parameter/result domains", operation.name());
            }
            IntrinsicTypeOperation::UnorderedShapeView | IntrinsicTypeOperation::UnorderedShapeTail => {
                assert_eq!(selected.signature.parameters.len(), 0);
                assert!(matches!(
                    selected.signature.result_domain,
                    telos_semantic::types::type_member::TypeMemberDomain::ValueType(_)
                ));
            }
            _ => {
                let (expected_parameters, expected_result) = operation.signature_kinds(&mut env.store);
                let actual_parameters = selected
                    .signature
                    .parameters
                    .iter()
                    .map(|parameter| match &parameter.domain {
                        telos_semantic::types::type_member::TypeMemberDomain::Kind(kind) => *kind,
                        telos_semantic::types::type_member::TypeMemberDomain::ValueType(_) => panic!("unexpected ValueType in intrinsic kind test"),
                    })
                    .collect::<Vec<_>>();
                let telos_semantic::types::type_member::TypeMemberDomain::Kind(actual_result) = &selected.signature.result_domain else {
                    panic!("expected Kind result domain");
                };
                assert_eq!(
                    actual_parameters.as_slice(),
                    expected_parameters.as_ref(),
                    "{} parameter domains",
                    operation.name()
                );
                assert_eq!(*actual_result, expected_result, "{} result domain", operation.name());
            }
        }
    }

    for product in env.resolver.type_member_declarations.values() {
        if product.signature.implementation != ImplementationKind::Intrinsic {
            continue;
        }
        let owner = env
            .declarations
            .intrinsic_type_owner(&product.id.owner)
            .expect("every authored intrinsic source member belongs to an intrinsic owner");
        let operation = lookup_intrinsic_type_operation(owner, &product.id.selector)
            .unwrap_or_else(|| panic!("source intrinsic member {} has no evaluator", product.id.selector.name()));
        assert_eq!(product.signature.intrinsic, Some(operation));
    }
}

#[test]
fn source_visible_complete_pack_lane_projections_keep_canonical_member_declarations() {
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};

    let mut env = setup();
    let parameter = env.store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(decl("CompletePackSourceProjectionTest")),
        0,
        "P",
        KindId::COMPLETE_TYPE_PACK,
    ));
    let subject = env.store.parameter_form(parameter);
    assert_eq!(env.store.kind_of(subject), KindId::COMPLETE_TYPE_PACK);
    env.resolver.insert_parameter("P", subject);

    use telos_semantic::types::TypeResolver;
    let source_owner = env
        .declarations
        .intrinsic_type_owner_declaration(telos_semantic::types::type_member::IntrinsicTypeOwner::CompleteTypePack)
        .expect("canonical CompleteTypePack source owner");
    assert_eq!(source_owner, decl("CompleteTypePack"));
    assert!(
        env.resolver
            .resolve_associated_type_member(&source_owner, &TypeMemberSelector::named("Positionals"))
            .is_some(),
        "canonical Positionals source product should be admitted"
    );
    assert!(
        env.resolver
            .resolve_associated_type_member(&source_owner, &TypeMemberSelector::named("Labeled"))
            .is_some(),
        "canonical Labeled source product should be admitted"
    );

    let positionals_product = env
        .resolver
        .resolve_associated_type_member(&source_owner, &TypeMemberSelector::named("Positionals"))
        .expect("published Positionals product");
    let labeled_product = env
        .resolver
        .resolve_associated_type_member(&source_owner, &TypeMemberSelector::named("Labeled"))
        .expect("published Labeled product");
    let owner = decl("CompleteTypePack");
    let positionals_member = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::named("Positionals"));
    let labeled_member = TypeMemberDeclarationId::new(owner, TypeMemberSelector::named("Labeled"));
    assert_eq!(positionals_product.id, positionals_member);
    assert_eq!(labeled_product.id, labeled_member);
    assert_eq!(
        positionals_product.signature.intrinsic,
        Some(telos_semantic::types::type_member::IntrinsicTypeOperation::CompleteTypePackPositionals)
    );
    assert_eq!(
        labeled_product.signature.intrinsic,
        Some(telos_semantic::types::type_member::IntrinsicTypeOperation::CompleteTypePackLabeled)
    );

    let positionals_ty = env.store.type_member_projection(
        telos_semantic::types::type_member::TypeLevelProjection {
            subject: telos_semantic::types::type_member::ProjectionSubject::Type(subject),
            selector: TypeMemberSelector::named("Positionals"),
            arguments: Box::new([]),
            source_declaration: Some(positionals_product.id.clone()),
            viewer: None,
        },
        KindId::TYPE_PACK,
    );
    let labeled_ty = env.store.type_member_projection(
        telos_semantic::types::type_member::TypeLevelProjection {
            subject: telos_semantic::types::type_member::ProjectionSubject::Type(subject),
            selector: TypeMemberSelector::named("Labeled"),
            arguments: Box::new([]),
            source_declaration: Some(labeled_product.id.clone()),
            viewer: None,
        },
        KindId::LABELED_TYPE_PACK,
    );

    let TypeData::TypeMemberProjection(positionals) = env.store.get(positionals_ty) else {
        panic!("expected source-backed Positionals projection");
    };
    let TypeData::TypeMemberProjection(labeled) = env.store.get(labeled_ty) else {
        panic!("expected source-backed Labeled projection");
    };

    assert_eq!(positionals.source_declaration.as_ref(), Some(&positionals_member));
    assert_eq!(labeled.source_declaration.as_ref(), Some(&labeled_member));
    assert!(positionals.arguments.is_empty());
    assert!(labeled.arguments.is_empty());
    assert_eq!(positionals.subject, labeled.subject);
    assert!(matches!(
        &positionals.subject,
        telos_semantic::types::type_member::ProjectionSubject::Type(subject_ty) if *subject_ty == subject
    ));

    assert_eq!(env.store.kind_of(positionals_ty), KindId::TYPE_PACK);
    assert_eq!(env.store.kind_of(labeled_ty), KindId::LABELED_TYPE_PACK);
    assert_eq!(
        env.store.complete_type_pack(positionals_ty, labeled_ty).expect("published intrinsic lanes"),
        subject
    );

    let mut diagnostics = Vec::new();
    let positionals_ann = proj_ann(ref_ann("P"), "Positionals", vec![]);
    let labeled_ann = proj_ann(ref_ann("P"), "Labeled", vec![]);
    let TypeFormResolution::Ready(resolved_positionals) =
        resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &positionals_ann, &mut diagnostics)
    else {
        panic!("P::Positionals must resolve: {diagnostics:?}");
    };
    let TypeFormResolution::Ready(resolved_labeled) =
        resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &labeled_ann, &mut diagnostics)
    else {
        panic!("P::Labeled must resolve: {diagnostics:?}");
    };
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert_eq!(resolved_positionals, positionals_ty);
    assert_eq!(resolved_labeled, labeled_ty);
    assert_eq!(
        env.store
            .complete_type_pack(resolved_positionals, resolved_labeled)
            .expect("canonical lane recomposition"),
        subject
    );
}

fn setup() -> TestEnv {
    let (store, declarations, resolver, site) = setup_structural_type_member_env();
    TestEnv {
        store,
        declarations,
        resolver,
        site,
    }
}

#[test]
fn test_tuple_positionals_projection() {
    let mut env = setup();
    let int_id = env.store.nominal(decl("Int"));
    let str_id = env.store.nominal(decl("String"));

    // `(Int, String)::Positionals` -> `TypePack([Int, String])`
    let ann = proj_ann(tuple_ann(vec![(None, ref_ann("Int")), (None, ref_ann("String"))]), "Positionals", vec![]);
    let mut diags = Vec::new();
    let res = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &ann, &mut diags);
    assert_eq!(res, TypeFormResolution::Ready(env.store.type_pack(Box::new([int_id, str_id])).unwrap()));
    assert!(diags.is_empty());

    // `(Int, label: String)::Positionals` -> `TypePack([Int])`
    let mixed_ann = proj_ann(
        tuple_ann(vec![(None, ref_ann("Int")), (Some("label"), ref_ann("String"))]),
        "Positionals",
        vec![],
    );
    let res_mixed = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &mixed_ann, &mut diags);
    assert_eq!(res_mixed, TypeFormResolution::Ready(env.store.type_pack(Box::new([int_id])).unwrap()));
    assert!(diags.is_empty());

    // `()::Positionals` -> `TypePack([])`
    let unit_ann = proj_ann(tuple_ann(vec![]), "Positionals", vec![]);
    let res_unit = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &unit_ann, &mut diags);
    assert_eq!(res_unit, TypeFormResolution::Ready(env.store.type_pack(Box::new([])).unwrap()));
    assert!(diags.is_empty());
}

#[test]
fn test_tuple_labeled_projection() {
    let mut env = setup();
    let int_id = env.store.nominal(decl("Int"));
    let str_id = env.store.nominal(decl("String"));

    // `(Int, age: Int, name: String)::Labeled` -> `LabeledTypePack([age: Int, name: String])`
    let ann = proj_ann(
        tuple_ann(vec![(None, ref_ann("Int")), (Some("age"), ref_ann("Int")), (Some("name"), ref_ann("String"))]),
        "Labeled",
        vec![],
    );
    let mut diags = Vec::new();
    let res = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &ann, &mut diags);
    assert_eq!(
        res,
        TypeFormResolution::Ready(
            env.store
                .labeled_type_pack(Box::new([
                    LabeledTypePackElement {
                        label: "age".into(),
                        element: int_id,
                    },
                    LabeledTypePackElement {
                        label: "name".into(),
                        element: str_id,
                    },
                ]))
                .unwrap()
        )
    );
    assert!(diags.is_empty());
}

#[test]
fn test_tuple_subscript_indexing() {
    let mut env = setup();
    let int_id = env.store.nominal(decl("Int"));
    let str_id = env.store.nominal(decl("String"));
    let bool_id = env.store.nominal(decl("Bool"));

    // Valid tuple: positionals first, then labeled elements
    let tup = tuple_ann(vec![(None, ref_ann("Int")), (None, ref_ann("Bool")), (Some("name"), ref_ann("String"))]);

    let mut diags = Vec::new();

    // `(Int, Bool, name: String)[0]` -> `Int`
    let res0 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), 0),
        &mut diags,
    );
    assert_eq!(res0.ty(), Some(int_id));

    // `(Int, Bool, name: String)[1]` -> `Bool`
    let res1 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), 1),
        &mut diags,
    );
    assert_eq!(res1.ty(), Some(bool_id));

    // `(Int, Bool, name: String)[2]` -> `String`
    let res2 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), 2),
        &mut diags,
    );
    assert_eq!(res2.ty(), Some(str_id));

    // `(Int, Bool, name: String)[-1]` -> `String` (last element)
    let res_neg1 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), -1),
        &mut diags,
    );
    assert_eq!(res_neg1.ty(), Some(str_id));

    // `(Int, Bool, name: String)[-2]` -> `Bool`
    let res_neg2 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), -2),
        &mut diags,
    );
    assert_eq!(res_neg2.ty(), Some(bool_id));
    assert!(diags.is_empty());
}

#[test]
fn test_tuple_and_record_map_projection() {
    let mut env = setup();
    let int_id = env.store.nominal(decl("Int"));
    let str_id = env.store.nominal(decl("String"));
    let list_id = env.declarations.form(&decl("List")).unwrap();

    let mut diags = Vec::new();

    // `(Int, name: String)::Map<List>` -> `(List<Int>, name: List<String>)`
    let tup_ann = proj_ann(
        tuple_ann(vec![(None, ref_ann("Int")), (Some("name"), ref_ann("String"))]),
        "Map",
        vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))],
    );
    let res_tup = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &tup_ann, &mut diags);

    let list_int = env.store.apply_type_form(list_id, &[int_id]).unwrap();
    let list_str = env.store.apply_type_form(list_id, &[str_id]).unwrap();
    let expected_tup = env.store.tuple(Box::new([
        TupleTypeElement::unlabeled(list_int),
        TupleTypeElement::labeled("name".into(), list_str),
    ]));
    assert_eq!(res_tup.ty(), Some(expected_tup));
    assert!(diags.is_empty());

    // `{ age: Int, name: String }::Map<List>` -> `{ age: List<Int>, name: List<String> }`
    let rec_ann = proj_ann(
        record_ann(vec![("age", ref_ann("Int")), ("name", ref_ann("String"))]),
        "Map",
        vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))],
    );
    let res_rec = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &rec_ann, &mut diags);

    let expected_rec = env.store.record(Box::new([
        RecordRowField::symbol_required("age", list_int),
        RecordRowField::symbol_required("name", list_str),
    ]));
    assert_eq!(res_rec.ty(), Some(expected_rec));
    assert!(diags.is_empty());
}

#[test]
fn record_fields_projection_preserves_exact_row_identity() {
    use telos_semantic::declarations::{DeclarationTypeBinding, DeclarationTypeInfo};
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::parameter::{GenericBinderHeader, GenericParameterMode, GenericSignature};
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::types::row::RecordRowTail;
    use telos_semantic::types::store::StaticArgument;
    use telos_semantic::types::type_member::{ProjectionSubject, TypeMemberDeclarationId, TypeMemberSelector};

    let mut env = setup();
    let source_shape = record_ann(vec![("name", ref_ann("String")), ("age", ref_ann("Int"))]);
    let mut diagnostics = Vec::new();
    let TypeFormResolution::Ready(source_record) =
        resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &source_shape, &mut diagnostics)
    else {
        panic!("the concrete Record shape should resolve: {diagnostics:?}");
    };
    let TypeData::Record(source_row) = env.store.get(source_record) else {
        panic!("the source shape should be a structural Record");
    };
    let source_row = *source_row;

    let fields = proj_ann(ref_ann("KnownRecord"), "Fields", vec![]);
    env.resolver.insert_type_form_binding("KnownRecord", source_record);
    diagnostics.clear();
    let TypeFormResolution::Ready(fields) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &fields, &mut diagnostics) else {
        panic!("Record::Fields should remain a source-selected row projection: {diagnostics:?}");
    };
    let TypeData::TypeMemberProjection(fields_projection) = env.store.get(fields) else {
        panic!("Record::Fields should remain a row-valued type-member projection");
    };
    let expected_member = TypeMemberDeclarationId::new(decl("Record"), TypeMemberSelector::named("Fields"));
    assert_eq!(fields_projection.source_declaration.as_ref(), Some(&expected_member));
    assert!(matches!(&fields_projection.subject, ProjectionSubject::Type(subject) if *subject == source_record));

    let mut exporter = telos_semantic::metadata::MetadataExporter::new(&env.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic);
    let fields_node = exporter
        .export_type_form(fields)
        .expect("source-authored Record::Fields projection is exportable");
    let bundle = exporter.build_bundle(&[]).expect("source-authored projection metadata");
    let telos_type_meta::type_node::TypeNode::TypeMemberProjection(exported) = &bundle.types[fields_node.0 as usize].form else {
        panic!("expected exported type-member projection");
    };
    let exported_member = exported
        .source_declaration
        .as_ref()
        .expect("public source projection retains its member identity");
    let expected_stable_member = telos_type_meta::identity::StableTypeMemberRef {
        owner: telos_semantic::metadata::stable_identity::to_stable_declaration(&expected_member.owner),
        selector: expected_member.selector.name().into(),
    };
    assert_eq!(exported_member, &expected_stable_member);
    telos_type_meta::validate::validate_metadata_bundle(&bundle, &telos_type_meta::validate::ValidationLimits::default())
        .expect("source-member projection bundle validates");

    let TypeFormResolution::Ready(reapplied) = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &record_expansion_application(proj_ann(ref_ann("KnownRecord"), "Fields", vec![])),
        &mut diagnostics,
    ) else {
        panic!("Record<**Record::Fields> should retain the known row: {diagnostics:?}");
    };
    assert!(matches!(env.store.get(reapplied), TypeData::Record(row) if *row == source_row));

    let family = decl("RecordFamily");
    let family_owner = TypeParameterOwner::Declaration(family.clone());
    let family_parameter = env
        .store
        .intern_type_parameter(TypeParameterData::new(family_owner.clone(), 0, "Fs", KindId::RECORD_ROW).with_mode(GenericParameterMode::LabeledPack));
    let family_signature =
        GenericSignature::new(family_owner, Box::new([family_parameter])).with_parameter_modes(Box::new([GenericParameterMode::LabeledPack]));
    let family_kind = env.store.arrow_kind(vec![KindId::RECORD_ROW].into_boxed_slice(), KindId::TYPE);
    let family_form = env.store.nominal_form(family.clone(), family_kind);
    env.declarations.insert(DeclarationTypeInfo {
        declaration: family.clone(),
        form: family_form,
        class_object_type: Some(env.store.class_object_type(family.clone())),
        kind: family_kind,
        binding: DeclarationTypeBinding::ordinary(),
        generic_binder_header: Some(GenericBinderHeader::from_signature(&env.store, &family_signature)),
        generic_signature: Some(family_signature),
        supertype_template: None,
    });
    env.resolver.insert("RecordFamily", family);
    let TypeFormResolution::Ready(reapplied_family) = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &TypeAnnotation {
            expr: TypeAnnotationExpr::Application {
                origin: Box::new(ref_ann("RecordFamily")),
                arguments: vec![telos_ast::ast::GenericArgumentSyntax::Expansion(telos_ast::ast::TypePackExpansionSyntax {
                    mode: telos_ast::ast::ExpansionMode::Labeled,
                    operator_range: RANGE,
                    operand: proj_ann(ref_ann("KnownRecord"), "Fields", vec![]),
                    range: RANGE,
                })],
                range: RANGE,
            },
            range: RANGE,
        },
        &mut diagnostics,
    ) else {
        panic!("RecordFamily<**Record::Fields> should preserve its row argument: {diagnostics:?}");
    };
    let TypeData::Applied { arguments, .. } = env.store.get(reapplied_family) else {
        panic!("the custom Record family application should remain nominal");
    };
    assert!(matches!(arguments.as_ref(), [StaticArgument::RecordRow(row)] if *row == source_row));

    let family = env.declarations.form(&decl("Record")).expect("canonical Record family form");
    let applied_subject = env
        .store
        .apply_static_form(family, &[StaticArgument::RecordRow(source_row)])
        .expect("Record row application");
    env.resolver.insert_type_form_binding("AppliedRecord", applied_subject);
    let applied_fields = proj_ann(ref_ann("AppliedRecord"), "Fields", vec![]);
    diagnostics.clear();
    let TypeFormResolution::Ready(_applied_fields_type) =
        resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &applied_fields, &mut diagnostics)
    else {
        panic!("applied Record::Fields should retain its row argument: {diagnostics:?}");
    };
    let TypeFormResolution::Ready(reapplied) = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &record_expansion_application(applied_fields),
        &mut diagnostics,
    ) else {
        panic!("Record<**(Record<**Fs>::Fields)> should resolve: {diagnostics:?}");
    };
    assert!(matches!(env.store.get(reapplied), TypeData::Record(row) if *row == source_row));

    let owner = TypeParameterOwner::Declaration(decl("RecordFieldsMap"));
    let parameter = env.store.intern_type_parameter(TypeParameterData::new(owner, 0, "Fs", KindId::RECORD_ROW));
    env.resolver.insert_record_row_binding("Fs", parameter);
    let mapped = proj_ann(ref_ann("Fs"), "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);
    diagnostics.clear();
    let TypeFormResolution::Ready(mapped) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &mapped, &mut diagnostics) else {
        panic!("RecordFields::Map should accept a RecordFields binder: {diagnostics:?}");
    };
    assert_eq!(env.store.kind_of(mapped), KindId::RECORD_ROW);
    let TypeData::TypeMemberProjection(mapped_projection) = env.store.get(mapped) else {
        panic!("a symbolic RecordFields::Map should remain a row-domain projection");
    };
    let expected_row_owner = env
        .declarations
        .intrinsic_type_owner_declaration(telos_semantic::types::type_member::IntrinsicTypeOwner::RecordRow)
        .expect("canonical RecordFields owner");
    let expected_row_member = TypeMemberDeclarationId::new(expected_row_owner, TypeMemberSelector::named("Map"));
    assert_eq!(mapped_projection.source_declaration.as_ref(), Some(&expected_row_member));
    assert!(matches!(&mapped_projection.subject, ProjectionSubject::RecordRow(row) if env.store.record_row(*row).tail == RecordRowTail::Parameter(parameter)));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");

    env.resolver.insert_parameter("MappedFs", mapped);
    let twice = proj_ann(ref_ann("MappedFs"), "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("Option"))]);
    let TypeFormResolution::Ready(twice) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &twice, &mut diagnostics) else {
        panic!("composed RecordFields::Map should resolve: {diagnostics:?}");
    };
    assert_eq!(env.store.kind_of(twice), KindId::RECORD_ROW);
    let TypeData::TypeMemberProjection(twice_projection) = env.store.get(twice) else {
        panic!("a composed symbolic RecordFields::Map should remain a row-domain projection");
    };
    assert_eq!(twice_projection.source_declaration.as_ref(), Some(&expected_row_member));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn symbolic_pack_maps_preserve_domain_and_source_member_identity() {
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::types::type_member::{IntrinsicTypeOwner, TypeMemberDeclarationId, TypeMemberSelector};

    let mut env = setup();
    for (name, kind, expected_family) in [
        ("Ts", KindId::TYPE_PACK, IntrinsicTypeOwner::TypePack),
        ("Ls", KindId::LABELED_TYPE_PACK, IntrinsicTypeOwner::LabeledTypePack),
        ("Es", KindId::COMPLETE_TYPE_PACK, IntrinsicTypeOwner::CompleteTypePack),
    ] {
        let parameter = env.store.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(decl("SymbolicPackMaps")),
            kind.index() as u32,
            name,
            kind,
        ));
        let form = env.store.parameter_form(parameter);
        env.resolver.insert_parameter(name, form);
        let mut diagnostics = Vec::new();
        let mapped = proj_ann(ref_ann(name), "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);
        let TypeFormResolution::Ready(mapped) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &mapped, &mut diagnostics)
        else {
            panic!("symbolic pack Map must resolve: {diagnostics:?}");
        };
        assert_eq!(env.store.kind_of(mapped), kind);
        let TypeData::TypeMemberProjection(projection) = env.store.get(mapped) else {
            panic!("symbolic mapping must remain a projection");
        };
        let expected_owner = env
            .declarations
            .intrinsic_type_owner_declaration(expected_family)
            .expect("canonical source owner");
        let expected_member = TypeMemberDeclarationId::new(expected_owner, TypeMemberSelector::named("Map"));
        assert_eq!(projection.source_declaration.as_ref(), Some(&expected_member));
        // A second mapping exercises projection subjects, not only binders.
        env.resolver.insert_parameter("Mapped", mapped);
        let twice = proj_ann(ref_ann("Mapped"), "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("Option"))]);
        let TypeFormResolution::Ready(twice) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &twice, &mut diagnostics) else {
            panic!("composed pack Map must resolve: {diagnostics:?}");
        };
        assert_eq!(env.store.kind_of(twice), kind);
        let TypeData::TypeMemberProjection(twice_projection) = env.store.get(twice) else {
            panic!("composed symbolic mapping must remain a projection");
        };
        assert_eq!(twice_projection.source_declaration.as_ref(), Some(&expected_member));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }
}

#[test]
fn test_map_rejects_non_constructor_argument() {
    let mut env = setup();
    let ann = proj_ann(
        tuple_ann(vec![(None, ref_ann("Int"))]),
        "Map",
        vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("Int"))],
    );
    let mut diags = Vec::new();

    let result = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &ann, &mut diags);

    assert_eq!(result, TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
}

#[test]
fn test_at_rejects_non_integer_argument() {
    let mut env = setup();
    let ann = proj_ann(
        tuple_ann(vec![(None, ref_ann("Int"))]),
        "At",
        vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("Option"))],
    );
    let mut diags = Vec::new();

    let result = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &ann, &mut diags);

    assert_eq!(result, TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
}

#[test]
fn type_member_value_type_parameters_and_results_publish_static_value_domains() {
    use telos_semantic::types::type_member::TypeMemberDomain;

    let mut env = setup();
    let module = ModuleId::universe_root();
    let field_key_decl = DeclarationId::new(module.clone(), "FieldKey".into());
    let field_lookup_decl = DeclarationId::new(module.clone(), "FieldLookup".into());
    let header_fk = telos_semantic::declarations::NominalDeclarationHeader::from_signature(&mut env.store, field_key_decl.clone(), None);
    env.declarations.insert(header_fk.into_type_info(None));
    let header_fl = telos_semantic::declarations::NominalDeclarationHeader::from_signature(&mut env.store, field_lookup_decl.clone(), None);
    env.declarations.insert(header_fl.into_type_info(None));
    env.resolver.insert("FieldKey", field_key_decl.clone());
    env.resolver.insert("FieldLookup", field_lookup_decl.clone());

    let field_key_ty = env.store.nominal_type(field_key_decl);
    let field_lookup_ty = env.store.nominal_type(field_lookup_decl);

    let owner = DeclarationId::new(module.clone(), "UnorderedShape".into());
    let def = telos_ast::ast::TypeMemberDef {
        selector: telos_ast::ast::TypeMemberSelectorSyntax::Named {
            name: "Lookup".to_string(),
            range: RANGE,
        },
        parameters: vec![telos_ast::ast::TypeMemberParameterSyntax {
            name: "K".to_string(),
            name_range: RANGE,
            domain: telos_ast::ast::TypeMemberParameterDomainSyntax::ConstType(ref_ann("FieldKey")),
            range: RANGE,
        }],
        result: telos_ast::ast::TypeMemberResultSyntax::Type(ref_ann("FieldLookup")),
        where_clause: None,
        implementation: telos_common::modifier::ImplementationKind::Telos,
        implementation_range: None,
        attributes: Vec::new(),
        range: RANGE,
    };

    let (product, diags) = telos_semantic::checker::type_member_declaration::build_type_member_declaration(
        &mut env.store,
        &owner,
        &def,
        &env.declarations,
        &env.resolver,
        &module,
    );
    assert!(diags.is_empty(), "unexpected diagnostics: {diags:?}");
    let product = product.expect("type member declaration product");
    assert_eq!(product.signature.parameters.len(), 1);
    assert_eq!(product.signature.parameters[0].domain, TypeMemberDomain::ValueType(field_key_ty));
    assert_eq!(product.signature.result_domain, TypeMemberDomain::ValueType(field_lookup_ty));
}

#[test]
fn domain_neutral_member_projections_validate_values_and_keep_type_store_clean() {
    use telos_common::modifier::ImplementationKind;
    use telos_semantic::member_projection::{
        MemberDeclarationIdentity, MemberProjection, MemberProjectionArgument, MemberProjectionSubject, StaticMemberProjectionOutcome,
        validate_member_projection_arguments,
    };
    use telos_semantic::static_value::StaticValueStore;
    use telos_semantic::types::type_member::{
        ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberDomain, TypeMemberParameter, TypeMemberSelector,
        TypeMemberSignature,
    };
    use telos_semantic::{KindId, StaticValueDomain};

    let mut env = setup();
    let mut values = StaticValueStore::new();

    let owner = decl("UnorderedShape");
    let field_key_decl = decl("FieldKey");
    let field_key_ty = env.store.nominal_type(field_key_decl);
    let field_lookup_decl = decl("FieldLookup");
    let field_lookup_ty = env.store.nominal_type(field_lookup_decl);

    let signature = TypeMemberSignature {
        selector: TypeMemberSelector::named("Lookup"),
        intrinsic: None,
        parameters: Box::new([TypeMemberParameter {
            name: "K".into(),
            domain: TypeMemberDomain::ValueType(field_key_ty),
        }]),
        result_domain: TypeMemberDomain::ValueType(field_lookup_ty),
        implementation: ImplementationKind::Intrinsic,
        associated_data: None,
    };

    let sym_val = values.intern_symbol("age");
    let str_val = values.intern_string("age");
    let int_val = values.intern_int(42);
    let bool_val = values.intern_bool(true);
    let unit_val = values.intern_unit();

    // 1. Closed FieldKey arguments validate
    assert!(
        validate_member_projection_arguments(
            &mut env.store,
            &values,
            &signature,
            &[MemberProjectionArgument::Value(sym_val)],
            Some(field_key_ty),
        )
        .is_ok()
    );

    assert!(
        validate_member_projection_arguments(
            &mut env.store,
            &values,
            &signature,
            &[MemberProjectionArgument::Value(str_val)],
            Some(field_key_ty),
        )
        .is_ok()
    );

    assert!(
        validate_member_projection_arguments(
            &mut env.store,
            &values,
            &signature,
            &[MemberProjectionArgument::Value(int_val)],
            Some(field_key_ty),
        )
        .is_ok()
    );

    assert!(
        validate_member_projection_arguments(
            &mut env.store,
            &values,
            &signature,
            &[MemberProjectionArgument::Value(bool_val)],
            Some(field_key_ty),
        )
        .is_ok()
    );

    // 2. Wrong ordinary value type (Unit) is rejected
    assert!(
        validate_member_projection_arguments(
            &mut env.store,
            &values,
            &signature,
            &[MemberProjectionArgument::Value(unit_val)],
            Some(field_key_ty),
        )
        .is_err()
    );

    // 3. String/Int/Bool/Symbol remain distinct
    assert_ne!(sym_val, str_val);
    assert_ne!(sym_val, int_val);
    assert_ne!(sym_val, bool_val);

    // 4. Stuck Product::Shape projection can be represented without TypeId fabrication
    let shape_decl = decl("ProductShape");
    let shape_ty = env.store.nominal_type(shape_decl);
    let stuck_proj = MemberProjection {
        subject: MemberProjectionSubject::Type(env.store.unit()),
        member: MemberDeclarationIdentity::TypeMember(TypeMemberDeclarationId::new(owner, TypeMemberSelector::named("Shape"))),
        arguments: Box::new([]),
        evidence: None,
        result_domain: StaticValueDomain::ValueType(shape_ty),
    };
    let outcome = StaticMemberProjectionOutcome::Stuck(stuck_proj.clone());
    assert!(outcome.is_stuck());
    assert_eq!(outcome.as_reduced_kinded(), None);
    assert_eq!(outcome.as_reduced_value(), None);

    // 5. TypeStore remains clean of StaticValueRef
    let proj = TypeLevelProjection {
        subject: ProjectionSubject::Type(env.store.unit()),
        selector: TypeMemberSelector::named("At"),
        arguments: Box::new([TypeMemberArgument::Type(env.store.const_int(0))]),
        source_declaration: None,
        viewer: None,
    };
    let proj_ty = env.store.type_member_projection(proj, KindId::TYPE);
    assert!(matches!(env.store.get(proj_ty), TypeData::TypeMemberProjection(_)));
}

#[test]
fn obsolete_source_declaration_does_not_receive_intrinsic_normalization() {
    use telos_modules::identity::{ModuleComponent, ModulePath};
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector};

    let mut env = setup();
    let int_ty = env.store.nominal(decl("Int"));
    let string_ty = env.store.nominal(decl("String"));
    let list_form = env.declarations.form(&decl("List")).expect("canonical List form");
    let pos = env.store.type_pack(Box::new([int_ty])).expect("positional lane");
    let lab = env
        .store
        .labeled_type_pack(Box::new([LabeledTypePackElement {
            label: "a".into(),
            element: string_ty,
        }]))
        .expect("labeled lane");
    let complete = env.store.complete_type_pack(pos, lab).expect("complete pack");

    let obsolete_owner = DeclarationId::new(
        ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("collection").unwrap(),
            ModuleComponent::from_identifier("tuple").unwrap(),
        ])),
        "CompleteTypePack".into(),
    );
    let obsolete_member = TypeMemberDeclarationId::new(obsolete_owner, TypeMemberSelector::named("Map"));
    let proj_ty = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(complete),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(obsolete_member.clone()),
            viewer: None,
        },
        telos_semantic::types::id::KindId::COMPLETE_TYPE_PACK,
    );

    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let empty_hier = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &empty_hier,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);
    assert_eq!(
        normalize_type(&mut env.store, proj_ty, &mut context),
        ProjectionNormalizationResult::Symbolic(proj_ty),
        "obsolete source declaration must not be treated as canonical CompleteTypePack::Map authority"
    );
}

#[test]
fn ordinary_source_member_preserves_authored_authority_across_selector_collisions() {
    use telos_common::modifier::ImplementationKind;
    use telos_common::selector::SelectorBase;
    use telos_semantic::associated::{AssociatedFamilyInfo, AssociatedFamilyKind, AssociatedMemberId, AssociatedSurface};
    use telos_semantic::db::product::TypeMemberDeclarationProduct;
    use telos_semantic::declarations::{DeclarationTypeBinding, DeclarationTypeInfo};
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberDomain, TypeMemberParameter, TypeMemberSelector, TypeMemberSignature};

    let mut env = setup();
    let owner = decl("Geometry");
    let form = env.store.nominal_type(owner.clone());
    env.declarations.insert(DeclarationTypeInfo {
        declaration: owner.clone(),
        form,
        class_object_type: Some(env.store.class_object_type(owner.clone())),
        kind: KindId::TYPE,
        binding: DeclarationTypeBinding::ordinary(),
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    });
    env.resolver.insert("Geometry", owner.clone());

    let type_to_type = env.store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
    let map_member = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::named("Map"));
    let surface_member = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::named("Surface"));
    let mut surface = AssociatedSurface::new(owner.clone());
    for (name, member_id, parameters) in [
        (
            "Map",
            map_member.clone(),
            vec![TypeMemberParameter {
                name: "F".into(),
                domain: TypeMemberDomain::Kind(type_to_type),
            }],
        ),
        ("Surface", surface_member.clone(), Vec::new()),
    ] {
        let product = std::sync::Arc::new(TypeMemberDeclarationProduct {
            id: member_id.clone(),
            signature: TypeMemberSignature {
                selector: member_id.selector.clone(),
                parameters: parameters.into_boxed_slice(),
                result_domain: TypeMemberDomain::Kind(KindId::TYPE),
                intrinsic: None,
                implementation: ImplementationKind::Telos,
                associated_data: None,
            },
            source_range: RANGE,
        });
        surface.families.insert(
            SelectorBase::Named(name.into()),
            AssociatedFamilyInfo {
                id: telos_semantic::identity::AssociatedFamilyId::new(owner.clone(), SelectorBase::Named(name.into())),
                kind: AssociatedFamilyKind::TypeMember,
                members: Box::new([AssociatedMemberId::TypeMember(member_id.clone())]),
            },
        );
        env.resolver.type_member_declarations.insert(member_id, product);
    }
    env.resolver.associated_surfaces.insert(owner, std::sync::Arc::new(surface));

    let mut diagnostics = Vec::new();
    let map_ann = proj_ann(ref_ann("Geometry"), "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);
    let TypeFormResolution::Ready(map_ty) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &map_ann, &mut diagnostics) else {
        panic!("ordinary Geometry::Map must resolve: {diagnostics:?}");
    };
    assert!(matches!(
        env.store.get(map_ty),
        TypeData::TypeMemberProjection(proj) if proj.source_declaration.as_ref() == Some(&map_member)
    ));

    let surface_ann = proj_ann(ref_ann("Geometry"), "Surface", vec![]);
    let TypeFormResolution::Ready(surface_ty) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &surface_ann, &mut diagnostics)
    else {
        panic!("ordinary Geometry::Surface must resolve: {diagnostics:?}");
    };
    assert!(matches!(
        env.store.get(surface_ty),
        TypeData::TypeMemberProjection(proj) if proj.source_declaration.as_ref() == Some(&surface_member)
    ));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn concrete_and_composed_record_row_maps_preserve_keys_presence_and_openness() {
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::row::{AnonymousRecordRemainder, RecordRowTail, StructuralMemberPresence};
    use telos_semantic::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector};

    let mut env = setup();
    let int_ty = env.store.nominal(decl("Int"));
    let string_ty = env.store.nominal(decl("String"));
    let bool_ty = env.store.nominal(decl("Bool"));
    let list_form = env.declarations.form(&decl("List")).expect("List form");
    let option_form = env.declarations.form(&decl("Option")).expect("Option form");
    let expected_list_int = env.store.apply_type_form(list_form, &[int_ty]).expect("List<Int>");
    let expected_list_string = env.store.apply_type_form(list_form, &[string_ty]).expect("List<String>");
    let expected_option_list_int = env.store.apply_type_form(option_form, &[expected_list_int]).expect("Option<List<Int>>");
    let expected_option_list_string = env.store.apply_type_form(option_form, &[expected_list_string]).expect("Option<List<String>>");

    // 1. Closed concrete record `{ id: Int, name?: String }`: R::Fields::Map<List>
    let closed_rec = env
        .store
        .record_row_type_checked(
            vec![
                RecordRowField::symbol_required("id", int_ty),
                RecordRowField::symbol_optional("name", string_ty),
            ],
            RecordRowTail::Closed,
        )
        .expect("closed row");
    env.resolver.insert_type_form_binding("ClosedRec", closed_rec);

    let mut diagnostics = Vec::new();
    let mapped_fields_ann = proj_ann(
        proj_ann(ref_ann("ClosedRec"), "Fields", vec![]),
        "Map",
        vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))],
    );
    let TypeFormResolution::Ready(mapped_fields) = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &mapped_fields_ann,
        &mut diagnostics,
    ) else {
        panic!("ClosedRec::Fields::Map<List> must resolve: {diagnostics:?}");
    };
    assert_eq!(env.store.kind_of(mapped_fields), KindId::RECORD_ROW);

    let reapplied_ann = TypeAnnotation {
        expr: TypeAnnotationExpr::Application {
            origin: Box::new(ref_ann("Record")),
            arguments: vec![telos_ast::ast::GenericArgumentSyntax::Expansion(telos_ast::ast::TypePackExpansionSyntax {
                mode: telos_ast::ast::ExpansionMode::Labeled,
                operator_range: RANGE,
                operand: mapped_fields_ann.clone(),
                range: RANGE,
            })],
            range: RANGE,
        },
        range: RANGE,
    };
    let TypeFormResolution::Ready(reapplied_rec) =
        resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &reapplied_ann, &mut diagnostics)
    else {
        panic!("Record<**(ClosedRec::Fields::Map<List>)> must resolve: {diagnostics:?}");
    };
    let TypeData::Record(mapped_row_id) = env.store.get(reapplied_rec) else {
        panic!("expected concrete mapped Record, got {:?}", env.store.get(reapplied_rec));
    };
    let mapped_row = env.store.record_row(*mapped_row_id);
    assert_eq!(mapped_row.tail, RecordRowTail::Closed);
    assert_eq!(mapped_row.fields.len(), 2);
    assert_eq!(mapped_row.fields[0].key.as_symbol(), Some("id"));
    assert_eq!(mapped_row.fields[0].ty, expected_list_int);
    assert_eq!(mapped_row.fields[0].presence, StructuralMemberPresence::Required);
    assert_eq!(mapped_row.fields[1].key.as_symbol(), Some("name"));
    assert_eq!(mapped_row.fields[1].ty, expected_list_string);
    assert_eq!(mapped_row.fields[1].presence, StructuralMemberPresence::Optional);

    // Chained map: ClosedRec::Fields::Map<List>::Map<Option>
    let chained_ann = proj_ann(mapped_fields_ann, "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("Option"))]);
    let chained_reapplied_ann = TypeAnnotation {
        expr: TypeAnnotationExpr::Application {
            origin: Box::new(ref_ann("Record")),
            arguments: vec![telos_ast::ast::GenericArgumentSyntax::Expansion(telos_ast::ast::TypePackExpansionSyntax {
                mode: telos_ast::ast::ExpansionMode::Labeled,
                operator_range: RANGE,
                operand: chained_ann,
                range: RANGE,
            })],
            range: RANGE,
        },
        range: RANGE,
    };
    let TypeFormResolution::Ready(chained_rec) = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &chained_reapplied_ann,
        &mut diagnostics,
    ) else {
        panic!("Record<**(ClosedRec::Fields::Map<List>::Map<Option>)> must resolve: {diagnostics:?}");
    };
    let TypeData::Record(chained_row_id) = env.store.get(chained_rec) else {
        panic!("expected chained mapped Record");
    };
    let chained_row = env.store.record_row(*chained_row_id);
    assert_eq!(chained_row.fields[0].ty, expected_option_list_int);
    assert_eq!(chained_row.fields[1].ty, expected_option_list_string);

    // 2. Empty closed row: {}::Fields::Map<List> -> {}
    let empty_rec = env.store.record(Box::new([]));
    env.resolver.insert_type_form_binding("EmptyRec", empty_rec);
    let empty_mapped_ann = TypeAnnotation {
        expr: TypeAnnotationExpr::Application {
            origin: Box::new(ref_ann("Record")),
            arguments: vec![telos_ast::ast::GenericArgumentSyntax::Expansion(telos_ast::ast::TypePackExpansionSyntax {
                mode: telos_ast::ast::ExpansionMode::Labeled,
                operator_range: RANGE,
                operand: proj_ann(
                    proj_ann(ref_ann("EmptyRec"), "Fields", vec![]),
                    "Map",
                    vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))],
                ),
                range: RANGE,
            })],
            range: RANGE,
        },
        range: RANGE,
    };
    let TypeFormResolution::Ready(empty_mapped_rec) =
        resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &empty_mapped_ann, &mut diagnostics)
    else {
        panic!("empty RecordFields::Map must resolve: {diagnostics:?}");
    };
    assert_eq!(empty_mapped_rec, empty_rec);

    // 3. Open row with symbolic parameter tail remains symbolic
    let row_owner = TypeParameterOwner::Declaration(decl("OpenRowMapTest"));
    let row_param = env
        .store
        .intern_type_parameter(TypeParameterData::new(row_owner, 0, "Rest", KindId::RECORD_ROW));
    let open_row = env
        .store
        .record_row_checked(vec![RecordRowField::symbol_required("id", int_ty)], RecordRowTail::Parameter(row_param))
        .expect("open row");
    let row_fields_owner = env
        .declarations
        .intrinsic_type_owner_declaration(telos_semantic::types::type_member::IntrinsicTypeOwner::RecordRow)
        .expect("canonical RecordFields owner");
    let row_map_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::RecordRow(open_row),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(TypeMemberDeclarationId::new(row_fields_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::RECORD_ROW,
    );
    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let empty_hier = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &empty_hier,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);
    assert_eq!(
        normalize_type(&mut env.store, row_map_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(row_map_proj)
    );

    // 4. Typed anonymous remainder `{ id: Int | **[String]: Bool }` maps both fields and tail value type
    let typed_open_row = env
        .store
        .record_row_checked(
            vec![RecordRowField::symbol_required("id", int_ty)],
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: string_ty,
                value_type: bool_ty,
            }),
        )
        .expect("typed open row");
    let typed_row_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::RecordRow(typed_open_row),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(TypeMemberDeclarationId::new(row_fields_owner, TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::RECORD_ROW,
    );
    let expected_list_bool = env.store.apply_type_form(list_form, &[bool_ty]).expect("List<Bool>");
    let ProjectionNormalizationResult::Normalized(typed_mapped_fields) = normalize_type(&mut env.store, typed_row_proj, &mut context) else {
        panic!("typed anonymous remainder row should normalize");
    };
    let expected_typed_rec = env
        .store
        .record_row_type_checked(
            vec![RecordRowField::symbol_required("id", expected_list_int)],
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: string_ty,
                value_type: expected_list_bool,
            }),
        )
        .expect("expected mapped typed row");
    let TypeData::TypeMemberProjection(fields_proj) = env.store.get(typed_mapped_fields) else {
        panic!("expected canonical Record::Fields projection wrapper");
    };
    assert_eq!(fields_proj.subject, ProjectionSubject::Type(expected_typed_rec));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn forged_record_fields_source_owner_cannot_reduce_intrinsic_projection() {
    use telos_semantic::declarations::{DeclarationTypeBinding, DeclarationTypeInfo};
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::parameter::{GenericBinderHeader, GenericParameterMode, GenericSignature, TypeParameterData, TypeParameterOwner};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::row::RecordRowTail;
    use telos_semantic::types::store::StaticArgument;
    use telos_semantic::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector};

    let mut env = setup();
    let int_ty = env.store.nominal(decl("Int"));
    let string_ty = env.store.nominal(decl("String"));
    let bool_ty = env.store.nominal(decl("Bool"));
    let list_form = env.declarations.form(&decl("List")).expect("List form");

    let source_record = env
        .store
        .record_row_type_checked(
            vec![
                RecordRowField::symbol_required("name", string_ty),
                RecordRowField::symbol_required("age", int_ty),
            ],
            RecordRowTail::Closed,
        )
        .expect("source record type");
    let TypeData::Record(source_row) = *env.store.get(source_record) else {
        panic!("expected structural Record");
    };

    // Register a different nominal declaration that is NOT canonical Record,
    // including an applied RecordFields-parameterized shell.
    let fake_owner = decl("FakeRecord");
    let fake_param_owner = TypeParameterOwner::Declaration(fake_owner.clone());
    let fake_param = env
        .store
        .intern_type_parameter(TypeParameterData::new(fake_param_owner.clone(), 0, "Fs", KindId::RECORD_ROW).with_mode(GenericParameterMode::LabeledPack));
    let fake_signature = GenericSignature::new(fake_param_owner, Box::new([fake_param])).with_parameter_modes(Box::new([GenericParameterMode::LabeledPack]));
    let fake_kind = env.store.arrow_kind(vec![KindId::RECORD_ROW].into_boxed_slice(), KindId::TYPE);
    let fake_form = env.store.nominal_form(fake_owner.clone(), fake_kind);
    env.declarations.insert(DeclarationTypeInfo {
        declaration: fake_owner.clone(),
        form: fake_form,
        class_object_type: Some(env.store.class_object_type(fake_owner.clone())),
        kind: fake_kind,
        binding: DeclarationTypeBinding::ordinary(),
        generic_binder_header: Some(GenericBinderHeader::from_signature(&env.store, &fake_signature)),
        generic_signature: Some(fake_signature),
        supertype_template: None,
    });
    let fake_applied = env
        .store
        .apply_static_form(fake_form, &[StaticArgument::RecordRow(source_row)])
        .expect("applied fake record family");

    let forged_member = TypeMemberDeclarationId::new(fake_owner, TypeMemberSelector::named("Fields"));
    let row_fields_owner = env
        .declarations
        .intrinsic_type_owner_declaration(telos_semantic::types::type_member::IntrinsicTypeOwner::RecordRow)
        .expect("canonical RecordFields owner");
    let row_map_member = TypeMemberDeclarationId::new(row_fields_owner, TypeMemberSelector::named("Map"));

    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let empty_hier = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &empty_hier,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    for (label, subject) in [("structural record", source_record), ("fake applied nominal", fake_applied)] {
        let forged_fields = env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(subject),
                selector: TypeMemberSelector::named("Fields"),
                arguments: Box::new([]),
                source_declaration: Some(forged_member.clone()),
                viewer: None,
            },
            KindId::RECORD_ROW,
        );

        assert_eq!(
            normalize_type(&mut env.store, forged_fields, &mut context),
            ProjectionNormalizationResult::Symbolic(forged_fields),
            "{label}: direct normalization of forged Record::Fields must stay symbolic"
        );

        // Defeat the selected_record_fields_row() shortcut via Record tail normalization:
        // `{ extra: Bool | **forged_fields }` must NOT flatten `source_row` into its fields.
        let tail_wrapped_record = env
            .store
            .record_row_type_checked(
                vec![RecordRowField::symbol_required("extra", bool_ty)],
                RecordRowTail::Projection(forged_fields),
            )
            .expect("record with projection tail");
        assert_eq!(
            normalize_type(&mut env.store, tail_wrapped_record, &mut context),
            ProjectionNormalizationResult::Symbolic(tail_wrapped_record),
            "{label}: normalizing a Record whose tail is a forged Fields projection must not leak source_row"
        );

        // Defeat selected_record_fields_row() via RecordRowMap (`forged_fields::Map<List>`):
        let mapped_forged = env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(forged_fields),
                selector: TypeMemberSelector::named("Map"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: Some(row_map_member.clone()),
                viewer: None,
            },
            KindId::RECORD_ROW,
        );
        assert_eq!(
            normalize_type(&mut env.store, mapped_forged, &mut context),
            ProjectionNormalizationResult::Symbolic(mapped_forged),
            "{label}: RecordRowMap over a forged Fields projection must not reduce source_row"
        );

        // Defeat selected_record_fields_row() via Record<**forged_fields> annotation formation:
        env.resolver.insert_type_form_binding("ForgedFields", forged_fields);
        let mut diagnostics = Vec::new();
        let TypeFormResolution::Ready(reapplied) = resolve_type_form(
            &mut env.store,
            &env.declarations,
            &env.resolver,
            &env.site,
            &record_expansion_application(ref_ann("ForgedFields")),
            &mut diagnostics,
        ) else {
            panic!("{label}: Record<**ForgedFields> should preserve symbolic projection tail: {diagnostics:?}");
        };
        let TypeData::Record(reapplied_row) = env.store.get(reapplied) else {
            panic!("expected Record form");
        };
        assert_ne!(
            *reapplied_row, source_row,
            "{label}: Record<**ForgedFields> must not reduce forged projection to source_row"
        );
        assert_eq!(
            env.store.record_row(*reapplied_row).tail,
            RecordRowTail::Projection(forged_fields),
            "{label}: forged Fields projection must remain an unreduced projection tail"
        );
    }
}

#[test]
fn structural_maps_never_treat_transform_application_failure_as_identity() {
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::row::{RecordRowTail, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry};
    use telos_semantic::types::store::{CallableParameterType, CallableType};
    use telos_semantic::types::type_lambda::ScopedTypeData;
    use telos_semantic::types::type_member::{
        IntrinsicTypeOwner, ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector,
    };

    let mut env = setup();
    let int_ty = env.store.nominal(decl("Int"));
    let string_ty = env.store.nominal(decl("String"));

    // Construct a Type -> Type lambda whose body fails application with TypeApplicationError
    // (Record expects RecordFields, not Type).
    let record_form = env.declarations.form(&decl("Record")).expect("canonical Record form");
    let origin_scoped = env.store.arena_mut().intern_scoped(ScopedTypeData::Free(record_form));
    let bound_arg = env.store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
    let bad_body = env.store.arena_mut().intern_scoped(ScopedTypeData::Applied {
        origin: origin_scoped,
        arguments: Box::new([bound_arg]),
    });
    let bad_transform = env.store.lambda(Box::new([KindId::TYPE]), bad_body, KindId::TYPE);
    let type_to_type = env.store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
    assert_eq!(env.store.kind_of(bad_transform), type_to_type);
    assert!(env.store.apply_type_form(bad_transform, &[int_ty]).is_err());

    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let empty_hier = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &empty_hier,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    // 1. Positional pack map: TypePack([Int])::Map<Bad>
    let pos_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::TypePack)
        .expect("canonical TypePack owner");
    let pos_pack = env.store.type_pack(Box::new([int_ty])).expect("positional pack");
    let pos_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(pos_pack),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(bad_transform)]),
            source_declaration: Some(TypeMemberDeclarationId::new(pos_owner, TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::TYPE_PACK,
    );
    let pos_result = normalize_type(&mut env.store, pos_proj, &mut context);
    assert_ne!(
        pos_result,
        ProjectionNormalizationResult::Normalized(pos_pack),
        "positional pack map must never return original pack as identity"
    );
    assert!(
        matches!(pos_result, ProjectionNormalizationResult::InternalFailure(_)),
        "positional pack map application error must report InternalFailure, got {pos_result:?}"
    );

    // 2. Labeled pack map: LabeledTypePack([a: String])::Map<Bad>
    let lab_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::LabeledTypePack)
        .expect("canonical LabeledTypePack owner");
    let lab_pack = env
        .store
        .labeled_type_pack(Box::new([LabeledTypePackElement {
            label: "a".into(),
            element: string_ty,
        }]))
        .expect("labeled pack");
    let lab_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(lab_pack),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(bad_transform)]),
            source_declaration: Some(TypeMemberDeclarationId::new(lab_owner, TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::LABELED_TYPE_PACK,
    );
    let lab_result = normalize_type(&mut env.store, lab_proj, &mut context);
    assert_ne!(
        lab_result,
        ProjectionNormalizationResult::Normalized(lab_pack),
        "labeled pack map must never return original pack as identity"
    );
    assert!(
        matches!(lab_result, ProjectionNormalizationResult::InternalFailure(_)),
        "labeled pack map application error must report InternalFailure, got {lab_result:?}"
    );

    // 3. Complete pack map: CompleteTypePack(pos, lab)::Map<Bad>
    let complete_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::CompleteTypePack)
        .expect("canonical CompleteTypePack owner");
    let complete_pack = env.store.complete_type_pack(pos_pack, lab_pack).expect("complete pack");
    let complete_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(complete_pack),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(bad_transform)]),
            source_declaration: Some(TypeMemberDeclarationId::new(complete_owner, TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::COMPLETE_TYPE_PACK,
    );
    let complete_result = normalize_type(&mut env.store, complete_proj, &mut context);
    assert_ne!(
        complete_result,
        ProjectionNormalizationResult::Normalized(complete_pack),
        "complete pack map must never return original pack as identity"
    );
    assert!(
        matches!(complete_result, ProjectionNormalizationResult::InternalFailure(_)),
        "complete pack map application error must report InternalFailure, got {complete_result:?}"
    );

    // 4. Tuple map: (Int, a: String)::Map<Bad>
    let tuple_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::Tuple)
        .expect("canonical Tuple owner");
    let tuple_ty = env.store.tuple(Box::new([
        TupleTypeElement::unlabeled(int_ty),
        TupleTypeElement::labeled("a".into(), string_ty),
    ]));
    let tuple_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(tuple_ty),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(bad_transform)]),
            source_declaration: Some(TypeMemberDeclarationId::new(tuple_owner, TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::TYPE,
    );
    let tuple_result = normalize_type(&mut env.store, tuple_proj, &mut context);
    assert_ne!(tuple_result, ProjectionNormalizationResult::Normalized(tuple_ty));
    assert!(
        matches!(tuple_result, ProjectionNormalizationResult::InternalFailure(_)),
        "tuple map application error must report InternalFailure, got {tuple_result:?}"
    );

    // 5. Record row map: { id: Int }::Fields::Map<Bad> and Record map: { id: Int }::Map<Bad>
    let row_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::RecordRow)
        .expect("canonical RecordRow owner");
    let record_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::Record)
        .expect("canonical Record owner");
    let record_ty = env
        .store
        .record_row_type_checked(vec![RecordRowField::symbol_required("id", int_ty)], RecordRowTail::Closed)
        .expect("closed record");
    let TypeData::Record(row_id) = env.store.get(record_ty) else {
        panic!("expected record type");
    };
    let row_id = *row_id;
    let row_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::RecordRow(row_id),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(bad_transform)]),
            source_declaration: Some(TypeMemberDeclarationId::new(row_owner, TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::RECORD_ROW,
    );
    let row_result = normalize_type(&mut env.store, row_proj, &mut context);
    assert!(
        matches!(row_result, ProjectionNormalizationResult::InternalFailure(_)),
        "record row map application error must report InternalFailure, got {row_result:?}"
    );

    let record_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(record_ty),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(bad_transform)]),
            source_declaration: Some(TypeMemberDeclarationId::new(record_owner, TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::TYPE,
    );
    let record_result = normalize_type(&mut env.store, record_proj, &mut context);
    assert_ne!(record_result, ProjectionNormalizationResult::Normalized(record_ty));
    assert!(
        matches!(record_result, ProjectionNormalizationResult::InternalFailure(_)),
        "record map application error must report InternalFailure, got {record_result:?}"
    );

    // 6. Surface / protocol route payload map: protocol { ping(_ x: String) -> Int }::MapResults<Bad> and MapArguments<Bad>
    let route_sig = env.store.callable(CallableType {
        parameters: Box::new([CallableParameterType::new(string_ty)]),
        return_type: int_ty,
    });
    let surface_row = SurfaceRowData::closed(vec![SurfaceRowEntry {
        selector: Selector::method("ping", [SelectorSlot::Positional]).expect("selector"),
        optional: false,
        arms: Box::new([SurfaceRouteArm {
            signature: route_sig,
            is_final: false,
            routable: true,
        }]),
    }])
    .expect("surface row");
    let surface_ty = env.store.surface(surface_row);

    let surface_results_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(surface_ty),
            selector: TypeMemberSelector::named("MapResults"),
            arguments: Box::new([TypeMemberArgument::Type(bad_transform)]),
            source_declaration: None,
            viewer: None,
        },
        KindId::TYPE,
    );
    let surface_results_result = normalize_type(&mut env.store, surface_results_proj, &mut context);
    assert_ne!(surface_results_result, ProjectionNormalizationResult::Normalized(surface_ty));
    assert!(
        matches!(surface_results_result, ProjectionNormalizationResult::InternalFailure(_)),
        "surface MapResults application error must report InternalFailure, got {surface_results_result:?}"
    );

    let surface_args_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(surface_ty),
            selector: TypeMemberSelector::named("MapArguments"),
            arguments: Box::new([TypeMemberArgument::Type(bad_transform)]),
            source_declaration: None,
            viewer: None,
        },
        KindId::TYPE,
    );
    let surface_args_result = normalize_type(&mut env.store, surface_args_proj, &mut context);
    assert_ne!(surface_args_result, ProjectionNormalizationResult::Normalized(surface_ty));
    assert!(
        matches!(surface_args_result, ProjectionNormalizationResult::InternalFailure(_)),
        "surface MapArguments application error must report InternalFailure, got {surface_args_result:?}"
    );
}

#[test]
fn structural_maps_propagate_symbolic_and_terminal_outcomes_across_containers() {
    use std::sync::Arc;
    use telos_common::selector::{Selector, SelectorBase, SelectorKindPattern, SelectorPattern, SelectorSlot};
    use telos_semantic::traits::{AssociatedTypeRequirementId, TraitRef, TraitSurface, TraitSurfaceTable};
    use telos_semantic::types::evidence::UnknownReason;
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::row::{AnonymousRecordRemainder, RecordRowTail, SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry};
    use telos_semantic::types::store::{AnonymousTupleRemainder, CallableParameterType, CallableType};
    use telos_semantic::types::type_lambda::ScopedTypeData;
    use telos_semantic::types::type_member::{
        IntrinsicTypeOwner, ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector,
    };

    let mut env = setup();
    let int_ty = env.store.nominal(decl("Int"));
    let string_ty = env.store.nominal(decl("String"));
    let list_form = env.declarations.form(&decl("List")).expect("canonical List form");

    let param_owner = TypeParameterOwner::Declaration(decl("SymbolicMapStatusTest"));
    let param = env
        .store
        .intern_type_parameter(TypeParameterData::new(param_owner.clone(), 0, "T", KindId::TYPE));
    let param_ty = env.store.parameter_form(param);
    // `T::Surface` remains Symbolic(T::Surface) under Exact normalization.
    let sym_child = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(param_ty),
            selector: TypeMemberSelector::named("Surface"),
            arguments: Box::new([]),
            source_declaration: None,
            viewer: None,
        },
        KindId::TYPE,
    );
    let expected_list_sym = env.store.apply_type_form(list_form, &[sym_child]).expect("List<T::Surface>");
    let expected_list_int = env.store.apply_type_form(list_form, &[int_ty]).expect("List<Int>");
    let expected_list_str = env.store.apply_type_form(list_form, &[string_ty]).expect("List<String>");

    // Identity lambda (X => X) vs constant symbolic lambda (X => T::Surface).
    let id_body = env.store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
    let id_transform = env.store.lambda(Box::new([KindId::TYPE]), id_body, KindId::TYPE);
    let const_sym_body = env.store.arena_mut().intern_scoped(ScopedTypeData::Free(sym_child));
    let const_sym_transform = env.store.lambda(Box::new([KindId::TYPE]), const_sym_body, KindId::TYPE);

    // Unknown child: `Int as MarkerTrait::Item` where MarkerTrait has a surface but no impl for Int.
    let marker_decl = decl("MarkerTrait");
    let marker_ref = TraitRef::new(marker_decl.clone(), Vec::<telos_semantic::types::id::TypeId>::new());
    let marker_req = AssociatedTypeRequirementId::new(marker_decl.clone(), 0);
    let unknown_child = env.store.associated_projection(int_ty, marker_ref, marker_req);
    let mut trait_surfaces = TraitSurfaceTable::new();
    trait_surfaces.insert(Arc::new(TraitSurface::new(marker_decl, None)));

    let mut budget = QueryBudget::new(400);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let empty_hier = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &empty_hier,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    let pos_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::TypePack)
        .expect("TypePack owner");
    let lab_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::LabeledTypePack)
        .expect("LabeledTypePack owner");
    let complete_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::CompleteTypePack)
        .expect("CompleteTypePack owner");
    let tuple_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::Tuple)
        .expect("Tuple owner");
    let record_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::Record)
        .expect("Record owner");
    let row_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::RecordRow)
        .expect("RecordRow owner");

    // A. Identity transform on concrete pack preserves Normalized (not inferred via ID equality).
    let concrete_pos = env.store.type_pack(Box::new([int_ty])).expect("concrete pos pack");
    let id_pos_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(concrete_pos),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(id_transform)]),
            source_declaration: Some(TypeMemberDeclarationId::new(pos_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::TYPE_PACK,
    );
    assert_eq!(
        normalize_type(&mut env.store, id_pos_proj, &mut context),
        ProjectionNormalizationResult::Normalized(concrete_pos)
    );

    // Constant symbolic transform on concrete pack yields Symbolic(TypePack([sym_child])).
    let sym_from_const_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(concrete_pos),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(const_sym_transform)]),
            source_declaration: Some(TypeMemberDeclarationId::new(pos_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::TYPE_PACK,
    );
    let expected_const_sym_pack = env.store.type_pack(Box::new([sym_child])).expect("const sym pack");
    assert_eq!(
        normalize_type(&mut env.store, sym_from_const_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(expected_const_sym_pack)
    );

    // B. Symbolic child status propagates through every reconstructed container.
    let sym_pos = env.store.type_pack(Box::new([sym_child, int_ty])).expect("sym pos pack");
    let mapped_sym_pos = env.store.type_pack(Box::new([expected_list_sym, expected_list_int])).expect("mapped sym pos");
    let sym_pos_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(sym_pos),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(TypeMemberDeclarationId::new(pos_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::TYPE_PACK,
    );
    assert_eq!(
        normalize_type(&mut env.store, sym_pos_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(mapped_sym_pos)
    );

    let sym_lab = env
        .store
        .labeled_type_pack(Box::new([LabeledTypePackElement {
            label: "s".into(),
            element: sym_child,
        }]))
        .expect("sym lab pack");
    let mapped_sym_lab = env
        .store
        .labeled_type_pack(Box::new([LabeledTypePackElement {
            label: "s".into(),
            element: expected_list_sym,
        }]))
        .expect("mapped sym lab");
    let sym_lab_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(sym_lab),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(TypeMemberDeclarationId::new(lab_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::LABELED_TYPE_PACK,
    );
    assert_eq!(
        normalize_type(&mut env.store, sym_lab_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(mapped_sym_lab)
    );

    let concrete_lab = env
        .store
        .labeled_type_pack(Box::new([LabeledTypePackElement {
            label: "a".into(),
            element: string_ty,
        }]))
        .expect("concrete lab");
    let mapped_concrete_lab = env
        .store
        .labeled_type_pack(Box::new([LabeledTypePackElement {
            label: "a".into(),
            element: expected_list_str,
        }]))
        .expect("mapped concrete lab");
    let sym_complete = env.store.complete_type_pack(sym_pos, concrete_lab).expect("sym complete pack");
    let mapped_sym_complete = env
        .store
        .complete_type_pack(mapped_sym_pos, mapped_concrete_lab)
        .expect("mapped sym complete pack");
    let sym_complete_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(sym_complete),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(TypeMemberDeclarationId::new(complete_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::COMPLETE_TYPE_PACK,
    );
    assert_eq!(
        normalize_type(&mut env.store, sym_complete_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(mapped_sym_complete)
    );

    // Open tuple with typed remainder normalizing to Symbolic.
    let sym_tuple = env.store.open_tuple(
        Box::new([TupleTypeElement::unlabeled(int_ty)]),
        AnonymousTupleRemainder::Typed(sym_child),
        AnonymousTupleRemainder::None,
    );
    let mapped_sym_tuple = env.store.open_tuple(
        Box::new([TupleTypeElement::unlabeled(expected_list_int)]),
        AnonymousTupleRemainder::Typed(expected_list_sym),
        AnonymousTupleRemainder::None,
    );
    let sym_tuple_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(sym_tuple),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(TypeMemberDeclarationId::new(tuple_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::TYPE,
    );
    assert_eq!(
        normalize_type(&mut env.store, sym_tuple_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(mapped_sym_tuple)
    );

    // Record and RecordRow with typed remainder normalizing to Symbolic.
    let sym_rec = env
        .store
        .record_row_type_checked(
            vec![RecordRowField::symbol_required("id", int_ty)],
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: string_ty,
                value_type: sym_child,
            }),
        )
        .expect("sym record");
    let TypeData::Record(sym_row_id) = env.store.get(sym_rec) else {
        panic!("expected record");
    };
    let sym_row_id = *sym_row_id;
    let mapped_sym_rec = env
        .store
        .record_row_type_checked(
            vec![RecordRowField::symbol_required("id", expected_list_int)],
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: string_ty,
                value_type: expected_list_sym,
            }),
        )
        .expect("mapped sym record");
    let sym_rec_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(sym_rec),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(TypeMemberDeclarationId::new(record_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::TYPE,
    );
    assert_eq!(
        normalize_type(&mut env.store, sym_rec_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(mapped_sym_rec)
    );

    let sym_row_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::RecordRow(sym_row_id),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(TypeMemberDeclarationId::new(row_owner.clone(), TypeMemberSelector::named("Map"))),
            viewer: None,
        },
        KindId::RECORD_ROW,
    );
    let expected_fields_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(mapped_sym_rec),
            selector: TypeMemberSelector::named("Fields"),
            arguments: Box::new([]),
            source_declaration: Some(TypeMemberDeclarationId::new(record_owner.clone(), TypeMemberSelector::named("Fields"))),
            viewer: None,
        },
        KindId::RECORD_ROW,
    );
    assert_eq!(
        normalize_type(&mut env.store, sym_row_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(expected_fields_proj)
    );

    // Surface MapResults (via rest_entries) and MapArguments (via entries) propagate Symbolic.
    let rest_pattern = SelectorPattern {
        base: SelectorBase::Named("extra".into()),
        kind: SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Getter),
        prefix: Box::new([]),
        suffix: Box::new([]),
        has_gap: true,
    };
    let sym_surface_row = SurfaceRowData::new(
        vec![SurfaceRowEntry {
            selector: Selector::method("ping", [SelectorSlot::Positional]).expect("selector"),
            optional: false,
            arms: Box::new([SurfaceRouteArm {
                signature: env.store.callable(CallableType {
                    parameters: Box::new([CallableParameterType::new(sym_child)]),
                    return_type: int_ty,
                }),
                is_final: false,
                routable: true,
            }]),
        }],
        vec![SurfaceRestEntry {
            domain: rest_pattern.clone().into(),
            optional: false,
            arms: Box::new([SurfaceRouteArm {
                signature: env.store.callable(CallableType {
                    parameters: Box::new([]),
                    return_type: sym_child,
                }),
                is_final: false,
                routable: true,
            }]),
        }],
        telos_semantic::types::row::SurfaceRowTail::Closed,
    )
    .expect("sym surface");
    let sym_surface = env.store.surface(sym_surface_row);

    let mapped_results_entry_sig = env.store.callable(CallableType {
        parameters: Box::new([CallableParameterType::new(sym_child)]),
        return_type: expected_list_int,
    });
    let mapped_results_rest_sig = env.store.callable(CallableType {
        parameters: Box::new([]),
        return_type: expected_list_sym,
    });
    let mapped_results_surface_row = SurfaceRowData::new(
        vec![SurfaceRowEntry {
            selector: Selector::method("ping", [SelectorSlot::Positional]).expect("selector"),
            optional: false,
            arms: Box::new([SurfaceRouteArm {
                signature: mapped_results_entry_sig,
                is_final: false,
                routable: true,
            }]),
        }],
        vec![SurfaceRestEntry {
            domain: rest_pattern.clone().into(),
            optional: false,
            arms: Box::new([SurfaceRouteArm {
                signature: mapped_results_rest_sig,
                is_final: false,
                routable: true,
            }]),
        }],
        telos_semantic::types::row::SurfaceRowTail::Closed,
    )
    .expect("mapped results surface");
    let mapped_results_surface = env.store.surface(mapped_results_surface_row);
    let sym_surface_results_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(sym_surface),
            selector: TypeMemberSelector::named("MapResults"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: None,
            viewer: None,
        },
        KindId::TYPE,
    );
    assert_eq!(
        normalize_type(&mut env.store, sym_surface_results_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(mapped_results_surface)
    );

    let mapped_args_entry_sig = env.store.callable(CallableType {
        parameters: Box::new([CallableParameterType::new(expected_list_sym)]),
        return_type: int_ty,
    });
    let mapped_args_rest_sig = env.store.callable(CallableType {
        parameters: Box::new([]),
        return_type: sym_child,
    });
    let mapped_args_surface_row = SurfaceRowData::new(
        vec![SurfaceRowEntry {
            selector: Selector::method("ping", [SelectorSlot::Positional]).expect("selector"),
            optional: false,
            arms: Box::new([SurfaceRouteArm {
                signature: mapped_args_entry_sig,
                is_final: false,
                routable: true,
            }]),
        }],
        vec![SurfaceRestEntry {
            domain: rest_pattern.into(),
            optional: false,
            arms: Box::new([SurfaceRouteArm {
                signature: mapped_args_rest_sig,
                is_final: false,
                routable: true,
            }]),
        }],
        telos_semantic::types::row::SurfaceRowTail::Closed,
    )
    .expect("mapped args surface");
    let mapped_args_surface = env.store.surface(mapped_args_surface_row);
    let sym_surface_args_proj = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(sym_surface),
            selector: TypeMemberSelector::named("MapArguments"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: None,
            viewer: None,
        },
        KindId::TYPE,
    );
    assert_eq!(
        normalize_type(&mut env.store, sym_surface_args_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(mapped_args_surface)
    );

    // C. Terminal outcomes (Unknown) propagate unchanged instead of collapsing to Symbolic.
    let unk_pos = env.store.type_pack(Box::new([unknown_child])).expect("unk pos");
    let unk_lab = env
        .store
        .labeled_type_pack(Box::new([LabeledTypePackElement {
            label: "u".into(),
            element: unknown_child,
        }]))
        .expect("unk lab");
    let unk_complete = env.store.complete_type_pack(unk_pos, concrete_lab).expect("unk complete");
    let unk_tuple = env.store.tuple(Box::new([TupleTypeElement::unlabeled(unknown_child)]));
    let unk_rec = env
        .store
        .record_row_type_checked(vec![RecordRowField::symbol_required("u", unknown_child)], RecordRowTail::Closed)
        .expect("unk record");
    let TypeData::Record(unk_row_id) = env.store.get(unk_rec) else {
        panic!("expected record");
    };
    let unk_row_id = *unk_row_id;
    let unk_surface_sig = env.store.callable(CallableType {
        parameters: Box::new([CallableParameterType::new(unknown_child)]),
        return_type: unknown_child,
    });
    let unk_surface_row = SurfaceRowData::closed(vec![SurfaceRowEntry {
        selector: Selector::method("ping", [SelectorSlot::Positional]).expect("selector"),
        optional: false,
        arms: Box::new([SurfaceRouteArm {
            signature: unk_surface_sig,
            is_final: false,
            routable: true,
        }]),
    }])
    .expect("unk surface");
    let unk_surface = env.store.surface(unk_surface_row);

    for proj in [
        env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(unk_pos),
                selector: TypeMemberSelector::named("Map"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: Some(TypeMemberDeclarationId::new(pos_owner, TypeMemberSelector::named("Map"))),
                viewer: None,
            },
            KindId::TYPE_PACK,
        ),
        env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(unk_lab),
                selector: TypeMemberSelector::named("Map"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: Some(TypeMemberDeclarationId::new(lab_owner, TypeMemberSelector::named("Map"))),
                viewer: None,
            },
            KindId::LABELED_TYPE_PACK,
        ),
        env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(unk_complete),
                selector: TypeMemberSelector::named("Map"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: Some(TypeMemberDeclarationId::new(complete_owner, TypeMemberSelector::named("Map"))),
                viewer: None,
            },
            KindId::COMPLETE_TYPE_PACK,
        ),
        env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(unk_tuple),
                selector: TypeMemberSelector::named("Map"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: Some(TypeMemberDeclarationId::new(tuple_owner, TypeMemberSelector::named("Map"))),
                viewer: None,
            },
            KindId::TYPE,
        ),
        env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(unk_rec),
                selector: TypeMemberSelector::named("Map"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: Some(TypeMemberDeclarationId::new(record_owner, TypeMemberSelector::named("Map"))),
                viewer: None,
            },
            KindId::TYPE,
        ),
        env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::RecordRow(unk_row_id),
                selector: TypeMemberSelector::named("Map"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: Some(TypeMemberDeclarationId::new(row_owner, TypeMemberSelector::named("Map"))),
                viewer: None,
            },
            KindId::RECORD_ROW,
        ),
        env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(unk_surface),
                selector: TypeMemberSelector::named("MapResults"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: None,
                viewer: None,
            },
            KindId::TYPE,
        ),
        env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(unk_surface),
                selector: TypeMemberSelector::named("MapArguments"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: None,
                viewer: None,
            },
            KindId::TYPE,
        ),
    ] {
        assert_eq!(
            normalize_type(&mut env.store, proj, &mut context),
            ProjectionNormalizationResult::Unknown(UnknownReason::UnderconstrainedTypeVariable)
        );
    }
}

#[test]
fn record_row_map_normalization_is_status_and_identity_idempotent() {
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::row::{AnonymousRecordRemainder, RecordRowTail};
    use telos_semantic::types::store::StaticArgument;
    use telos_semantic::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector};

    let mut env = setup();
    let int_ty = env.store.nominal(decl("Int"));
    let string_ty = env.store.nominal(decl("String"));
    let bool_ty = env.store.nominal(decl("Bool"));
    let list_form = env.declarations.form(&decl("List")).expect("List form");
    let record_owner = env
        .declarations
        .intrinsic_type_owner_declaration(telos_semantic::types::type_member::IntrinsicTypeOwner::Record)
        .expect("canonical Record owner");
    let row_owner = env
        .declarations
        .intrinsic_type_owner_declaration(telos_semantic::types::type_member::IntrinsicTypeOwner::RecordRow)
        .expect("canonical RecordFields owner");

    let closed_row = env
        .store
        .record_row_checked(
            vec![
                RecordRowField::symbol_required("id", int_ty),
                RecordRowField::symbol_optional("name", string_ty),
            ],
            RecordRowTail::Closed,
        )
        .expect("closed row");
    let typed_open_row = env
        .store
        .record_row_checked(
            vec![RecordRowField::symbol_required("id", int_ty)],
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                key_type: string_ty,
                value_type: bool_ty,
            }),
        )
        .expect("typed open row");

    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let empty_hier = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &empty_hier,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    for row in [closed_row, typed_open_row] {
        let row_map = env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::RecordRow(row),
                selector: TypeMemberSelector::named("Map"),
                arguments: Box::new([TypeMemberArgument::Type(list_form)]),
                source_declaration: Some(TypeMemberDeclarationId::new(row_owner.clone(), TypeMemberSelector::named("Map"))),
                viewer: None,
            },
            KindId::RECORD_ROW,
        );
        let first = normalize_type(&mut env.store, row_map, &mut context);
        let ProjectionNormalizationResult::Normalized(mapped_carrier) = first else {
            panic!("concrete RecordFields::Map must normalize cleanly, got {first:?}");
        };
        let second = normalize_type(&mut env.store, mapped_carrier, &mut context);
        assert_eq!(
            second,
            ProjectionNormalizationResult::Normalized(mapped_carrier),
            "synthesized authenticated Record::Fields projection must normalize idempotently in both status and identity"
        );
    }

    // Authenticated Record<**row>::Fields must also normalize to the canonical row carrier and stay idempotent.
    let record_family = env.declarations.form(&decl("Record")).expect("Record form");
    let applied_record = env
        .store
        .apply_static_form(record_family, &[StaticArgument::RecordRow(closed_row)])
        .expect("applied Record");
    let applied_fields = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(applied_record),
            selector: TypeMemberSelector::named("Fields"),
            arguments: Box::new([]),
            source_declaration: Some(TypeMemberDeclarationId::new(record_owner.clone(), TypeMemberSelector::named("Fields"))),
            viewer: None,
        },
        KindId::RECORD_ROW,
    );
    let ProjectionNormalizationResult::Normalized(applied_carrier) = normalize_type(&mut env.store, applied_fields, &mut context) else {
        panic!("authenticated Record<**row>::Fields must return Normalized");
    };
    assert_eq!(
        normalize_type(&mut env.store, applied_carrier, &mut context),
        ProjectionNormalizationResult::Normalized(applied_carrier)
    );

    // Unauthenticated Record::Fields (source_declaration: None) must remain symbolic.
    let concrete_record = env
        .store
        .record_row_type_checked(
            vec![
                RecordRowField::symbol_required("id", int_ty),
                RecordRowField::symbol_optional("name", string_ty),
            ],
            RecordRowTail::Closed,
        )
        .expect("concrete record");
    let unauthenticated_fields = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(concrete_record),
            selector: TypeMemberSelector::named("Fields"),
            arguments: Box::new([]),
            source_declaration: None,
            viewer: None,
        },
        KindId::RECORD_ROW,
    );
    assert_eq!(
        normalize_type(&mut env.store, unauthenticated_fields, &mut context),
        ProjectionNormalizationResult::Symbolic(unauthenticated_fields)
    );
}

#[test]
fn open_tuple_lane_projections_preserve_remainders_symbolically() {
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::store::{AnonymousTupleRemainder, PackTypeElement};
    use telos_semantic::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberDeclarationId, TypeMemberSelector};

    let mut env = setup();
    let int_ty = env.store.nominal(decl("Int"));
    let string_ty = env.store.nominal(decl("String"));
    let bool_ty = env.store.nominal(decl("Bool"));
    let tuple_owner = env
        .declarations
        .intrinsic_type_owner_declaration(telos_semantic::types::type_member::IntrinsicTypeOwner::Tuple)
        .expect("canonical Tuple owner");

    let pos_member = TypeMemberDeclarationId::new(tuple_owner.clone(), TypeMemberSelector::named("Positionals"));
    let lab_member = TypeMemberDeclarationId::new(tuple_owner.clone(), TypeMemberSelector::named("Labeled"));
    let entries_member = TypeMemberDeclarationId::new(tuple_owner, TypeMemberSelector::named("Entries"));

    let elements = Box::new([TupleTypeElement::unlabeled(int_ty), TupleTypeElement::labeled("name".into(), bool_ty)]);
    let open_pos_tuple = env
        .store
        .open_tuple(elements.clone(), AnonymousTupleRemainder::Typed(string_ty), AnonymousTupleRemainder::None);
    let open_lab_tuple = env
        .store
        .open_tuple(elements.clone(), AnonymousTupleRemainder::None, AnonymousTupleRemainder::Typed(string_ty));
    let open_both_tuple = env
        .store
        .open_tuple(elements, AnonymousTupleRemainder::Unconstrained, AnonymousTupleRemainder::Unconstrained);

    let lane_proj = |store: &mut TypeStore, subject: telos_semantic::types::id::TypeId, selector: &str, member: &TypeMemberDeclarationId, kind: KindId| {
        store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(subject),
                selector: TypeMemberSelector::named(selector),
                arguments: Box::new([]),
                source_declaration: Some(member.clone()),
                viewer: None,
            },
            kind,
        )
    };

    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let empty_hier = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &empty_hier,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    let expected_closed_pos = env.store.type_pack(Box::new([int_ty])).expect("closed positional pack");
    let expected_closed_lab = env
        .store
        .labeled_type_pack(Box::new([LabeledTypePackElement {
            label: "name".into(),
            element: bool_ty,
        }]))
        .expect("closed labeled pack");

    // 1. Open positional remainder, closed labeled lane
    let open_pos_proj = lane_proj(&mut env.store, open_pos_tuple, "Positionals", &pos_member, KindId::TYPE_PACK);
    let open_pos_lab_proj = lane_proj(&mut env.store, open_pos_tuple, "Labeled", &lab_member, KindId::LABELED_TYPE_PACK);
    let open_pos_entries_proj = lane_proj(&mut env.store, open_pos_tuple, "Entries", &entries_member, KindId::COMPLETE_TYPE_PACK);
    assert_eq!(
        normalize_type(&mut env.store, open_pos_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(open_pos_proj),
        "open positional lane must stay symbolic instead of truncating remainder"
    );
    assert_eq!(
        normalize_type(&mut env.store, open_pos_lab_proj, &mut context),
        ProjectionNormalizationResult::Normalized(expected_closed_lab),
        "closed labeled lane projects even when positional lane is open"
    );
    assert_eq!(
        normalize_type(&mut env.store, open_pos_entries_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(open_pos_entries_proj),
        "Entries with open positional remainder must stay symbolic"
    );
    assert!(env.store.try_project_closed_positionals(open_pos_tuple).is_err());
    assert!(env.store.project_positionals(open_pos_tuple).is_err());
    assert_eq!(
        env.store.try_project_closed_labeled(open_pos_tuple).expect("closed labeled lane"),
        expected_closed_lab
    );
    assert_eq!(env.store.project_labeled(open_pos_tuple).expect("closed labeled lane"), expected_closed_lab);
    assert!(env.store.project_complete(open_pos_tuple).is_err());

    // 2. Closed positional lane, open labeled remainder
    let open_lab_pos_proj = lane_proj(&mut env.store, open_lab_tuple, "Positionals", &pos_member, KindId::TYPE_PACK);
    let open_lab_proj = lane_proj(&mut env.store, open_lab_tuple, "Labeled", &lab_member, KindId::LABELED_TYPE_PACK);
    let open_lab_entries_proj = lane_proj(&mut env.store, open_lab_tuple, "Entries", &entries_member, KindId::COMPLETE_TYPE_PACK);
    assert_eq!(
        normalize_type(&mut env.store, open_lab_pos_proj, &mut context),
        ProjectionNormalizationResult::Normalized(expected_closed_pos),
        "closed positional lane projects even when labeled lane is open"
    );
    assert_eq!(
        normalize_type(&mut env.store, open_lab_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(open_lab_proj),
        "open labeled lane must stay symbolic instead of truncating remainder"
    );
    assert_eq!(
        normalize_type(&mut env.store, open_lab_entries_proj, &mut context),
        ProjectionNormalizationResult::Symbolic(open_lab_entries_proj),
        "Entries with open labeled remainder must stay symbolic"
    );
    assert_eq!(
        env.store.try_project_closed_positionals(open_lab_tuple).expect("closed positional lane"),
        expected_closed_pos
    );
    assert_eq!(
        env.store.project_positionals(open_lab_tuple).expect("closed positional lane"),
        expected_closed_pos
    );
    assert!(env.store.try_project_closed_labeled(open_lab_tuple).is_err());
    assert!(env.store.project_labeled(open_lab_tuple).is_err());
    assert!(env.store.project_complete(open_lab_tuple).is_err());

    // 3. Both lanes unconstrained open: all three projections preserve source identity symbolically
    for (selector, member, kind) in [
        ("Positionals", &pos_member, KindId::TYPE_PACK),
        ("Labeled", &lab_member, KindId::LABELED_TYPE_PACK),
        ("Entries", &entries_member, KindId::COMPLETE_TYPE_PACK),
    ] {
        let proj = lane_proj(&mut env.store, open_both_tuple, selector, member, kind);
        let result = normalize_type(&mut env.store, proj, &mut context);
        assert_eq!(result, ProjectionNormalizationResult::Symbolic(proj));
        let TypeData::TypeMemberProjection(retained) = env.store.get(proj) else {
            panic!("expected canonical symbolic lane projection");
        };
        assert_eq!(retained.source_declaration.as_ref(), Some(member));
    }
    assert!(env.store.try_project_closed_positionals(open_both_tuple).is_err());
    assert!(env.store.try_project_closed_labeled(open_both_tuple).is_err());
    assert!(env.store.project_positionals(open_both_tuple).is_err());
    assert!(env.store.project_labeled(open_both_tuple).is_err());
    assert!(env.store.project_complete(open_both_tuple).is_err());

    // 4. Open proper Pack types also refuse silent truncation in store lane helpers
    let open_pack = env
        .store
        .open_pack(
            Box::new([PackTypeElement::unlabeled(int_ty), PackTypeElement::labeled("name".into(), bool_ty)]),
            AnonymousTupleRemainder::Typed(string_ty),
            AnonymousTupleRemainder::Unconstrained,
        )
        .expect("open pack");
    assert!(env.store.try_project_closed_positionals(open_pack).is_err());
    assert!(env.store.try_project_closed_labeled(open_pack).is_err());
    assert!(env.store.project_positionals(open_pack).is_err());
    assert!(env.store.project_labeled(open_pack).is_err());
    assert!(env.store.project_complete(open_pack).is_err());

    // 5. TupleFromPacks with canonical pack parameters still projects completely
    let owner = TypeParameterOwner::Declaration(decl("OpenTupleFromPacksOwner"));
    let p_param = env
        .store
        .intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "P", KindId::TYPE_PACK));
    let l_param = env
        .store
        .intern_type_parameter(TypeParameterData::new(owner, 1, "L", KindId::LABELED_TYPE_PACK));
    let p_form = env.store.parameter_form(p_param);
    let l_form = env.store.parameter_form(l_param);
    let tuple_from_packs = env.store.tuple_from_packs(p_form, l_form).expect("tuple from packs");
    let expected_complete = env.store.complete_type_pack(p_form, l_form).expect("complete pack");
    let entries_from_packs = lane_proj(&mut env.store, tuple_from_packs, "Entries", &entries_member, KindId::COMPLETE_TYPE_PACK);
    assert_eq!(
        normalize_type(&mut env.store, entries_from_packs, &mut context),
        ProjectionNormalizationResult::Normalized(expected_complete)
    );
}
