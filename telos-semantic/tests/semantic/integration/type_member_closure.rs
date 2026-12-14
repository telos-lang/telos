//! LANG007.C1 closure integration suite certifying canonical member identity,
//! source target identity, associated compatibility, structural algebra composition,
//! zero products, metadata persistence, and bounded resource behavior.

use crate::semantic::support::{setup_structural_type_member_env, structural_test_decl};
use telos_ast::ast::{StaticSymbolRef, TypeAnnotation, TypeAnnotationExpr, TypeMemberArgumentSyntax, TypeMemberSelectorSyntax, TypeTupleElement};
use telos_common::range::SourceRange;
use telos_modules::identity::ModuleId;
use telos_semantic::declarations::DeclarationTypeTable;
use telos_semantic::identity::DeclarationId;
use telos_semantic::metadata::MetadataExporter;
use telos_semantic::traits::{AssociatedTypeRequirementId, TraitRef};
use telos_semantic::types::annotation::{
    SimpleTypeResolver, TypeFormResolution, TypeFormationInvalid, TypeFormationSite, resolve_type_annotation, resolve_type_form,
};
use telos_semantic::types::id::KindId;
use telos_semantic::types::outcome::{CancellationToken, QueryBudget};
use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
use telos_semantic::types::store::{LabeledTypePackElement, TupleTypeElement, TypeData, TypeStore};
use telos_semantic::types::substitution::TypeSubstitution;
use telos_semantic::types::type_member::{
    ConstTerm, IntrinsicTypeOperation, IntrinsicTypeOwner, ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberSelector,
    lookup_intrinsic_type_operation,
};
use telos_type_meta::header::MetadataProfile;
use telos_type_meta::type_node::TypeNode;
use telos_type_meta::validate::{ValidationLimits, validate_metadata_bundle};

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

fn at_ann(subject: TypeAnnotation, index: i64) -> TypeAnnotation {
    TypeAnnotation {
        expr: TypeAnnotationExpr::TypeMemberProjection {
            subject: Box::new(subject),
            selector: TypeMemberSelectorSyntax::Named {
                name: "At".into(),
                range: RANGE,
            },
            arguments: vec![TypeMemberArgumentSyntax::IntLiteral { value: index, range: RANGE }],
            range: RANGE,
        },
        range: RANGE,
    }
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

// ---------------------------------------------------------------------------
// 1. Alias Identity: T[I] and T::At<I> denote one canonical Subscript member
// ---------------------------------------------------------------------------

#[test]
fn test_alias_identity_subscript_and_at_converge() {
    let mut env = setup();
    let int_id = env.store.nominal(decl("Int"));
    let str_id = env.store.nominal(decl("String"));
    let tup = tuple_ann(vec![(None, ref_ann("Int")), (Some("name"), ref_ann("String"))]);

    let mut diags = Vec::new();

    // 1. Verify syntax selector lowering produces canonical TypeMemberSelector::Subscript
    let named_at_syntax = TypeMemberSelectorSyntax::Named {
        name: "At".into(),
        range: RANGE,
    };
    let subscript_syntax = TypeMemberSelectorSyntax::Subscript { range: RANGE };

    let sel_named = TypeMemberSelector::from_syntax(&named_at_syntax);
    let sel_subscript = TypeMemberSelector::from_syntax(&subscript_syntax);

    assert_eq!(sel_named, TypeMemberSelector::Subscript);
    assert_eq!(sel_subscript, TypeMemberSelector::Subscript);
    assert_eq!(sel_named, sel_subscript);

    // 2. Verify canonical Tuple owner lookup produces IntrinsicTypeOperation::TupleAt for both
    assert_eq!(
        lookup_intrinsic_type_operation(IntrinsicTypeOwner::Tuple, &sel_named),
        Some(IntrinsicTypeOperation::TupleAt)
    );
    assert_eq!(
        lookup_intrinsic_type_operation(IntrinsicTypeOwner::Tuple, &sel_subscript),
        Some(IntrinsicTypeOperation::TupleAt)
    );

    // 3. Verify resolution of T[0] and T::At<0> yield identical canonical proper type Int
    let res_subscript_0 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), 0),
        &mut diags,
    );
    let res_at_0 = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &at_ann(tup.clone(), 0), &mut diags);
    assert_eq!(res_subscript_0.ty(), Some(int_id));
    assert_eq!(res_at_0.ty(), Some(int_id));
    assert_eq!(res_subscript_0.ty(), res_at_0.ty());

    // 4. Verify resolution of T[1] and T::At<1> yield identical canonical proper type String
    let res_subscript_1 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), 1),
        &mut diags,
    );
    let res_at_1 = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &at_ann(tup.clone(), 1), &mut diags);
    assert_eq!(res_subscript_1.ty(), Some(str_id));
    assert_eq!(res_at_1.ty(), Some(str_id));
    assert_eq!(res_subscript_1.ty(), res_at_1.ty());

    // 5. Negative index equivalence: T[-1] and T::At<-1>
    let res_subscript_neg1 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), -1),
        &mut diags,
    );
    let res_at_neg1 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &at_ann(tup.clone(), -1),
        &mut diags,
    );
    assert_eq!(res_subscript_neg1.ty(), Some(str_id));
    assert_eq!(res_at_neg1.ty(), Some(str_id));
    assert_eq!(res_subscript_neg1.ty(), res_at_neg1.ty());
    assert!(diags.is_empty());
}

// ---------------------------------------------------------------------------
// 2. Domain Identity: Same-spelled Map members on distinct domains are distinct
// ---------------------------------------------------------------------------

#[test]
fn test_domain_identity_map_members_remain_distinct() {
    let map_selector = TypeMemberSelector::named("Map");

    let op_tuple = lookup_intrinsic_type_operation(IntrinsicTypeOwner::Tuple, &map_selector);
    let op_record = lookup_intrinsic_type_operation(IntrinsicTypeOwner::Record, &map_selector);
    let op_pack = lookup_intrinsic_type_operation(IntrinsicTypeOwner::TypePack, &map_selector);
    let op_labeled_pack = lookup_intrinsic_type_operation(IntrinsicTypeOwner::LabeledTypePack, &map_selector);
    let op_row = lookup_intrinsic_type_operation(IntrinsicTypeOwner::RecordRow, &map_selector);

    assert_eq!(op_tuple, Some(IntrinsicTypeOperation::TupleMap));
    assert_eq!(op_record, Some(IntrinsicTypeOperation::RecordMap));
    assert_eq!(op_pack, Some(IntrinsicTypeOperation::TypePackMap));
    assert_eq!(op_labeled_pack, Some(IntrinsicTypeOperation::LabeledTypePackMap));
    assert_eq!(op_row, Some(IntrinsicTypeOperation::RecordRowMap));

    // Ensure all 5 are pairwise distinct
    let ops = [op_tuple, op_record, op_pack, op_labeled_pack, op_row];
    for i in 0..ops.len() {
        for j in (i + 1)..ops.len() {
            assert_ne!(ops[i], ops[j], "ops[{i}] and ops[{j}] must be distinct");
        }
    }
}

