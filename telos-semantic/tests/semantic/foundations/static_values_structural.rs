use std::sync::Arc;
use telos_common::modifier::Visibility;
use telos_common::selector::{Selector, SelectorSlot};
use telos_modules::identity::ModuleId;
use telos_semantic::data_semantics::{
    DataComponentSemantic, DataConstructorParameter, DataConstructorSignature, DataInfo, DataProductContribution, DataProductShapeTemplate, DataSemanticTable,
    DataShape,
};
use telos_semantic::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact};
use telos_semantic::enum_semantics::{AlgebraicCasePayloadKind, EnumSemanticTable, VariantFieldSemantic, VariantInfo, VariantShape, VariantVisibility};
use telos_semantic::field_key::FieldKey;
use telos_semantic::identity::{DataComponentId, DataConstructorId, DeclarationId, VariantFieldId, VariantId};
use telos_semantic::static_value::{StaticValueData, StaticValueStore, StaticValueStoreError};
use telos_semantic::types::TypeId;
use telos_semantic::types::case_environment::CaseTypeEnvironment;
use telos_semantic::types::evidence::{EvidenceOrigin, TypeKnowledge};
use telos_semantic::types::id::VariantTypeId;
use telos_semantic::types::relation::{Assignability, MapTypeHierarchy};
use telos_semantic::types::store::TypeStore;

fn declared(ty: TypeId) -> DeclaredTypeFact {
    DeclaredTypeFact::from_knowledge_with_basis(
        &TypeKnowledge::established(ty, EvidenceOrigin::DeclarationSemantics),
        DeclaredTypeBasis::DeclarationSemantics,
    )
}

#[test]
fn paired_value_import_preserves_nested_pack_slices() {
    let owner = DeclarationId::new(ModuleId::universe_root(), "WithPack".into());
    let mut types = TypeStore::new();
    let result_type = types.nominal_type(owner.clone());
    let mut source = StaticValueStore::new();
    let one = source.intern_int(1);
    let two = source.intern_int(2);
    let label = source.intern_symbol_id("label");
    let pack = source.intern_pack(vec![one, two], vec![(label, one)]).unwrap();
    let slice = source.intern_pack_slice(pack, 1, 1, 0, 1).unwrap();
    let data = source
        .intern_data_reconstructed(
            owner.clone(),
            DataConstructorId::new(owner.clone()),
            result_type,
            vec![(DataComponentId::new(owner.clone(), 0), slice)],
        )
        .unwrap();

    assert!(matches!(types.value_argument(&source, pack), Err(StaticValueStoreError::NotATypeArgument)));
    let first = types.value_argument(&source, data).unwrap();
    assert_eq!(types.value_argument(&source, data).unwrap(), first);
    let telos_semantic::types::store::StaticArgument::Value(value) = first else {
        panic!("expected a static value argument");
    };
    let values = types.values();
    let StaticValueData::Data(data_id) = values.get_value(value).unwrap() else {
        panic!("expected data");
    };
    let imported_data = values.get_data(*data_id).unwrap();
    let StaticValueData::Pack(pack_id) = values.get(imported_data.components[0].1).unwrap() else {
        panic!("expected nested pack");
    };
    let (descriptor, backing) = values.get_pack(*pack_id).unwrap();
    assert_eq!((descriptor.positional_start, descriptor.positional_len), (1, 1));
    assert_eq!((descriptor.labeled_start, descriptor.labeled_len), (0, 1));
    assert_eq!(backing.positionals.len(), 2);
    assert_eq!(values.get_symbol(backing.labels[0]), Some("label"));
    assert_eq!(values.get(values.pack_positionals(*pack_id).unwrap()[0]).unwrap(), source.get(two).unwrap());
}

