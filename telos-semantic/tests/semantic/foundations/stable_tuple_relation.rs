use telos_modules::identity::ModuleId;
use telos_semantic::identity::DeclarationId;
use telos_semantic::types::relation::{MapTypeHierarchy, is_subtype};
use telos_semantic::types::store::{AnonymousTupleRemainder, TupleTypeElement, TypeData, TypeStore};

fn test_decl(name: &str) -> DeclarationId {
    DeclarationId::new(ModuleId::universe_root(), name.into())
}

#[test]
fn stable_tuple_unit_and_any_tail_admission() {
    use AnonymousTupleRemainder::{None as Closed, Typed, Unconstrained};
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let unit = store.unit();
    let any = store.any();
    let int = store.nominal(test_decl("Int"));
    for (pos, lab) in [(Typed(int), Closed), (Closed, Typed(int)), (Unconstrained, Unconstrained)] {
        let open = store.open_tuple(Box::new([]), pos, lab);
        assert!(is_subtype(&mut store, &hierarchy, unit, open));
        assert!(!is_subtype(&mut store, &hierarchy, open, unit));
    }
    let required = store.tuple(Box::new([TupleTypeElement::unlabeled(int)]));
    assert!(!is_subtype(&mut store, &hierarchy, unit, required));
    for (pos, lab, typed_pos, typed_lab) in [
        (Unconstrained, Closed, Typed(any), Closed),
        (Closed, Unconstrained, Closed, Typed(any)),
        (Unconstrained, Unconstrained, Typed(any), Typed(any)),
    ] {
        let unconstrained = store.open_tuple(Box::new([]), pos, lab);
        let typed = store.open_tuple(Box::new([]), typed_pos, typed_lab);
        assert_ne!(typed, unconstrained);
        assert!(is_subtype(&mut store, &hierarchy, typed, unconstrained));
        assert!(is_subtype(&mut store, &hierarchy, unconstrained, typed));
    }
}

#[test]
fn stable_tuple_required_never_preserves_shape_but_is_bottom() {
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let never = store.never();
    let unit = store.unit();
    let int = store.nominal(test_decl("Int"));
    let bottom_tuple = store.tuple(Box::new([TupleTypeElement::labeled("required".into(), never)]));
    assert_ne!(bottom_tuple, never);
    assert_ne!(bottom_tuple, unit);
    assert!(matches!(store.get(bottom_tuple), TypeData::Tuple(_)));
    assert!(is_subtype(&mut store, &hierarchy, bottom_tuple, never));
    assert!(is_subtype(&mut store, &hierarchy, bottom_tuple, unit));
    assert!(is_subtype(&mut store, &hierarchy, bottom_tuple, int));
    assert!(!is_subtype(&mut store, &hierarchy, unit, bottom_tuple));
}

#[test]
fn stable_tuple_ordered_label_relation() {
    use AnonymousTupleRemainder::{None as Closed, Typed};
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let int = store.nominal(test_decl("Int"));
    let string = store.nominal(test_decl("String"));
    let ordered = store.tuple(Box::new([
        TupleTypeElement::labeled("name".into(), string),
        TupleTypeElement::labeled("ready".into(), int),
    ]));
    let reordered = store.tuple(Box::new([
        TupleTypeElement::labeled("ready".into(), int),
        TupleTypeElement::labeled("name".into(), string),
    ]));
    let open = store.open_tuple(Box::new([TupleTypeElement::labeled("name".into(), string)]), Closed, Typed(int));
    assert!(is_subtype(&mut store, &hierarchy, ordered, open));
    assert!(!is_subtype(&mut store, &hierarchy, reordered, open));
    assert!(!is_subtype(&mut store, &hierarchy, reordered, ordered));
}