#[test]
fn tuple_entries_is_proper_identity_for_concrete_and_symbolic_tuples() {
    let mut env = setup();
    let tuple_syntax = tuple_ann(vec![(None, ref_ann("Int")), (None, ref_ann("String")), (Some("name"), ref_ann("Bool"))]);
    let mut diagnostics = Vec::new();
    let TypeFormResolution::Ready(tuple) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &tuple_syntax, &mut diagnostics)
    else {
        panic!("concrete tuple form must resolve");
    };
    assert!(diagnostics.is_empty(), "tuple form diagnostics: {diagnostics:?}");
    let entries_resolution = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &proj_ann(tuple_syntax, "Entries", vec![]),
        &mut diagnostics,
    );
    let TypeFormResolution::Ready(entries) = entries_resolution else {
        panic!("Tuple::Entries resolves: {entries_resolution:?}; {diagnostics:?}");
    };
    assert_eq!(env.store.kind_of(entries), KindId::TYPE);
    assert_eq!(entries, tuple);

    let owner = TypeParameterOwner::Declaration(decl("SymbolicTuple"));
    let positionals = env
        .store
        .intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "P", KindId::TYPE_PACK));
    let labeled = env
        .store
        .intern_type_parameter(TypeParameterData::new(owner.clone(), 1, "L", KindId::LABELED_TYPE_PACK));
    let positional_form = env.store.parameter_form(positionals);
    let labeled_form = env.store.parameter_form(labeled);
    let symbolic_tuple = env.store.tuple_from_packs(positional_form, labeled_form).expect("symbolic tuple from packs");
    let expected = symbolic_tuple;
    let projection = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(symbolic_tuple),
            selector: TypeMemberSelector::named("Entries"),
            arguments: Box::new([]),
            source_declaration: None,
            viewer: None,
        },
        KindId::TYPE,
    );
    let mut budget = QueryBudget::new(100);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let empty_hierarchy = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &empty_hierarchy,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);
    assert_eq!(
        normalize_type(&mut env.store, projection, &mut context),
        ProjectionNormalizationResult::Normalized(expected)
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn complete_type_pack_projections_and_map_preserve_both_lanes() {
    use telos_semantic::types::type_member::TypeMemberDeclarationId;

    let mut env = setup();
    let int_ty = env.store.nominal(decl("Int"));
    let bool_ty = env.store.nominal(decl("Bool"));
    let string_ty = env.store.nominal(decl("String"));
    let list_form = env.declarations.form(&decl("List")).expect("canonical List form");
    let owner = decl("CompleteTypePack");
    let positionals_member = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::named("Positionals"));
    let labeled_member = TypeMemberDeclarationId::new(owner.clone(), TypeMemberSelector::named("Labeled"));
    let map_member = TypeMemberDeclarationId::new(owner, TypeMemberSelector::named("Map"));

    let positionals = env.store.type_pack(Box::new([int_ty, bool_ty])).expect("positional lane");
    let labeled = env
        .store
        .labeled_type_pack(Box::new([
            LabeledTypePackElement {
                label: "name".into(),
                element: string_ty,
            },
            LabeledTypePackElement {
                label: "flag".into(),
                element: int_ty,
            },
        ]))
        .expect("labeled lane");
    let complete = env.store.complete_type_pack(positionals, labeled).expect("complete pack");

    let positional_projection = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(complete),
            selector: TypeMemberSelector::named("Positionals"),
            arguments: Box::new([]),
            source_declaration: Some(positionals_member.clone()),
            viewer: None,
        },
        KindId::TYPE_PACK,
    );
    let labeled_projection = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(complete),
            selector: TypeMemberSelector::named("Labeled"),
            arguments: Box::new([]),
            source_declaration: Some(labeled_member.clone()),
            viewer: None,
        },
        KindId::LABELED_TYPE_PACK,
    );
    let mapped_projection = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(complete),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(map_member.clone()),
            viewer: None,
        },
        KindId::COMPLETE_TYPE_PACK,
    );

    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let hierarchy = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &hierarchy,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    assert_eq!(
        normalize_type(&mut env.store, positional_projection, &mut context),
        ProjectionNormalizationResult::Normalized(positionals),
        "Positionals returns the exact positional lane"
    );
    assert_eq!(
        normalize_type(&mut env.store, labeled_projection, &mut context),
        ProjectionNormalizationResult::Normalized(labeled),
        "Labeled returns the exact labeled lane"
    );

    let list_int = env.store.apply_type_form(list_form, &[int_ty]).expect("List<Int>");
    let list_bool = env.store.apply_type_form(list_form, &[bool_ty]).expect("List<Bool>");
    let list_string = env.store.apply_type_form(list_form, &[string_ty]).expect("List<String>");
    let expected_positionals = env.store.type_pack(Box::new([list_int, list_bool])).expect("mapped positional lane");
    let expected_labeled = env
        .store
        .labeled_type_pack(Box::new([
            LabeledTypePackElement {
                label: "name".into(),
                element: list_string,
            },
            LabeledTypePackElement {
                label: "flag".into(),
                element: list_int,
            },
        ]))
        .expect("mapped labeled lane");
    let expected_complete = env
        .store
        .complete_type_pack(expected_positionals, expected_labeled)
        .expect("mapped complete pack");
    assert_eq!(
        normalize_type(&mut env.store, mapped_projection, &mut context),
        ProjectionNormalizationResult::Normalized(expected_complete),
        "Map applies independently to both lanes without moving elements across them"
    );
    let TypeData::CompleteTypePack {
        positionals: mapped_pos,
        labeled: mapped_lab,
    } = env.store.get(expected_complete)
    else {
        panic!("mapped result must remain a CompleteTypePack");
    };
    assert_eq!(*mapped_pos, expected_positionals);
    assert_eq!(*mapped_lab, expected_labeled);

    let symbolic_lane_owner = TypeParameterOwner::Declaration(decl("SymbolicCompletePackLanes"));
    let positional_parameter = env
        .store
        .intern_type_parameter(TypeParameterData::new(symbolic_lane_owner.clone(), 0, "P", KindId::TYPE_PACK));
    let labeled_parameter = env
        .store
        .intern_type_parameter(TypeParameterData::new(symbolic_lane_owner, 1, "L", KindId::LABELED_TYPE_PACK));
    let symbolic_positional_form = env.store.parameter_form(positional_parameter);
    let symbolic_labeled_form = env.store.parameter_form(labeled_parameter);
    let symbolic_complete = env
        .store
        .complete_type_pack(symbolic_positional_form, symbolic_labeled_form)
        .expect("symbolic CompleteTypePack lanes");
    let symbolic_lane_map = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(symbolic_complete),
            selector: TypeMemberSelector::named("Map"),
            arguments: Box::new([TypeMemberArgument::Type(list_form)]),
            source_declaration: Some(map_member.clone()),
            viewer: None,
        },
        KindId::COMPLETE_TYPE_PACK,
    );
    assert_eq!(
        normalize_type(&mut env.store, symbolic_lane_map, &mut context),
        ProjectionNormalizationResult::Symbolic(symbolic_lane_map),
        "a complete pack with unresolved lane contents retains its canonical Map projection"
    );

    let symbolic_parameter = env.store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(decl("SymbolicCompletePack")),
        0,
        "P",
        KindId::COMPLETE_TYPE_PACK,
    ));
    let symbolic_subject = env.store.parameter_form(symbolic_parameter);
    for (selector, arguments, source_declaration, expected_kind) in [
        (
            TypeMemberSelector::named("Positionals"),
            Box::new([]) as Box<[TypeMemberArgument]>,
            positionals_member,
            KindId::TYPE_PACK,
        ),
        (
            TypeMemberSelector::named("Labeled"),
            Box::new([]) as Box<[TypeMemberArgument]>,
            labeled_member,
            KindId::LABELED_TYPE_PACK,
        ),
        (
            TypeMemberSelector::named("Map"),
            Box::new([TypeMemberArgument::Type(list_form)]) as Box<[TypeMemberArgument]>,
            map_member,
            KindId::COMPLETE_TYPE_PACK,
        ),
    ] {
        let symbolic_projection = env.store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(symbolic_subject),
                selector: selector.clone(),
                arguments: arguments.clone(),
                source_declaration: Some(source_declaration.clone()),
                viewer: None,
            },
            expected_kind,
        );
        assert_eq!(
            normalize_type(&mut env.store, symbolic_projection, &mut context),
            ProjectionNormalizationResult::Symbolic(symbolic_projection),
            "symbolic CompleteTypePack projections remain canonical residual projections"
        );
        let TypeData::TypeMemberProjection(residual) = env.store.get(symbolic_projection) else {
            panic!("symbolic result must preserve its projection node");
        };
        assert_eq!(residual.subject, ProjectionSubject::Type(symbolic_subject));
        assert_eq!(residual.selector, selector);
        assert_eq!(residual.arguments.as_ref(), arguments.as_ref());
        assert_eq!(residual.source_declaration.as_ref(), Some(&source_declaration));
    }
}