#[test]
fn selector_slots_use_visible_pack_identity_at_construction() {
    let owner = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Selector);
    let mut types = TypeStore::new();
    let ty = types.nominal_type(owner.clone());
    let mut values = StaticValueStore::new();
    let base = values.intern_int(1);
    let kind = values.intern_int(2);
    let slot = values.intern_int(3);
    let other = values.intern_int(4);
    let flat = values.intern_pack(vec![slot], vec![]).unwrap();
    let backing = values.intern_pack(vec![other, slot], vec![]).unwrap();
    let view = values.intern_pack_slice(backing, 1, 1, 0, 0).unwrap();
    assert_ne!(flat, view, "ordinary Pack slices retain their own IDs");
    let make = |values: &mut StaticValueStore, base, kind, slots| {
        values
            .intern_data_reconstructed(
                owner.clone(),
                DataConstructorId::new(owner.clone()),
                ty,
                vec![
                    (DataComponentId::new(owner.clone(), 0), base),
                    (DataComponentId::new(owner.clone(), 1), kind),
                    (DataComponentId::new(owner.clone(), 2), slots),
                ],
            )
            .unwrap()
    };
    let direct = make(&mut values, base, kind, flat);
    let sliced = make(&mut values, base, kind, view);
    assert_eq!(direct, sliced);
    assert_eq!(types.exact(&values, direct).unwrap(), types.exact(&values, sliced).unwrap());
    assert_eq!(types.value_argument(&values, direct).unwrap(), types.value_argument(&values, sliced).unwrap());
    assert_ne!(direct, make(&mut values, other, kind, flat));
    assert_ne!(direct, make(&mut values, base, other, flat));
    let other_slots = values.intern_pack(vec![other], vec![]).unwrap();
    assert_ne!(direct, make(&mut values, base, kind, other_slots));

    let other_owner = DeclarationId::new(ModuleId::universe_root(), "Selector".into());
    let component = DataComponentId::new(other_owner.clone(), 2);
    let ordinary = values
        .intern_data_reconstructed(other_owner.clone(), DataConstructorId::new(other_owner), ty, vec![(component, view)])
        .unwrap();
    let StaticValueData::Data(id) = *values.get(ordinary).unwrap() else {
        panic!("expected data")
    };
    assert_eq!(values.get_data(id).unwrap().components[0].1, view);
}