#[test]
fn stable_tuple_checked_formation_rejects_invalid_shapes_without_publication() {
    use AnonymousTupleRemainder::{None as Closed, Typed};
    use telos_semantic::types::id::TypeId;
    use telos_semantic::types::store::{TupleFormationError as E, TupleLane};
    let mut store = TypeStore::new();
    let any = store.any();
    let pack = store.type_pack(Box::new([any])).unwrap();
    let count = store.type_count();

    assert!(matches!(
        store.try_tuple(Box::new([
            TupleTypeElement::labeled("x".into(), any),
            TupleTypeElement::labeled("x".into(), any)
        ])),
        Err(E::DuplicateLabel(_))
    ));
    assert!(matches!(
        store.try_tuple(Box::new([TupleTypeElement::labeled("x".into(), any), TupleTypeElement::unlabeled(any)])),
        Err(E::PositionalAfterLabel { index: 1 })
    ));
    assert!(matches!(
        store.try_tuple(Box::new([TupleTypeElement::unlabeled(pack)])),
        Err(E::InvalidElementKind { index: 0, .. })
    ));
    assert!(matches!(
        store.try_open_tuple(Box::new([]), Closed, Typed(pack)),
        Err(E::InvalidTailKind { lane: TupleLane::Labeled, .. })
    ));
    assert!(matches!(
        store.try_tuple(Box::new([TupleTypeElement::unlabeled(TypeId::DUMMY)])),
        Err(E::UnknownElementType { index: 0, .. })
    ));
    assert!(matches!(
        store.try_open_tuple(Box::new([]), Typed(TypeId::DUMMY), Closed),
        Err(E::UnknownTailType {
            lane: TupleLane::Positional,
            ..
        })
    ));
    assert_eq!(store.type_count(), count);
}

#[test]
fn stable_tuple_bottom_tail_normalization_and_substitution() {
    use AnonymousTupleRemainder::{None as Closed, Typed, Unconstrained};
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::types::substitution::TypeSubstitution;
    let mut store = TypeStore::new();
    let never = store.never();
    let unit = store.unit();
    let any = store.any();
    assert_eq!(store.try_open_tuple(Box::new([]), Typed(never), Typed(never)).unwrap(), unit);
    assert_eq!(store.open_tuple(Box::new([]), Closed, Typed(never)), unit);
    let fixed = store.tuple(Box::new([TupleTypeElement::unlabeled(never)]));
    assert_eq!(
        store.open_tuple(Box::new([TupleTypeElement::unlabeled(never)]), Typed(never), Typed(never)),
        fixed
    );
    assert_ne!(fixed, never);
    assert_ne!(fixed, unit);
    let typed = store.open_tuple(Box::new([]), Typed(any), Closed);
    let unbounded = store.open_tuple(Box::new([]), Unconstrained, Closed);
    assert_ne!(typed, unbounded);
    let parameter = store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(test_decl("OpenTuple")),
        0,
        "T",
        KindId::TYPE,
    ));
    let param_form = store.parameter_form(parameter);
    let shape = store.open_tuple(Box::new([]), Typed(param_form), Typed(param_form));
    let mut subst = TypeSubstitution::new();
    subst.bind(parameter, never);
    assert_eq!(subst.try_apply(&mut store, shape).unwrap(), unit);
    assert_eq!(subst.apply(&mut store, shape), unit);
    let mixed = store.open_tuple(Box::new([TupleTypeElement::labeled("x".into(), any)]), Typed(param_form), Unconstrained);
    let expected = store.open_tuple(Box::new([TupleTypeElement::labeled("x".into(), any)]), Closed, Unconstrained);
    assert_eq!(subst.try_apply(&mut store, mixed).unwrap(), expected);
}

#[test]
fn stable_tuple_borrowed_shape_keeps_lanes_and_unit() {
    use AnonymousTupleRemainder::{None as Closed, Typed, Unconstrained};
    use telos_semantic::types::store::TupleLane;
    let mut store = TypeStore::new();
    let any = store.any();
    let unit = store.unit();
    let tuple = store.open_tuple(
        Box::new([
            TupleTypeElement::unlabeled(unit),
            TupleTypeElement::labeled("z".into(), any),
            TupleTypeElement::labeled("a".into(), unit),
        ]),
        Typed(any),
        Unconstrained,
    );
    let shape = store.tuple_shape(tuple).unwrap();
    assert_eq!(shape.positional_fixed.len(), 1);
    assert_eq!(shape.labeled_fixed.len(), 2);
    assert_eq!(shape.fixed(TupleLane::Labeled, 0).unwrap().label.as_deref(), Some("z"));
    assert_eq!(shape.fixed(TupleLane::Labeled, 1).unwrap().label.as_deref(), Some("a"));
    assert_eq!(shape.fixed(TupleLane::Labeled, 2), None);
    assert_eq!(shape.positional_tail, Typed(any));
    assert_eq!(shape.labeled_tail, Unconstrained);
    let empty = store.tuple_shape(unit).unwrap();
    assert!(empty.is_closed());
    assert_eq!(empty.positional_tail, Closed);
    assert!(empty.positional_fixed.is_empty() && empty.labeled_fixed.is_empty());
    assert!(store.tuple_shape(any).is_none());
}

