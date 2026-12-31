use telos_native_meta::UniverseKey;
use telos_semantic::core_surface::universe_declaration;
use telos_semantic::identity::DeclarationId;
use telos_semantic::structural::{OrderedProductOrigin, StructuralClassifier};
use telos_semantic::types::id::KindId;
use telos_semantic::types::store::TypeData;

#[test]
fn ordered_data_reflection_specializes_components_and_keeps_nominal_owners() {
    let case = super::support::analyze_adt(
        r#"
data Pair<T>(_ first: T, _ second: String)
data Twin<T>(_ first: T, _ second: String)
"#,
    );
    case.assert_no_diagnostics();

    let snapshot = &case.analysis.snapshot;
    let mut types = (*snapshot.store).clone();
    let int = types.nominal_type(universe_declaration(UniverseKey::Int));
    let string = types.nominal_type(universe_declaration(UniverseKey::String));
    let classifier = StructuralClassifier::new(&snapshot.data_semantics, &snapshot.enum_semantics);

    for name in ["Pair", "Twin"] {
        let owner = DeclarationId::new(case.module.clone(), name.into());
        let info = snapshot.data_semantics.data_info(&owner).expect("data semantic product");
        assert_eq!(
            classifier.classify(&types, info.root_form),
            telos_semantic::StructuralClassification::Unsupported
        );
        let specialized = types.apply_type_form(info.root_form, &[int]).expect("generic data specialization");
        let structure = classifier.ordered_product(&mut types, specialized).unwrap().expect("ordered data structure");
        assert_eq!(structure.origin, OrderedProductOrigin::Data { owner });
        assert_eq!(structure.state, telos_semantic::data_semantics::DataProductShapeState::Concrete);
        assert_eq!(structure.positional_entries.len(), 2);
        assert_eq!(structure.positional_entries[0].ty, Some(int));
        assert_eq!(structure.positional_entries[1].ty, Some(string));
        assert!(structure.labeled_entries.is_empty());
    }

    let pair = DeclarationId::new(case.module.clone(), "Pair".into());
    let twin = DeclarationId::new(case.module, "Twin".into());
    let pair_info = snapshot.data_semantics.data_info(&pair).unwrap();
    let twin_info = snapshot.data_semantics.data_info(&twin).unwrap();
    let pair_type = types.apply_type_form(pair_info.root_form, &[int]).unwrap();
    let twin_type = types.apply_type_form(twin_info.root_form, &[int]).unwrap();
    assert_ne!(pair_type, twin_type, "identical payloads do not erase nominal identity");
    assert!(matches!(types.get(pair_type), TypeData::Applied { .. }));
    assert!(matches!(types.get(twin_type), TypeData::Applied { .. }));
}

#[test]
fn sum_reflection_is_ordered_shallow_and_specializes_variant_fields() {
    let case = super::support::analyze_adt(
        r#"
data Result<T, E> {
    Ok(_ value: T) -> Result<T, E>
    Err(_ error: E) -> Result<T, E>
}
data Node {
    Next(_ child: Node) -> Node
}
data Family {
    Same
    Same()
    Same(_ value: Int)
}
data Expr<T> {
    Int(_ value: Int) -> Expr<Int>
    Bool(_ value: Bool) -> Expr<Bool>
}
"#,
    );
    case.assert_no_diagnostics();

    let snapshot = &case.analysis.snapshot;
    let mut types = (*snapshot.store).clone();
    let classifier = StructuralClassifier::new(&snapshot.data_semantics, &snapshot.enum_semantics);
    let int = types.nominal_type(universe_declaration(UniverseKey::Int));
    let string = types.nominal_type(universe_declaration(UniverseKey::String));

    let result_owner = DeclarationId::new(case.module.clone(), "Result".into());
    let result_info = snapshot.enum_semantics.enum_info(&result_owner).expect("Result EnumInfo");
    let result_type = types.apply_type_form(result_info.root_form, &[int, string]).expect("specialized Result");
    let result = classifier.sum(&mut types, result_type).unwrap().expect("Sum descriptor");
    assert_eq!(result.ty, result_type);
    assert_eq!(result.owner, result_owner);
    assert_eq!(
        result.variants.iter().map(|variant| &variant.declaration.variant).collect::<Vec<_>>(),
        result_info.variants.iter().collect::<Vec<_>>(),
        "exact Variant identities retain declaration order"
    );
    assert_eq!(result.variants[0].exact_case.fields[0].specialized_type, Some(int));
    assert_eq!(result.variants[1].exact_case.fields[0].specialized_type, Some(string));
    assert!(result.variants.iter().all(|variant| variant.exact_case.result_type == result_type));

    let node_owner = DeclarationId::new(case.module.clone(), "Node".into());
    let node_type = types.nominal_type(node_owner.clone());
    let node = classifier.sum(&mut types, node_type).unwrap().expect("recursive Node Sum");
    assert_eq!(node.variants.len(), 1);
    assert_eq!(node.variants[0].exact_case.fields[0].specialized_type, Some(node_type));
    assert_eq!(
        node.variants[0].exact_case.enum_type, node_type,
        "reflection stores a reference instead of expanding recursively"
    );

    let family_owner = DeclarationId::new(case.module.clone(), "Family".into());
    let family_type = types.nominal_type(family_owner.clone());
    let family_info = snapshot.enum_semantics.enum_info(&family_owner).unwrap();
    let family = classifier.sum(&mut types, family_type).unwrap().expect("same-name Variant family");
    assert_eq!(family.variants.len(), 3);
    assert_eq!(
        family.variants.iter().map(|variant| &variant.declaration.variant).collect::<Vec<_>>(),
        family_info.variants.iter().collect::<Vec<_>>()
    );
    let family_id = family.variants[0].declaration.family.clone().expect("family identity");
    assert!(family.variants.iter().all(|variant| variant.declaration.family.as_ref() == Some(&family_id)));

    let expr_owner = DeclarationId::new(case.module, "Expr".into());
    let expr_info = snapshot.enum_semantics.enum_info(&expr_owner).unwrap();
    assert!(
        expr_info
            .variants
            .iter()
            .any(|variant| !snapshot.enum_semantics.variant_info(variant).unwrap().case_environment.bindings.is_empty())
    );
    let expr_type = types.apply_type_form(expr_info.root_form, &[int]).expect("specialized Expr");
    let expr = classifier.sum(&mut types, expr_type).unwrap().expect("GADT Sum structure");
    assert_eq!(expr.variants.len(), 2);
    assert_eq!(expr.variants[0].exact_case.fields[0].specialized_type, Some(int));
    assert_eq!(
        expr.variants[1].exact_case.fields[0].specialized_type,
        Some(types.nominal_type(universe_declaration(UniverseKey::Bool)))
    );
    assert_eq!(types.kind_of(expr_type), KindId::TYPE);
}