#[test]
fn tuple_element_unions_payloads_and_preserves_unsolved_pack_projection() {
    use telos_semantic::types::type_member::TypeMemberDeclarationId;

    let mut env = setup();
    let tuple_owner = decl("Tuple");
    let element_member = TypeMemberDeclarationId::new(tuple_owner.clone(), TypeMemberSelector::named("Element"));
    let int_ty = env.store.nominal(decl("Int"));
    let bool_ty = env.store.nominal(decl("Bool"));
    let string_ty = env.store.nominal(decl("String"));

    let mixed_tuple = env.store.tuple(Box::new([
        TupleTypeElement::unlabeled(int_ty),
        TupleTypeElement::unlabeled(bool_ty),
        TupleTypeElement::labeled("name".into(), string_ty),
    ]));
    let mixed_element = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(mixed_tuple),
            selector: TypeMemberSelector::named("Element"),
            arguments: Box::new([]),
            source_declaration: Some(element_member.clone()),
            viewer: None,
        },
        KindId::TYPE,
    );
    let empty_tuple = env.store.tuple(Box::new([]));
    let empty_element = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(empty_tuple),
            selector: TypeMemberSelector::named("Element"),
            arguments: Box::new([]),
            source_declaration: Some(element_member.clone()),
            viewer: None,
        },
        KindId::TYPE,
    );

    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let hierarchy = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &hierarchy,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    let expected_union = env.store.union(&[int_ty, bool_ty, string_ty]);
    assert_eq!(
        normalize_type(&mut env.store, mixed_element, &mut context),
        ProjectionNormalizationResult::Normalized(expected_union),
        "Element unions both positional and labeled payloads"
    );
    assert_eq!(
        normalize_type(&mut env.store, empty_element, &mut context),
        ProjectionNormalizationResult::Normalized(env.store.never()),
        "the empty Tuple element union is Never"
    );

    let symbolic_owner = TypeParameterOwner::Declaration(decl("SymbolicTupleElement"));
    let positionals = env
        .store
        .intern_type_parameter(TypeParameterData::new(symbolic_owner.clone(), 0, "Ps", KindId::TYPE_PACK));
    let labeled = env
        .store
        .intern_type_parameter(TypeParameterData::new(symbolic_owner, 1, "Ls", KindId::LABELED_TYPE_PACK));
    let positionals_form = env.store.parameter_form(positionals);
    let labeled_form = env.store.parameter_form(labeled);
    let symbolic_tuple = env
        .store
        .tuple_from_packs(positionals_form, labeled_form)
        .expect("symbolic tuple from unresolved lanes");
    assert!(matches!(env.store.get(symbolic_tuple), TypeData::TupleFromPacks { .. }));
    let symbolic_element = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(symbolic_tuple),
            selector: TypeMemberSelector::named("Element"),
            arguments: Box::new([]),
            source_declaration: Some(element_member.clone()),
            viewer: None,
        },
        KindId::TYPE,
    );
    let ProjectionNormalizationResult::Symbolic(residual_id) = normalize_type(&mut env.store, symbolic_element, &mut context) else {
        panic!("an unenumerable TupleFromPacks Element must remain symbolic");
    };
    let TypeData::TypeMemberProjection(residual) = env.store.get(residual_id) else {
        panic!("symbolic Element must remain a type-member projection");
    };
    assert_eq!(residual.selector, TypeMemberSelector::named("Element"));
    assert_eq!(residual.subject, ProjectionSubject::Type(symbolic_tuple));
    assert_eq!(residual.source_declaration.as_ref(), Some(&element_member));
    assert_eq!(env.store.kind_of(residual_id), KindId::TYPE);
}