#[test]
fn stable_tuple_portable_graph_rejects_noncanonical_shapes() {
    use AnonymousTupleRemainder::{Typed, Unconstrained};
    use telos_compiler_artifact::ValidationLimits;
    use telos_compiler_artifact::semantic::type_store::{TupleRemainderV1, TypeV1};
    use telos_semantic::metadata::stable_identity::StableIdentityContext;
    use telos_semantic::types::store::artifact::TypeExportContext;

    let mut source = TypeStore::new();
    let unit = source.unit();
    let never = source.never();
    let any = source.any();
    let open = source.open_tuple(
        Box::new([
            TupleTypeElement::unlabeled(unit),
            TupleTypeElement::labeled("z".into(), any),
            TupleTypeElement::labeled("a".into(), unit),
        ]),
        Typed(any),
        Unconstrained,
    );
    let closed = source.tuple(Box::new([TupleTypeElement::unlabeled(unit)]));
    let limits = ValidationLimits::default();
    let projects = telos_modules::ProjectUniverse::new();
    let export = TypeExportContext::new_full(&source, StableIdentityContext::new(&projects)).unwrap();
    let open_id = export.ty(open).unwrap();
    let closed_id = export.ty(closed).unwrap();
    let never_id = export.ty(never).unwrap();
    let graph = export.project_graph(&source, &limits).unwrap();
    let (restored, relocation) = TypeStore::import_type_graph(&graph, &limits).unwrap();
    let shape = restored.tuple_shape(relocation.ty(open_id).unwrap()).unwrap();
    assert_eq!(shape.labeled_fixed[0].label.as_deref(), Some("z"));
    assert_eq!(shape.labeled_fixed[1].label.as_deref(), Some("a"));
    assert_eq!(shape.positional_tail, Typed(restored.any()));
    assert_eq!(shape.labeled_tail, Unconstrained);
    assert!(restored.tuple_shape(relocation.ty(closed_id).unwrap()).unwrap().is_closed());

    for malformed in 0..4 {
        let mut forged = graph.clone();
        let id = if malformed == 3 { closed_id } else { open_id };
        let TypeV1::Tuple { tuple } = &mut forged.types[id.0 as usize].form else {
            panic!("expected Tuple graph entry")
        };
        match malformed {
            0 => tuple.elements[2].label = tuple.elements[1].label.clone(),
            1 => tuple.elements.swap(0, 1),
            2 => tuple.positionals = TupleRemainderV1::Typed { ty: never_id },
            3 => {
                tuple.elements.clear();
                tuple.positionals = TupleRemainderV1::None;
                tuple.labeled = TupleRemainderV1::None;
            }
            _ => unreachable!(),
        }
        assert!(TypeStore::import_type_graph(&forged, &limits).is_err(), "malformed case {malformed}");
    }
}

#[test]
fn stable_tuple_static_metadata_import_preserves_open_lanes() {
    use AnonymousTupleRemainder::{Typed, Unconstrained};
    use telos_semantic::metadata::{export::MetadataExporter, import::SemanticMetadataImporter};
    use telos_semantic::static_value::StaticValueStore;
    use telos_type_meta::header::MetadataProfile;
    let mut source = TypeStore::new();
    let any = source.any();
    let unit = source.unit();
    let open = source.open_tuple(Box::new([TupleTypeElement::labeled("z".into(), unit)]), Typed(any), Unconstrained);
    let mut exporter = MetadataExporter::new(&source, None, None, None, MetadataProfile::RuntimePublic);
    let node = exporter.export_type_form(open).unwrap();
    let bundle = exporter.build_bundle(&[]).unwrap();
    let mut store = TypeStore::new();
    let mut values = StaticValueStore::new();
    let projects = telos_modules::ProjectUniverse::new();
    let mut importer = SemanticMetadataImporter::new(&bundle, &mut values, &mut store, &projects);
    let imported = importer.resolve_type(node).unwrap();
    let shape = store.tuple_shape(imported).unwrap();
    assert_eq!(shape.positional_tail, Typed(store.any()));
    assert_eq!(shape.labeled_tail, Unconstrained);
    assert_eq!(shape.labeled_fixed[0].label.as_deref(), Some("z"));
    assert_eq!(shape.labeled_fixed[0].ty, store.unit());
}