#[test]
fn slot_only_data_projection_excludes_hidden_state_without_erasing_layout() {
    use telos_semantic::data_semantics::materialize_data_product_shape;

    let case = super::support::analyze_adt(
        r#"
data Ordered<T>(_ first: Int, last: String, _hidden: T)
data Unordered<T> { _secret: T, visible: Int }
data Hidden<T>(_ _state: T)
"#,
    );
    case.assert_no_diagnostics();
    let snapshot = &case.analysis.snapshot;
    let mut types = (*snapshot.store).clone();
    let int = types.nominal_type(universe_declaration(UniverseKey::Int));
    let classifier = StructuralClassifier::new(&snapshot.data_semantics, &snapshot.enum_semantics);
    for (name, physical_len) in [("Ordered", 3), ("Unordered", 2), ("Hidden", 1)] {
        let owner = DeclarationId::new(case.module.clone(), name.into());
        let info = snapshot.data_semantics.data_info(&owner).unwrap();
        let ty = types.apply_type_form(info.root_form, &[int]).unwrap();
        let full = materialize_data_product_shape(&mut types, info, ty).unwrap();
        assert_eq!(full.components.len(), physical_len);
        assert_eq!(info.constructor.parameters.len(), physical_len);
        if name == "Unordered" {
            let shape = classifier.unordered_product(&mut types, ty).unwrap().unwrap();
            assert_eq!(shape.fields.len(), 1);
            assert_eq!(shape.fields[0].component, Some(info.components[1].id.clone()));
        } else {
            let shape = classifier.ordered_product(&mut types, ty).unwrap().unwrap();
            if name == "Hidden" {
                assert!(shape.positional_entries.is_empty());
                assert!(shape.labeled_entries.is_empty());
            } else {
                assert_eq!(shape.positional_entries.len(), 1);
                assert_eq!(shape.labeled_entries.len(), 1);
                assert_eq!(shape.labeled_entries[0].component, Some(info.components[1].id.clone()));
            }
        }
    }
}

#[test]
fn slot_only_ordered_components_cannot_create_projection_holes() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let case = super::support::analyze_adt("data Invalid(_ _hidden: Int, _ visible: Int)\ndata Valid { _hidden: Int, visible: Int }");
    assert_eq!(
        case.diagnostics()
            .filter(|diagnostic| diagnostic.code == DiagnosticCode::DataProjectionOrder)
            .count(),
        1,
        "only ordered products forbid projection holes"
    );
}