#[test]
fn record_value_unions_closed_fields_and_preserves_open_row_projection() {
    use telos_semantic::types::row::{RecordRowField, RecordRowTail};
    use telos_semantic::types::type_member::TypeMemberDeclarationId;

    let mut env = setup();
    let value_member = TypeMemberDeclarationId::new(decl("Record"), TypeMemberSelector::named("Value"));
    let int_ty = env.store.nominal(decl("Int"));
    let bool_ty = env.store.nominal(decl("Bool"));
    let string_ty = env.store.nominal(decl("String"));

    let closed_record = env.store.record(Box::new([
        RecordRowField::symbol_required("count", int_ty),
        RecordRowField::symbol_required("enabled", bool_ty),
        RecordRowField::symbol_required("label", string_ty),
    ]));
    let closed_value = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(closed_record),
            selector: TypeMemberSelector::named("Value"),
            arguments: Box::new([]),
            source_declaration: Some(value_member.clone()),
            viewer: None,
        },
        KindId::TYPE,
    );
    let empty_record = env.store.record(Box::new([]));
    let empty_value = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(empty_record),
            selector: TypeMemberSelector::named("Value"),
            arguments: Box::new([]),
            source_declaration: Some(value_member.clone()),
            viewer: None,
        },
        KindId::TYPE,
    );

    let mut budget = QueryBudget::new(200);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let hierarchy = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &env.declarations,
        hierarchy: &hierarchy,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    let expected_union = env.store.union(&[int_ty, bool_ty, string_ty]);
    assert_eq!(
        normalize_type(&mut env.store, closed_value, &mut context),
        ProjectionNormalizationResult::Normalized(expected_union),
        "Value unions every payload in a closed Record row"
    );
    let never = env.store.never();
    assert_eq!(
        normalize_type(&mut env.store, empty_value, &mut context),
        ProjectionNormalizationResult::Normalized(never),
        "Value of an empty closed Record is Never"
    );

    let row_parameter = env.store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(decl("SymbolRecordValue")),
        0,
        "R",
        KindId::RECORD_ROW,
    ));
    let open_record = env
        .store
        .record_row_type_checked(vec![RecordRowField::symbol_required("known", int_ty)], RecordRowTail::Parameter(row_parameter))
        .expect("open Record row with a canonical row-variable tail");
    let open_value = env.store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(open_record),
            selector: TypeMemberSelector::named("Value"),
            arguments: Box::new([]),
            source_declaration: Some(value_member.clone()),
            viewer: None,
        },
        KindId::TYPE,
    );
    let ProjectionNormalizationResult::Symbolic(residual_id) = normalize_type(&mut env.store, open_value, &mut context) else {
        panic!("Value cannot enumerate a complete payload set for an open Record row");
    };
    assert_ne!(residual_id, int_ty, "the known field must not be unioned while ignoring the open tail");
    let TypeData::TypeMemberProjection(residual) = env.store.get(residual_id) else {
        panic!("open-row Value must remain a type-member projection");
    };
    assert_eq!(residual.selector, TypeMemberSelector::named("Value"));
    assert_eq!(residual.subject, ProjectionSubject::Type(open_record));
    assert_eq!(residual.source_declaration.as_ref(), Some(&value_member));
    assert_eq!(env.store.kind_of(residual_id), KindId::TYPE);
}

// ---------------------------------------------------------------------------
// 3. Associated-Type Compatibility: Trait projections remain evidence-resolved
// ---------------------------------------------------------------------------

#[test]
fn test_associated_type_compatibility_preserves_trait_projections() {
    let mut store = TypeStore::new();
    let module = ModuleId::universe_root();
    let box_decl = DeclarationId::new(module.clone(), "Box".into());
    let cell_trait = DeclarationId::new(module.clone(), "Cell".into());

    let subject = store.nominal(box_decl);
    let requirement = AssociatedTypeRequirementId::new(cell_trait.clone(), 0);
    let trait_ref = TraitRef::new(cell_trait, Vec::new().into_boxed_slice());

    // Construct trait associated projection
    let associated_proj = store.associated_projection(subject, trait_ref, requirement);

    // Verify it is an AssociatedProjection, not a TypeMemberProjection
    let data = store.get(associated_proj);
    assert!(
        matches!(data, TypeData::AssociatedProjection { .. }),
        "Trait associated projection must retain distinct AssociatedProjection data"
    );

    // Verify metadata export preserves AssociatedProjection structure
    let mut exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
    let exported = exporter.export_type_form(associated_proj).expect("export associated projection");
    let bundle = exporter.build_bundle(&[]).expect("build bundle");
    let node = &bundle.types[exported.0 as usize];
    assert!(matches!(&node.form, TypeNode::AssociatedProjection { .. }));
    validate_metadata_bundle(&bundle, &ValidationLimits::default()).expect("valid metadata");
}

// ---------------------------------------------------------------------------
// 4. Structural Map/At Composition Law: (T::Map<F>)::At<I> == F<T::At<I>>
// ---------------------------------------------------------------------------

#[test]
fn test_structural_map_at_composition_law() {
    let mut env = setup();
    let int_id = env.store.nominal(decl("Int"));
    let str_id = env.store.nominal(decl("String"));
    let bool_id = env.store.nominal(decl("Bool"));
    let list_id = env.declarations.form(&decl("List")).unwrap();

    // T = (Int, Bool, name: String)
    let tup = tuple_ann(vec![(None, ref_ann("Int")), (None, ref_ann("Bool")), (Some("name"), ref_ann("String"))]);

    // T::Map<List>
    let mapped_tup = proj_ann(tup.clone(), "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);

    let mut diags = Vec::new();

    // For each valid index i in [0, 1, 2]:
    // (T::Map<List>)::At<i> must equal List<T::At<i>>
    let expected_elements = [int_id, bool_id, str_id];
    for (i, &elem_ty) in expected_elements.iter().enumerate() {
        // (T::Map<List>)::At<i>
        let lhs_ann = at_ann(mapped_tup.clone(), i as i64);
        let lhs_res = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &lhs_ann, &mut diags);

        // List<T::At<i>> -> apply List to element type
        let rhs_ty = env.store.apply_type_form(list_id, &[elem_ty]).unwrap();

        assert_eq!(
            lhs_res.ty(),
            Some(rhs_ty),
            "Composition law failed at index {i}: (T::Map<List>)::At<{i}> != List<T::At<{i}>>"
        );
    }
    assert!(diags.is_empty());
}