#[path = "../../support/stable_tuple_oracle.rs"]
mod stable_tuple_oracle;

#[test]
fn stable_tuple_production_relation_matches_independent_oracle() {
    use AnonymousTupleRemainder as R;
    use std::collections::HashMap;
    use telos_semantic::types::id::TypeId;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget, RelationOutcome};
    use telos_semantic::types::relation::check_subtype_bounded;
    let corpus = stable_tuple_oracle::load();
    let mut store = TypeStore::new();
    let mut atoms = HashMap::new();
    for name in ["Int", "String", "Bool", "Symbol", "Other"] {
        atoms.insert(name, store.nominal(test_decl(if name == "Other" { "Float" } else { name })));
    }
    fn payload(store: &mut TypeStore, atoms: &HashMap<&str, TypeId>, text: &str) -> TypeId {
        match text {
            "Any" => store.any(),
            "Never" => store.never(),
            _ => store.union(&text.split('|').map(|atom| atoms[atom]).collect::<Vec<_>>()),
        }
    }
    let mut shapes = Vec::new();
    for s in &corpus.shapes {
        let mut elements = Vec::new();
        for ty in &s.p {
            elements.push(TupleTypeElement::unlabeled(payload(&mut store, &atoms, ty)));
        }
        for (label, ty) in &s.l {
            elements.push(TupleTypeElement::labeled(
                stable_tuple_oracle::label(label).into(),
                payload(&mut store, &atoms, ty),
            ));
        }
        let mut tail = |text: &Option<String>| match text.as_deref() {
            None => R::None,
            Some(ty) => R::Typed(payload(&mut store, &atoms, ty)),
        };
        let pos = tail(&s.pt);
        let lab = tail(&s.lt);
        shapes.push(store.try_open_tuple(elements.into_boxed_slice(), pos, lab).unwrap());
    }
    let hierarchy = MapTypeHierarchy::new();
    let cancellation = CancellationToken::new();
    for (name, source, target, expected) in &corpus.relations {
        let actual = check_subtype_bounded(
            &mut store,
            &hierarchy,
            shapes[*source],
            shapes[*target],
            &mut QueryBudget::default(),
            &cancellation,
        );
        match actual {
            RelationOutcome::Proven { .. } => assert!(*expected, "{name}: unexpected proof"),
            RelationOutcome::Refuted(_) => assert!(!expected, "{name}: unexpected refutation"),
            outcome => panic!("{name}: nondefinitive outcome {outcome:?}"),
        }
    }
    // The runtime test consumes the concrete values/membership table.
    assert!(!corpus.values.is_empty() && !corpus.memberships.is_empty());
    eprintln!("production semantic relation: {} oracle cases", corpus.relations.len());
}

#[test]
fn stable_tuple_scoped_metadata_cache_separates_binder_kinds() {
    use telos_semantic::metadata::export::MetadataExporter;
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::type_lambda::ScopedTypeData;
    use telos_type_meta::header::MetadataProfile;
    use telos_type_meta::scoped_type::ScopedTypeNode;
    let mut store = TypeStore::new();
    let bound = store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
    let mut exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
    let proper = exporter.export_scoped_type_with_binders(bound, &[Box::new([KindId::TYPE])]).unwrap();
    let pack = exporter.export_scoped_type_with_binders(bound, &[Box::new([KindId::TYPE_PACK])]).unwrap();
    assert_ne!(proper, pack);
    assert_eq!(proper, exporter.export_scoped_type_with_binders(bound, &[Box::new([KindId::TYPE])]).unwrap());
    assert!(exporter.export_scoped_type(bound).is_err());
    let bundle = exporter.build_bundle(&[]).unwrap();
    assert!(matches!(bundle.scoped_types[proper.0 as usize].form, ScopedTypeNode::Bound { .. }));
    assert_ne!(bundle.scoped_types[proper.0 as usize].kind, bundle.scoped_types[pack.0 as usize].kind);
}