#[test]
fn structural_static_values_are_canonical_typed_and_acyclic() {
    let module = ModuleId::universe_root();
    let data_owner = DeclarationId::new(module.clone(), "Pair".into());
    let enum_owner = DeclarationId::new(module, "Choice".into());
    let mut types = TypeStore::new();
    let int_ty = types.nominal_type(telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
    let string_ty = types.nominal_type(telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::String));
    let pair_ty = types.nominal_type(data_owner.clone());
    let enum_ty = types.nominal_type(enum_owner.clone());

    let left_component = DataComponentSemantic {
        id: DataComponentId::new(data_owner.clone(), 0),
        local_name: "left".into(),
        external_label: None,
        declared_type: declared(int_ty),
        source: None,
    };
    let right_component = DataComponentSemantic {
        id: DataComponentId::new(data_owner.clone(), 1),
        local_name: "right".into(),
        external_label: None,
        declared_type: declared(int_ty),
        source: None,
    };
    let data_info = DataInfo {
        owner: data_owner.clone(),
        root_form: pair_ty,
        generic_signature: None,
        static_data: None,
        static_capability: telos_semantic::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
        shape: DataShape::Tuple,
        components: vec![left_component.clone(), right_component.clone()].into_boxed_slice(),
        constructor: DataConstructorSignature {
            constructor: DataConstructorId::new(data_owner.clone()),
            visibility: Visibility::Public,
            parameters: vec![
                DataConstructorParameter {
                    component: left_component.id.clone(),
                    external_label: None,
                    local_name: left_component.local_name.clone(),
                    declared_type: declared(int_ty),
                },
                DataConstructorParameter {
                    component: right_component.id.clone(),
                    external_label: None,
                    local_name: right_component.local_name.clone(),
                    declared_type: declared(int_ty),
                },
            ]
            .into_boxed_slice(),
            result_type_template: pair_ty,
            source: None,
        },
        shape_template: DataProductShapeTemplate {
            shape: DataShape::Tuple,
            contributions: vec![
                DataProductContribution::Component(left_component.clone()),
                DataProductContribution::Component(right_component.clone()),
            ]
            .into_boxed_slice(),
        },
        constructor_template: None,
        source: None,
    };
    let mut data_table = DataSemanticTable::new();
    data_table.insert_data(Arc::new(data_info.clone()));

    let variant_a = VariantId::new(enum_owner.clone(), Selector::method("Same", [SelectorSlot::Positional]).unwrap());
    let variant_b = VariantId::new(
        enum_owner.clone(),
        Selector::method("Same", [SelectorSlot::Positional, SelectorSlot::Positional]).unwrap(),
    );
    let make_variant = |id: VariantId, variant_type: VariantTypeId, exact_case_template: TypeId| VariantInfo {
        id,
        type_handle: variant_type,
        family: None,
        shape: VariantShape::Singleton,
        payload_kind: AlgebraicCasePayloadKind::Singleton,
        fields: Box::new([]),
        result_type_template: enum_ty,
        exact_case_template,
        case_environment: CaseTypeEnvironment::default(),
        constructor: None,
        visibility: VariantVisibility::default(),
        source: None,
    };
    let variant_type_a = types.intern_variant_identity(variant_a.clone());
    let variant_type_b = types.intern_variant_identity(variant_b.clone());
    let exact_a = types.exact_case_type(&variant_a, enum_ty).unwrap();
    let exact_b = types.exact_case_type(&variant_b, enum_ty).unwrap();
    let info_a = make_variant(variant_a.clone(), variant_type_a, exact_a);
    let info_b = make_variant(variant_b.clone(), variant_type_b, exact_b);
    let mut enum_table = EnumSemanticTable::new();
    enum_table.insert_variant(Arc::new(info_a.clone()));
    enum_table.insert_variant(Arc::new(info_b.clone()));

    let mut values = StaticValueStore::new();
    let one = values.intern_int(1);
    let two = values.intern_int(2);
    let tuple = values.intern_tuple(vec![one, two]).unwrap();
    let reversed_tuple = values.intern_tuple(vec![two, one]).unwrap();
    assert!(!values.semantic_eq(tuple, reversed_tuple).unwrap());
    assert_ne!(values.content_fingerprint(tuple).unwrap(), values.content_fingerprint(reversed_tuple).unwrap());
    assert!(matches!(values.get(tuple), Ok(StaticValueData::Tuple(_))));

    let record_ab = values.intern_record(vec![(FieldKey::symbol("b"), two), (FieldKey::symbol("a"), one)]).unwrap();
    let record_ba = values.intern_record(vec![(FieldKey::symbol("a"), one), (FieldKey::symbol("b"), two)]).unwrap();
    assert_eq!(record_ab, record_ba, "record construction order is not semantic");
    assert!(matches!(
        values.intern_record(vec![(FieldKey::symbol("x"), one), (FieldKey::symbol("x"), two)]),
        Err(StaticValueStoreError::DuplicateRecordKey(_))
    ));

    let shared = values.intern_tuple(vec![one, two]).unwrap();
    let nested = values.intern_tuple(vec![shared, shared]).unwrap();
    assert!(values.semantic_eq(nested, nested).unwrap());
    assert_eq!(values.content_fingerprint(nested).unwrap(), values.content_fingerprint(nested).unwrap());
    let foreign = StaticValueStore::new().intern_bool(true);
    assert!(matches!(values.intern_tuple(vec![foreign]), Err(StaticValueStoreError::StoreMismatch { .. })));
    assert_eq!(values.intern_tuple(Vec::new()).unwrap(), values.intern_unit());

    let mut runtime_only = data_info.clone();
    runtime_only.static_capability = telos_semantic::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly;
    assert!(matches!(
        values.intern_data(
            &runtime_only,
            pair_ty,
            vec![(left_component.id.clone(), one), (right_component.id.clone(), two)],
            &types,
        ),
        Err(StaticValueStoreError::RuntimeOnlyData)
    ));

    let pair = values
        .intern_data(
            &data_info,
            pair_ty,
            vec![(right_component.id.clone(), two), (left_component.id.clone(), one)],
            &types,
        )
        .unwrap();
    let pair_reordered = values
        .intern_data(
            &data_info,
            pair_ty,
            vec![(left_component.id.clone(), one), (right_component.id.clone(), two)],
            &types,
        )
        .unwrap();
    assert!(
        values.semantic_eq(pair, pair_reordered).unwrap(),
        "payloads map through canonical component identities"
    );
    assert!(matches!(
        values.intern_data(&data_info, pair_ty, vec![(left_component.id.clone(), one)], &types),
        Err(StaticValueStoreError::InvalidDataIdentity)
    ));

    assert!(matches!(
        values.intern_variant(
            &info_a,
            telos_semantic::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly,
            exact_a,
            vec![],
            &types
        ),
        Err(StaticValueStoreError::RuntimeOnlyData)
    ));
    enum_table.insert_enum(Arc::new(telos_semantic::enum_semantics::EnumInfo {
        owner: enum_owner.clone(),
        root_form: enum_ty,
        generic_signature: None,
        static_data: None,
        static_capability: telos_semantic::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
        default_result_type: enum_ty,
        variants: vec![variant_a.clone(), variant_b.clone()].into_boxed_slice(),
        variant_families: Box::new([]),
        source: None,
    }));
    let value_a = values
        .intern_variant(
            &info_a,
            telos_semantic::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
            exact_a,
            vec![],
            &types,
        )
        .unwrap();
    let value_b = values
        .intern_variant(
            &info_b,
            telos_semantic::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
            exact_b,
            vec![],
            &types,
        )
        .unwrap();
    assert!(
        !values.semantic_eq(value_a, value_b).unwrap(),
        "same family name does not erase exact VariantId"
    );
    let field_id = VariantFieldId::new(variant_a.clone(), 0);
    let field = VariantFieldSemantic {
        id: field_id.clone(),
        local_name: "payload".into(),
        external_label: None,
        declared_type: declared(int_ty),
        source: None,
    };
    let mut payload_info = info_a.clone();
    payload_info.fields = vec![field].into_boxed_slice();
    assert!(matches!(
        values.intern_variant(
            &payload_info,
            telos_semantic::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
            exact_a,
            vec![],
            &types
        ),
        Err(StaticValueStoreError::InvalidVariantPayload)
    ));

    let derived_tuple = values.static_value_type(tuple, &mut types, &data_table, &enum_table).unwrap();
    assert!(matches!(types.get(derived_tuple), telos_semantic::types::TypeData::Tuple(_)));
    let derived_record = values.static_value_type(record_ab, &mut types, &data_table, &enum_table).unwrap();
    assert!(matches!(types.get(derived_record), telos_semantic::types::TypeData::Record(_)));
    assert_eq!(values.static_value_type(pair, &mut types, &data_table, &enum_table).unwrap(), pair_ty);
    assert_eq!(values.static_value_type(value_a, &mut types, &data_table, &enum_table).unwrap(), exact_a);
    assert!(matches!(
        values
            .check_value_type(tuple, string_ty, &mut types, &data_table, &enum_table, &MapTypeHierarchy::new())
            .unwrap(),
        Assignability::Refuted { .. }
    ));
}