// ---------------------------------------------------------------------------
// 5. Zero Products: Unit vs Empty Record Static Distinction
// ---------------------------------------------------------------------------

#[test]
fn test_zero_product_semantics_unit_vs_empty_record() {
    let mut env = setup();

    let mut diags = Vec::new();

    // 1. Tuple([], []) ≡ Unit
    let empty_tuple = tuple_ann(vec![]);
    let unit_res = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &empty_tuple, &mut diags);
    assert_eq!(unit_res.ty(), Some(env.store.unit()));

    // 2. Record({}) is a distinct static Record type
    let empty_record = record_ann(vec![]);
    let empty_rec_res = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &empty_record, &mut diags);
    let expected_rec = env.store.record(Box::new([]));
    assert_eq!(empty_rec_res.ty(), Some(expected_rec));
    assert_ne!(unit_res.ty(), empty_rec_res.ty());

    // 3. Mapping empty tuple -> Unit
    let mapped_unit = proj_ann(empty_tuple, "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);
    let mapped_unit_res = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &mapped_unit, &mut diags);
    assert_eq!(mapped_unit_res.ty(), Some(env.store.unit()));

    // 4. Mapping empty record -> Record({})
    let mapped_rec = proj_ann(empty_record, "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);
    let mapped_rec_res = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &mapped_rec, &mut diags);
    assert_eq!(mapped_rec_res.ty(), Some(expected_rec));
    assert!(diags.is_empty());
}

// ---------------------------------------------------------------------------
// 6. Index Boundary and Out-of-Bounds Validation
// ---------------------------------------------------------------------------

#[test]
fn test_index_boundaries_and_out_of_bounds() {
    let mut env = setup();
    let int_id = env.store.nominal(decl("Int"));
    let str_id = env.store.nominal(decl("String"));
    let tup = tuple_ann(vec![(None, ref_ann("Int")), (Some("name"), ref_ann("String"))]);

    let mut diags = Vec::new();

    // Valid: 0 -> Int
    let r0 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), 0),
        &mut diags,
    );
    assert_eq!(r0.ty(), Some(int_id));

    // Valid: 1 -> String
    let r1 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), 1),
        &mut diags,
    );
    assert_eq!(r1.ty(), Some(str_id));

    // Valid: -1 -> String
    let r_neg1 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), -1),
        &mut diags,
    );
    assert_eq!(r_neg1.ty(), Some(str_id));

    // Valid: -2 -> Int
    let r_neg2 = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), -2),
        &mut diags,
    );
    assert_eq!(r_neg2.ty(), Some(int_id));

    // Absent positive coordinate is bottom, not a diagnostic.
    let r_oob_pos = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), 2),
        &mut diags,
    );
    assert_eq!(r_oob_pos, TypeFormResolution::Ready(env.store.never()));

    // Absent negative coordinate is bottom, not a diagnostic.
    let r_oob_neg = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(tup.clone(), -3),
        &mut diags,
    );
    assert_eq!(r_oob_neg, TypeFormResolution::Ready(env.store.never()));
    assert!(diags.is_empty());
}

// ---------------------------------------------------------------------------
// 7. Generic Substitution and Symbolic Projection Preservation
// ---------------------------------------------------------------------------

#[test]
fn test_symbolic_projection_survives_generic_substitution() {
    let mut store = TypeStore::new();
    let module = ModuleId::universe_root();
    let decl_owner = DeclarationId::new(module.clone(), "Container".into());
    let owner = TypeParameterOwner::Declaration(decl_owner);

    // Generic parameter T of kind Type
    let param_t = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
    let type_t = store.parameter_form(param_t);

    // Int proper type
    let int_id = store.nominal(decl("Int"));

    // Symbolic tuple: (T, Int)
    let sym_tuple = store.tuple(Box::new([TupleTypeElement::unlabeled(type_t), TupleTypeElement::unlabeled(int_id)]));

    // Symbolic projection: (T, Int)::At<0>
    let proj_0 = store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(sym_tuple),
            selector: TypeMemberSelector::Subscript,
            arguments: Box::new([TypeMemberArgument::Const(ConstTerm::Int(telos_semantic::StaticInt::from(0)))]),
            source_declaration: None,
            viewer: None,
        },
        KindId::TYPE,
    );

    // Substitute T => String
    let str_id = store.nominal(decl("String"));
    let mut subst = TypeSubstitution::new();
    subst.bind(param_t, str_id);
    let substituted = subst.apply(&mut store, proj_0);

    // Now normalize the substituted projection: (String, Int)::At<0> -> String
    let mut budget = QueryBudget::new(100);
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let empty_hier = telos_semantic::types::relation::MapTypeHierarchy::new();
    let declarations = DeclarationTypeTable::new();
    let mode = ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations: &declarations,
        hierarchy: &empty_hier,
    };
    let mut context = ProjectionNormalizationContext::new(mode, &mut budget, &cancel);

    let norm_res = normalize_type(&mut store, substituted, &mut context);
    assert_eq!(norm_res, ProjectionNormalizationResult::Normalized(str_id));
}