#[test]
fn stable_tuple_static_metadata_import_rejects_forged_optional_element() {
    use telos_semantic::metadata::{export::MetadataExporter, import::SemanticMetadataImporter};
    use telos_semantic::static_value::StaticValueStore;
    use telos_type_meta::{
        header::MetadataProfile,
        type_node::{StructuralMemberPresenceRef, TypeNode},
    };
    let mut source = TypeStore::new();
    let unit = source.unit();
    let shape = source.tuple(Box::new([TupleTypeElement::unlabeled(unit)]));
    let mut exporter = MetadataExporter::new(&source, None, None, None, MetadataProfile::RuntimePublic);
    let node = exporter.export_type_form(shape).unwrap();
    let mut bundle = exporter.build_bundle(&[]).unwrap();
    let TypeNode::Tuple(elements) = &mut bundle.types[node.0 as usize].form else {
        panic!("expected Tuple")
    };
    elements[0].presence = StructuralMemberPresenceRef::Optional;
    let mut store = TypeStore::new();
    let before = store.type_count();
    let mut values = StaticValueStore::new();
    let projects = telos_modules::ProjectUniverse::new();
    let mut importer = SemanticMetadataImporter::new(&bundle, &mut values, &mut store, &projects);
    assert!(importer.resolve_type(node).is_err());
    assert_eq!(store.type_count(), before);
}

#[test]
fn stable_tuple_g3_scoped_union_projection_roundtrip_and_specialization() {
    use telos_compiler_artifact::ValidationLimits;
    use telos_semantic::metadata::stable_identity::StableIdentityContext;
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
    use telos_semantic::types::store::artifact::TypeExportContext;
    use telos_semantic::types::type_lambda::{ScopedProjectionSubject, ScopedTupleElement, ScopedTypeData, ScopedTypeMemberProjection};
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};
    let mut source = TypeStore::new();
    let bound = source.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
    let unit = source.unit();
    let unit_scoped = source.arena_mut().intern_scoped(ScopedTypeData::Free(unit));
    let a = source
        .arena_mut()
        .intern_scoped(ScopedTypeData::Tuple(Box::new([ScopedTupleElement { label: None, ty: bound }])));
    let b = source.arena_mut().intern_scoped(ScopedTypeData::Tuple(Box::new([ScopedTupleElement {
        label: Some("tag".into()),
        ty: unit_scoped,
    }])));
    let union = source.arena_mut().intern_scoped(ScopedTypeData::Union(Box::new([a, b])));
    let selector = TypeMemberSelector::named("Positionals");
    let member = TypeMemberDeclarationId::new(
        telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple),
        selector.clone(),
    );
    let proj = source
        .arena_mut()
        .intern_scoped(ScopedTypeData::TypeMemberProjection(Box::new(ScopedTypeMemberProjection {
            subject: ScopedProjectionSubject::Type(union),
            selector,
            arguments: Box::new([]),
            source_declaration: Some(member),
            viewer: None,
            result_kind: KindId::TYPE,
        })));
    let lambda = source.lambda(Box::new([KindId::TYPE]), proj, KindId::TYPE);
    let projects = telos_modules::ProjectUniverse::new();
    let limits = ValidationLimits::default();
    let export = TypeExportContext::new_full(&source, StableIdentityContext::new(&projects)).unwrap();
    let lambda_id = export.ty(lambda).unwrap();
    let graph = export.project_graph(&source, &limits).unwrap();
    let (mut store, relocation) = TypeStore::import_type_graph(&graph, &limits).unwrap();
    let lambda = relocation.ty(lambda_id).unwrap();
    let unit = store.unit();
    let applied = store.apply_type_form(lambda, &[unit]).unwrap();
    let fixed = store.tuple(Box::new([TupleTypeElement::unlabeled(unit)]));
    let expected = store.union(&[unit, fixed]);
    let mut budget = telos_semantic::QueryBudget::default();
    let cancel = telos_semantic::CancellationToken::new();
    let conformance_index = Default::default();
    let witness_plans = Default::default();
    let trait_surfaces = Default::default();
    let declarations = telos_semantic::DeclarationTypeTable::new();
    let hierarchy = MapTypeHierarchy::new();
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
    assert_eq!(
        normalize_type(&mut store, applied, &mut context),
        ProjectionNormalizationResult::Normalized(expected)
    );
}