#[test]
fn structural_constant_descriptors_preserve_nested_values_and_labels() {
    use telos_semantic::materialization::{MaterializationCapability, MaterializationDescriptor};
    let mut values = StaticValueStore::new();
    let number = values.intern_int(7);
    let text = values.intern_string("retained");
    let tuple = values.intern_tuple(vec![number, text]).unwrap();
    let key = FieldKey::symbol("pair");
    let record = values.intern_record(vec![(key.clone(), tuple)]).unwrap();
    let label = values.intern_symbol_id("named");
    let pack = values.intern_pack(vec![tuple], vec![(label, record)]).unwrap();
    let descriptor = MaterializationDescriptor::from_static_value(&values, pack).unwrap();
    drop(values);
    let pair = MaterializationDescriptor::Tuple(Arc::from([
        MaterializationDescriptor::Int(telos_semantic::static_value::StaticInt::Small(7)),
        MaterializationDescriptor::String(Arc::from("retained")),
    ]));
    assert_eq!(
        descriptor,
        MaterializationDescriptor::Pack {
            positionals: Arc::from([pair.clone()]),
            labeled: Arc::from([(Arc::from("named"), MaterializationDescriptor::Record(Arc::from([(key, pair)])))]),
        }
    );
    assert_eq!(descriptor.capability(), MaterializationCapability::Sequence);
}

#[test]
fn labeled_tuple_materialization_preserves_visible_lanes_and_order() {
    use telos_semantic::materialization::MaterializationDescriptor as D;
    let mut values = StaticValueStore::new();
    let one = values.intern_int(1);
    let two = values.intern_int(2);
    let three = values.intern_int(3);
    let z = values.intern_symbol_id("z");
    let a = values.intern_symbol_id("a");
    let tuple = values.intern_tuple_lanes(vec![one], vec![(z, two), (a, three)]).unwrap();
    assert_eq!(
        D::from_static_value(&values, tuple),
        Some(D::LabeledTuple {
            positionals: Arc::from([D::Int(telos_semantic::static_value::StaticInt::Small(1))]),
            labeled: Arc::from([
                (Arc::from("z"), D::Int(telos_semantic::static_value::StaticInt::Small(2))),
                (Arc::from("a"), D::Int(telos_semantic::static_value::StaticInt::Small(3)))
            ]),
        })
    );
}