#[test]
fn stable_tuple_g3_substitution_of_open_tail_and_static_key() {
    use telos_semantic::types::store::{AnonymousTupleRemainder as Tail, StaticArgument};
    let mut store = TypeStore::new();
    let owner = TypeParameterOwner::Declaration(DeclarationId::new(ModuleId::universe_root(), "OpenLookup".into()));
    let int = store.nominal(decl("Int"));
    let string = store.nominal(decl("String"));
    let t = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
    let i = store.intern_type_parameter(TypeParameterData::new(owner, 1, "I", KindId::TYPE).with_value_classifier(int));
    let tail = store.parameter_form(t);
    let key = store.parameter_form(i);
    let receiver = store.open_tuple(Box::new([TupleTypeElement::unlabeled(int)]), Tail::Typed(tail), Tail::None);
    let projection = store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(receiver),
            selector: TypeMemberSelector::Subscript,
            arguments: Box::new([TypeMemberArgument::Type(key)]),
            source_declaration: None,
            viewer: None,
        },
        KindId::TYPE,
    );
    let mut budget = QueryBudget::default();
    let cancel = CancellationToken::new();
    let conformance_index = telos_semantic::impls::ConformanceIndex::new();
    let witness_plans = telos_semantic::parent_map::ParentMap::default();
    let trait_surfaces = telos_semantic::traits::TraitSurfaceTable::new();
    let hierarchy = telos_semantic::types::relation::MapTypeHierarchy::new();
    let declarations = DeclarationTypeTable::new();
    let mut context = ProjectionNormalizationContext::new(
        ProjectionNormalizationMode::Exact {
            conformance_index: &conformance_index,
            witness_plans: &witness_plans,
            trait_surfaces: &trait_surfaces,
            derived_rules: None,
            declarations: &declarations,
            hierarchy: &hierarchy,
        },
        &mut budget,
        &cancel,
    );
    assert!(matches!(
        normalize_type(&mut store, projection, &mut context),
        ProjectionNormalizationResult::Symbolic(_)
    ));
    let StaticArgument::Value(index) = store.int_argument(telos_semantic::StaticInt::from(1)) else {
        panic!("static key")
    };
    let mut subst = TypeSubstitution::new();
    subst.bind(t, string);
    subst.bind_value(i, index);
    let specialized = subst.try_apply(&mut store, projection).unwrap();
    assert_eq!(
        normalize_type(&mut store, specialized, &mut context),
        ProjectionNormalizationResult::Normalized(string)
    );
    subst.bind(t, store.never());
    let specialized = subst.try_apply(&mut store, projection).unwrap();
    assert_eq!(
        normalize_type(&mut store, specialized, &mut context),
        ProjectionNormalizationResult::Normalized(store.never())
    );
}

#[test]
fn stable_tuple_g3_map_transforms_declared_bottom_and_unconstrained_tails() {
    use telos_semantic::types::store::AnonymousTupleRemainder as Tail;
    let mut env = setup();
    let never = env.store.never();
    let any = env.store.any();
    let list = env.declarations.form(&decl("List")).unwrap();
    let list_never = env.store.apply_type_form(list, &[never]).unwrap();
    let list_any = env.store.apply_type_form(list, &[any]).unwrap();
    let receiver = env
        .store
        .open_tuple(Box::new([TupleTypeElement::unlabeled(never)]), Tail::Unconstrained, Tail::None);
    let expected = env
        .store
        .open_tuple(Box::new([TupleTypeElement::unlabeled(list_never)]), Tail::Typed(list_any), Tail::None);
    env.resolver.insert_type_form_binding("MapInput", receiver);
    let mut diags = Vec::new();
    for selector in ["Element", "Map", "Positionals", "Labeled"] {
        let args = if selector == "Map" {
            vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]
        } else {
            vec![]
        };
        let annotation = proj_ann(ref_ann("MapInput"), selector, args);
        let actual = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &annotation, &mut diags);
        let expected = match selector {
            "Map" => expected,
            "Positionals" => receiver,
            "Labeled" => env.store.unit(),
            _ => never,
        };
        assert_eq!(actual, TypeFormResolution::Ready(expected), "{selector}: {diags:?}");
    }
    let open = env.store.open_tuple(Box::new([]), Tail::Unconstrained, Tail::None);
    env.resolver.insert_type_form_binding("OpenInput", open);
    let actual = resolve_type_form(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &proj_ann(ref_ann("OpenInput"), "Element", vec![]),
        &mut diags,
    );
    assert_eq!(actual, TypeFormResolution::Ready(any), "{diags:?}");
    assert!(diags.is_empty());
}

#[test]
fn stable_tuple_g3_union_members_keep_alternative_shapes() {
    let mut env = setup();
    let int = env.store.nominal(decl("Int"));
    let string = env.store.nominal(decl("String"));
    let boolean = env.store.nominal(decl("Bool"));
    let a = env
        .store
        .tuple(Box::new([TupleTypeElement::unlabeled(int), TupleTypeElement::labeled("name".into(), boolean)]));
    let b = env.store.tuple(Box::new([TupleTypeElement::unlabeled(string)]));
    let receiver = env.store.union(&[a, b]);
    env.resolver.insert_type_form_binding("UnionInput", receiver);
    let a_pos = env.store.tuple(Box::new([TupleTypeElement::unlabeled(int)]));
    let expected_pos = env.store.union(&[a_pos, b]);
    let expected_at = env.store.union(&[int, string]);
    let mut diags = Vec::new();
    for (annotation, expected) in [
        (proj_ann(ref_ann("UnionInput"), "Positionals", vec![]), expected_pos),
        (at_ann(ref_ann("UnionInput"), 0), expected_at),
        (at_ann(ref_ann("UnionInput"), 1), boolean),
    ] {
        assert_eq!(
            resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &annotation, &mut diags),
            TypeFormResolution::Ready(expected),
            "{diags:?}"
        );
    }
    assert!(diags.is_empty());
}
// ---------------------------------------------------------------------------
// 8. Stable Metadata Export and Deterministic Fingerprints
// ---------------------------------------------------------------------------

#[test]
fn test_stable_metadata_export_for_packs_and_projections() {
    let mut store = TypeStore::new();
    let module = ModuleId::universe_root();
    let int_id = store.nominal(DeclarationId::new(module.clone(), "Int".into()));
    let str_id = store.nominal(DeclarationId::new(module.clone(), "String".into()));

    // 1. Export TypePack
    let pack = store.type_pack(Box::new([int_id, str_id])).unwrap();
    let mut exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
    let pack_node = exporter.export_type_form(pack).expect("export type pack");
    let bundle = exporter.build_bundle(&[]).expect("build bundle with pack");
    assert!(matches!(&bundle.types[pack_node.0 as usize].form, TypeNode::TypePack(elems) if elems.len() == 2));
    validate_metadata_bundle(&bundle, &ValidationLimits::default()).expect("valid pack bundle");

    // 2. Export LabeledTypePack
    let labeled_pack = store
        .labeled_type_pack(Box::new([
            LabeledTypePackElement {
                label: "first".into(),
                element: int_id,
            },
            LabeledTypePackElement {
                label: "second".into(),
                element: str_id,
            },
        ]))
        .unwrap();
    let mut exporter2 = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
    let lab_node = exporter2.export_type_form(labeled_pack).expect("export labeled type pack");
    let bundle2 = exporter2.build_bundle(&[]).expect("build bundle with labeled pack");
    assert!(matches!(&bundle2.types[lab_node.0 as usize].form, TypeNode::LabeledTypePack(elems) if elems.len() == 2));
    validate_metadata_bundle(&bundle2, &ValidationLimits::default()).expect("valid labeled pack bundle");

    // 3. Verify fingerprint determinism across separate store instances
    let mut store_alt = TypeStore::new();
    let int_alt = store_alt.nominal(DeclarationId::new(module.clone(), "Int".into()));
    let str_alt = store_alt.nominal(DeclarationId::new(module.clone(), "String".into()));
    let pack_alt = store_alt.type_pack(Box::new([int_alt, str_alt])).unwrap();
    let mut exporter_alt = MetadataExporter::new(&store_alt, None, None, None, MetadataProfile::RuntimePublic);
    let pack_alt_node = exporter_alt.export_type_form(pack_alt).expect("export alt pack");
    let bundle_alt = exporter_alt.build_bundle(&[]).expect("build alt bundle");

    assert_eq!(
        bundle.types[pack_node.0 as usize].structural_fingerprint, bundle_alt.types[pack_alt_node.0 as usize].structural_fingerprint,
        "Structural fingerprints must match across independent store instances"
    );
}