#[test]
fn sum_reflection_does_not_publish_free_constructor_local_binders() {
    use telos_semantic::member_projection::StaticMemberProjectionOutcome;
    use telos_semantic::structural_reflection::StructuralReflectionProjector;

    let case = super::support::analyze_adt(
        r#"
data Visible {
    Wrap<U>(_ value: U) -> Visible
}
data Hidden {
    Wrap<U>(_ value: Int, _ _hidden: U) -> Hidden
}
"#,
    );
    case.assert_no_diagnostics();
    let snapshot = &case.analysis.snapshot;
    let visible = snapshot.declarations.form(&DeclarationId::new(case.module.clone(), "Visible".into())).unwrap();
    let hidden = snapshot.declarations.form(&DeclarationId::new(case.module.clone(), "Hidden".into())).unwrap();
    let mut types = (*snapshot.store).clone();
    let mut values = telos_semantic::static_value::StaticValueStore::new();
    let ids = telos_semantic::core_surface::identity::StructuralUniverseIds::new();
    let classifier = StructuralClassifier::new(&snapshot.data_semantics, &snapshot.enum_semantics);
    let mut projector = StructuralReflectionProjector::new(
        classifier,
        &ids,
        &mut types,
        &mut values,
        &snapshot.declarations,
        &snapshot.data_semantics,
        &snapshot.enum_semantics,
    );
    assert!(matches!(
        projector.project_sum_variants(visible).unwrap(),
        StaticMemberProjectionOutcome::Stuck(_)
    ));
    assert!(matches!(
        projector.project_sum_variants(hidden).unwrap(),
        StaticMemberProjectionOutcome::ReducedValue(_)
    ));
}

#[test]
fn nominal_product_projection_resolves_only_authorized_coordinates() {
    use telos_semantic::data_semantics::{
        DataProductShapeMaterializationError, DataProjectionCoordinate as Coordinate, DataProjectionSelectionError as SelectionError, NominalProductProjection,
    };
    use telos_semantic::field_key::FieldKey;

    let case = super::support::analyze_adt(
        r#"
data Ordered<T>(_ first: T, second: Int, _hidden: String)
data Unordered<T> { _hidden: String, first: T, second: Int }
data Empty(_ _hidden: Int)
data Other(_ value: Int)
"#,
    );
    case.assert_no_diagnostics();
    let snapshot = &case.analysis.snapshot;
    let mut types = (*snapshot.store).clone();
    let int = types.nominal_type(universe_declaration(UniverseKey::Int));
    let info = |name: &str| {
        snapshot
            .data_semantics
            .data_info(&DeclarationId::new(case.module.clone(), name.into()))
            .unwrap()
    };

    let ordered = info("Ordered");
    let ty = types.apply_type_form(ordered.root_form, &[int]).unwrap();
    let projection = NominalProductProjection::form(&mut types, ordered, ty, |_| true).unwrap();
    let first = Coordinate::Positional(0);
    let second = Coordinate::Labeled("second".into());
    let selected = projection.select(&[second.clone(), first.clone()], true).unwrap();
    assert_eq!(selected[0].component.as_ref(), Some(&ordered.components[1].id));
    assert_eq!(selected[1].component.as_ref(), Some(&ordered.components[0].id));
    assert_eq!(selected[1].ty, Some(int));
    assert_eq!(projection.select(std::slice::from_ref(&first), true), Err(SelectionError::Incomplete));
    assert_eq!(projection.select(&[first.clone(), first.clone()], true), Err(SelectionError::Duplicate));
    assert_eq!(
        projection.select(&[Coordinate::Labeled("first".into())], false),
        Err(SelectionError::Unavailable)
    );
    assert_eq!(
        projection.select(&[Coordinate::Labeled("hidden".into())], false),
        Err(SelectionError::Unavailable)
    );

    let prefix = NominalProductProjection::form(&mut types, ordered, ty, |component| component.local_name.as_ref() != "second").unwrap();
    assert!(prefix.select(&[first], true).is_ok());
    assert_eq!(prefix.select(&[second], false), Err(SelectionError::Unavailable));
    assert!(matches!(
        NominalProductProjection::form(&mut types, ordered, info("Other").root_form, |_| true),
        Err(DataProductShapeMaterializationError::WrongOwner)
    ));

    let unordered = info("Unordered");
    let ty = types.apply_type_form(unordered.root_form, &[int]).unwrap();
    let subset = NominalProductProjection::form(&mut types, unordered, ty, |component| component.local_name.as_ref() != "first").unwrap();
    let selected = subset.select(&[Coordinate::Key(FieldKey::symbol("second"))], true).unwrap();
    assert_eq!(selected[0].component.as_ref(), Some(&unordered.components[2].id));
    assert_eq!(
        subset.select(&[Coordinate::Key(FieldKey::symbol("hidden"))], false),
        Err(SelectionError::Unavailable)
    );

    let empty = info("Empty");
    let empty_projection = NominalProductProjection::form(&mut types, empty, empty.root_form, |_| true).unwrap();
    assert!(empty_projection.select(&[], true).unwrap().is_empty());
}