// ---------------------------------------------------------------------------
// 9. Moderate Density Structural Operations (e.g. 64-element Tuple)
// ---------------------------------------------------------------------------

#[test]
fn test_moderate_density_tuple_indexing_and_mapping() {
    let mut env = setup();
    let int_id = env.store.nominal(decl("Int"));
    let str_id = env.store.nominal(decl("String"));

    const COUNT: usize = 64;
    const POS_COUNT: usize = 32;

    // Create 64 elements: 32 positional Ints followed by 32 labeled Strings
    let mut elements = Vec::with_capacity(COUNT);
    for _ in 0..POS_COUNT {
        elements.push((None, ref_ann("Int")));
    }
    for i in 0..(COUNT - POS_COUNT) {
        elements.push((Some(Box::leak(format!("f{i}").into_boxed_str()) as &str), ref_ann("String")));
    }
    let dense_tup = tuple_ann(elements);

    let mut diags = Vec::new();

    // Verify indexing at all positions in O(1) shape access
    for i in 0..COUNT {
        let ann = subscript_ann(dense_tup.clone(), i as i64);
        let res = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &ann, &mut diags);
        let expected = if i < POS_COUNT { int_id } else { str_id };
        assert_eq!(res.ty(), Some(expected), "Dense indexing mismatch at {i}");
    }

    // Verify negative indexing at -1 and -COUNT
    let last = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(dense_tup.clone(), -1),
        &mut diags,
    );
    assert_eq!(last.ty(), Some(str_id));

    let first = resolve_type_annotation(
        &mut env.store,
        &env.declarations,
        &env.resolver,
        &env.site,
        &subscript_ann(dense_tup.clone(), -(COUNT as i64)),
        &mut diags,
    );
    assert_eq!(first.ty(), Some(int_id));

    // Verify Map over 64 elements
    let map_ann = proj_ann(dense_tup, "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);
    let mapped_res = resolve_type_annotation(&mut env.store, &env.declarations, &env.resolver, &env.site, &map_ann, &mut diags);
    assert!(mapped_res.ty().is_some());
    assert!(diags.is_empty());
}

#[test]
fn canonical_structural_projection_metadata_round_trips_preserve_source_owners() {
    use telos_semantic::types::row::RecordRowTail;
    use telos_semantic::types::type_member::TypeMemberDeclarationId;

    let mut env = setup();
    let owner_param_decl = decl("SymbolicMetadataOwner");
    let ts_param = env.store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(owner_param_decl.clone()),
        0,
        "Ts",
        KindId::TYPE_PACK,
    ));
    let es_param = env.store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(owner_param_decl.clone()),
        1,
        "Es",
        KindId::COMPLETE_TYPE_PACK,
    ));
    let fs_param = env.store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(owner_param_decl),
        2,
        "Fs",
        KindId::RECORD_ROW,
    ));

    let open_row = env.store.record_row_checked(Vec::new(), RecordRowTail::Parameter(fs_param)).expect("open row");
    let open_record = env
        .store
        .record_row_type_checked(Vec::new(), RecordRowTail::Parameter(fs_param))
        .expect("open record");
    env.resolver.insert_parameter("Ts", env.store.parameter_form(ts_param));
    env.resolver.insert_parameter("Es", env.store.parameter_form(es_param));
    env.resolver.insert_type_form_binding("OpenRec", open_record);
    env.resolver.insert_record_row_binding("Fs", fs_param);

    let mut diagnostics = Vec::new();
    let ts_map = proj_ann(ref_ann("Ts"), "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);
    let rec_fields_map = proj_ann(
        proj_ann(ref_ann("OpenRec"), "Fields", vec![]),
        "Map",
        vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))],
    );
    let fs_map = proj_ann(ref_ann("Fs"), "Map", vec![TypeMemberArgumentSyntax::TypeForm(ref_ann("List"))]);
    let es_pos = proj_ann(ref_ann("Es"), "Positionals", vec![]);
    let es_lab = proj_ann(ref_ann("Es"), "Labeled", vec![]);

    let TypeFormResolution::Ready(ts_map_ty) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &ts_map, &mut diagnostics) else {
        panic!("Ts::Map<List> must resolve: {diagnostics:?}");
    };
    let TypeFormResolution::Ready(rec_fields_map_ty) =
        resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &rec_fields_map, &mut diagnostics)
    else {
        panic!("OpenRec::Fields::Map<List> must resolve: {diagnostics:?}");
    };
    let TypeFormResolution::Ready(fs_map_ty) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &fs_map, &mut diagnostics) else {
        panic!("Fs::Map<List> must resolve: {diagnostics:?}");
    };
    let TypeFormResolution::Ready(es_pos_ty) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &es_pos, &mut diagnostics) else {
        panic!("Es::Positionals must resolve: {diagnostics:?}");
    };
    let TypeFormResolution::Ready(es_lab_ty) = resolve_type_form(&mut env.store, &env.declarations, &env.resolver, &env.site, &es_lab, &mut diagnostics) else {
        panic!("Es::Labeled must resolve: {diagnostics:?}");
    };
    assert!(diagnostics.is_empty(), "{diagnostics:?}");

    let type_pack_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::TypePack)
        .expect("canonical TypePack owner");
    let complete_pack_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::CompleteTypePack)
        .expect("canonical CompleteTypePack owner");
    let record_fields_owner = env
        .declarations
        .intrinsic_type_owner_declaration(IntrinsicTypeOwner::RecordRow)
        .expect("canonical RecordFields owner");

    assert!(matches!(
        env.store.get(fs_map_ty),
        TypeData::TypeMemberProjection(proj)
            if proj.subject == ProjectionSubject::RecordRow(open_row)
                && proj.source_declaration.as_ref() == Some(&TypeMemberDeclarationId::new(record_fields_owner.clone(), TypeMemberSelector::named("Map")))
    ));

    for (ty, expected_owner, expected_selector, expected_path) in [
        (ts_map_ty, type_pack_owner, "Map", vec!["tuple"]),
        (rec_fields_map_ty, record_fields_owner, "Map", vec!["record"]),
        (es_pos_ty, complete_pack_owner.clone(), "Positionals", vec!["tuple"]),
        (es_lab_ty, complete_pack_owner, "Labeled", vec!["tuple"]),
    ] {
        let mut exporter = MetadataExporter::new(&env.store, None, None, None, MetadataProfile::RuntimePublic);
        let node_id = exporter.export_type_form(ty).expect("export symbolic structural projection");
        let bundle = exporter.build_bundle(&[]).expect("build metadata bundle");
        validate_metadata_bundle(&bundle, &ValidationLimits::default()).expect("validate projection bundle");
        let TypeNode::TypeMemberProjection(exported) = &bundle.types[node_id.0 as usize].form else {
            panic!("expected TypeNode::TypeMemberProjection");
        };
        let stable_member = exported.source_declaration.as_ref().expect("canonical source_declaration retained");
        assert_eq!(stable_member.selector.as_ref(), expected_selector);
        let expected_member = TypeMemberDeclarationId::new(expected_owner, TypeMemberSelector::named(expected_selector));
        assert_eq!(
            stable_member.owner,
            telos_semantic::metadata::stable_identity::to_stable_declaration(&expected_member.owner)
        );
        let exported_module_segments: Vec<&str> = stable_member.owner.module.path.iter().map(AsRef::as_ref).collect();
        assert_eq!(exported_module_segments, expected_path);
    }
}

#[test]
fn stable_tuple_g3_exact_nominal_inhabitance_and_dependencies() {
    use crate::semantic::support::WorkspaceFixture;
    use num_bigint::BigInt;
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use telos_semantic::types::store::AnonymousTupleRemainder as Tail;
    use telos_semantic::types::tuple_calculus::{CalculusControl, InhabitanceAuthority, LookupKey, Observation, Presence, element, lookup};

    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
data Product(_ value: Int)
data Dead(_ impossible: Never)
data Chain { End; Link(_ next: Chain) }
data Loop { Next(_ next: Loop) }
data Generic<T>(_ value: T)
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
    let mut store = (*snapshot.store).clone();
    let int = store.nominal(decl("Int"));
    let product = snapshot.declarations.form(&fixture.decl("main", "Product")).unwrap();
    let dead = snapshot.declarations.form(&fixture.decl("main", "Dead")).unwrap();
    let chain = snapshot.declarations.form(&fixture.decl("main", "Chain")).unwrap();
    let loop_ty = snapshot.declarations.form(&fixture.decl("main", "Loop")).unwrap();
    let generic = snapshot.declarations.form(&fixture.decl("main", "Generic")).unwrap();
    let generic_int = store.apply_type_form(generic, &[int]).unwrap();
    let never = store.never();
    let generic_never = store.apply_type_form(generic, &[never]).unwrap();
    let observed = RefCell::new(BTreeSet::new());
    let observe = |owner: &DeclarationId, is_enum| {
        observed.borrow_mut().insert((owner.clone(), is_enum));
    };
    let mut budget = QueryBudget::new(100_000);
    let cancel = CancellationToken::new();
    let mut control = CalculusControl {
        budget: &mut budget,
        cancel: &cancel,
        authority: Some(InhabitanceAuthority {
            declarations: &snapshot.declarations,
            hierarchy: snapshot.hierarchy.as_ref(),
            enums: Some(&snapshot.enum_semantics),
            data: Some(&snapshot.data_semantics),
            observe: &observe,
            observe_missing: None,
        }),
    };
    for (ty, inhabited) in [
        (product, true),
        (dead, false),
        (chain, true),
        (loop_ty, false),
        (generic_int, true),
        (generic_never, false),
    ] {
        let receiver = store.tuple(Box::new([TupleTypeElement::unlabeled(ty)]));
        let facts = lookup(&mut store, receiver, LookupKey::Integer(&BigInt::from(0)), &mut control).unwrap();
        if inhabited {
            let Observation::Resolved(facts) = facts else {
                panic!("expected inhabited {}: {facts:?}", store.format_type(ty));
            };
            assert_eq!(facts.payload, ty);
            assert_eq!(facts.presence, Presence::Guaranteed);
            assert!(facts.slot.is_some());
        } else {
            assert_eq!(facts, Observation::Uninhabited, "{}", store.format_type(ty));
        }
    }
    let receiver = store.open_tuple(Box::new([TupleTypeElement::unlabeled(int)]), Tail::Typed(dead), Tail::None);
    assert_eq!(element(&mut store, receiver, &mut control).unwrap(), Observation::Resolved(int));
    let Observation::Resolved(absent) = lookup(&mut store, receiver, LookupKey::Integer(&BigInt::from(1)), &mut control).unwrap() else {
        panic!("empty tail");
    };
    assert_eq!(absent.presence, Presence::Impossible);
    for (name, is_enum) in [("Product", false), ("Dead", false), ("Generic", false), ("Chain", true), ("Loop", true)] {
        assert!(observed.borrow().contains(&(fixture.decl("main", name), is_enum)), "missing {name} dependency");
    }
    let t = store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(fixture.decl("main", "Generic")),
        99,
        "Unknown",
        KindId::TYPE,
    ));
    let t = store.parameter_form(t);
    let receiver = store.tuple(Box::new([TupleTypeElement::unlabeled(t)]));
    let Observation::Resolved(fixed_generic) = lookup(&mut store, receiver, LookupKey::Integer(&BigInt::from(0)), &mut control).unwrap() else {
        panic!("T10: fixed generic element (T,) at 0 must resolve");
    };
    assert_eq!(fixed_generic.payload, t);
    assert_eq!(fixed_generic.presence, Presence::Guaranteed);
    let open_tail = store.open_tuple(Box::new([]), Tail::Typed(t), Tail::None);
    assert_eq!(
        lookup(&mut store, open_tail, LookupKey::Integer(&BigInt::from(0)), &mut control).unwrap(),
        Observation::Symbolic
    );
}
