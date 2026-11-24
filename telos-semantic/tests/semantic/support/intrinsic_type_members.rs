use std::sync::Arc;
use telos_common::modifier::ImplementationKind;
use telos_common::range::SourceRange;
use telos_common::selector::SelectorBase;
use telos_modules::identity::ModuleId;
use telos_semantic::associated::{AssociatedFamilyInfo, AssociatedFamilyKind, AssociatedMemberId, AssociatedSurface};
use telos_semantic::core_surface::{StructuralDomainUniverseIds, StructuralUniverseIds, universe_declaration};
use telos_semantic::db::product::TypeMemberDeclarationProduct;
use telos_semantic::declarations::{DeclarationTypeTable, bootstrap_universe_declarations};
use telos_semantic::identity::DeclarationId;
use telos_semantic::types::annotation::{SimpleTypeResolver, TypeFormationSite};
use telos_semantic::types::id::KindId;
use telos_semantic::types::store::TypeStore;
use telos_semantic::types::type_member::{
    IntrinsicTypeOperation, TypeMemberDeclarationId, TypeMemberDomain, TypeMemberParameter, TypeMemberSelector, TypeMemberSignature,
    lookup_intrinsic_type_operation,
};

const FIXTURE_RANGE: SourceRange = SourceRange { start: 0, end: 1 };

pub(crate) fn structural_test_decl(name: &str) -> DeclarationId {
    let domain_ids = StructuralDomainUniverseIds::canonical();
    let structural_ids = StructuralUniverseIds::new();
    match name {
        "Tuple" => domain_ids.tuple.clone(),
        "Record" => domain_ids.record.clone(),
        "Pack" => domain_ids.pack.clone(),
        "TypePack" => domain_ids.type_pack.clone(),
        "LabeledTypePack" => domain_ids.labeled_type_pack.clone(),
        "CompleteTypePack" => domain_ids.complete_type_pack.clone(),
        "RecordFields" => domain_ids.record_fields.clone(),
        "FieldKey" => domain_ids.field_key.clone(),
        "Int" => universe_declaration(telos_native_meta::UniverseKey::Int),
        "String" => universe_declaration(telos_native_meta::UniverseKey::String),
        "Bool" => universe_declaration(telos_native_meta::UniverseKey::Bool),
        "List" => universe_declaration(telos_native_meta::UniverseKey::List),
        "Array" => universe_declaration(telos_native_meta::UniverseKey::Array),
        "Map" => universe_declaration(telos_native_meta::UniverseKey::Map),
        "Option" => universe_declaration(telos_native_meta::UniverseKey::Option),
        "UnorderedShape" => structural_ids.unordered_shape,
        "FieldLookup" => structural_ids.field_lookup,
        "UnorderedShapeView" => structural_ids.unordered_shape_view,
        "UnorderedTail" => structural_ids.unordered_tail,
        other => DeclarationId::new(ModuleId::universe_root(), other.into()),
    }
}

struct IntrinsicMemberFixture {
    operation: IntrinsicTypeOperation,
    selector: TypeMemberSelector,
    parameters: Vec<(&'static str, TypeMemberDomain)>,
    result_domain: TypeMemberDomain,
}

fn install_member(declarations: &DeclarationTypeTable, resolver: &mut SimpleTypeResolver, fixture: IntrinsicMemberFixture) {
    let owner_family = fixture.operation.owner();
    let owner = declarations
        .intrinsic_type_owner_declaration(owner_family)
        .unwrap_or_else(|| panic!("Universe bootstrap must publish ownership for {owner_family:?}"));
    assert_eq!(
        lookup_intrinsic_type_operation(owner_family, &fixture.selector),
        Some(fixture.operation),
        "fixture selector {:?} disagrees with evaluator catalog for {:?}",
        fixture.selector,
        fixture.operation,
    );
    let base = match &fixture.selector {
        TypeMemberSelector::Named(name) => SelectorBase::Named(name.to_string()),
        TypeMemberSelector::Subscript => SelectorBase::Subscript,
    };
    let id = TypeMemberDeclarationId::new(owner.clone(), fixture.selector.clone());
    let product = Arc::new(TypeMemberDeclarationProduct {
        id: id.clone(),
        signature: TypeMemberSignature {
            selector: fixture.selector,
            parameters: fixture
                .parameters
                .into_iter()
                .map(|(name, domain)| TypeMemberParameter { name: name.into(), domain })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            result_domain: fixture.result_domain,
            intrinsic: Some(fixture.operation),
            implementation: ImplementationKind::Intrinsic,
            associated_data: None,
        },
        source_range: FIXTURE_RANGE,
    });
    let mut surface = resolver
        .associated_surfaces
        .get(&owner)
        .map(|surface| (**surface).clone())
        .unwrap_or_else(|| AssociatedSurface::new(owner.clone()));
    surface.families.insert(
        base.clone(),
        AssociatedFamilyInfo {
            id: telos_semantic::identity::AssociatedFamilyId::new(owner.clone(), base),
            kind: AssociatedFamilyKind::IntrinsicTypeMember,
            members: Box::new([AssociatedMemberId::TypeMember(id.clone())]),
        },
    );
    resolver.associated_surfaces.insert(owner, Arc::new(surface));
    resolver.type_member_declarations.insert(id, product);
}

/// Populates `resolver` with source-backed intrinsic type-member products and
/// associated surfaces anchored to the canonical owners registered in
/// `declarations`.
pub(crate) fn install_intrinsic_source_members(store: &mut TypeStore, declarations: &DeclarationTypeTable, resolver: &mut SimpleTypeResolver) {
    let type_to_type = TypeMemberDomain::Kind(store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE));
    let int_value = TypeMemberDomain::ValueType(store.nominal(structural_test_decl("Int")));
    let field_key_ty = TypeMemberDomain::ValueType(store.nominal(structural_test_decl("FieldKey")));
    let field_lookup_ty = TypeMemberDomain::ValueType(store.nominal(structural_test_decl("FieldLookup")));
    let view_ty = TypeMemberDomain::ValueType(store.nominal(structural_test_decl("UnorderedShapeView")));
    let tail_ty = TypeMemberDomain::ValueType(store.nominal(structural_test_decl("UnorderedTail")));

    let fixtures = vec![
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::TuplePositionals,
            selector: TypeMemberSelector::named("Positionals"),
            parameters: vec![],
            result_domain: TypeMemberDomain::Kind(KindId::TYPE_PACK),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::TupleLabeled,
            selector: TypeMemberSelector::named("Labeled"),
            parameters: vec![],
            result_domain: TypeMemberDomain::Kind(KindId::LABELED_TYPE_PACK),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::TupleEntries,
            selector: TypeMemberSelector::named("Entries"),
            parameters: vec![],
            result_domain: TypeMemberDomain::Kind(KindId::COMPLETE_TYPE_PACK),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::TupleElement,
            selector: TypeMemberSelector::named("Element"),
            parameters: vec![],
            result_domain: TypeMemberDomain::Kind(KindId::TYPE),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::TupleMap,
            selector: TypeMemberSelector::named("Map"),
            parameters: vec![("F", type_to_type)],
            result_domain: TypeMemberDomain::Kind(KindId::TYPE),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::TupleAt,
            selector: TypeMemberSelector::subscript(),
            parameters: vec![("index", int_value)],
            result_domain: TypeMemberDomain::Kind(KindId::TYPE),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::RecordFields,
            selector: TypeMemberSelector::named("Fields"),
            parameters: vec![],
            result_domain: TypeMemberDomain::Kind(KindId::RECORD_ROW),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::RecordValue,
            selector: TypeMemberSelector::named("Value"),
            parameters: vec![],
            result_domain: TypeMemberDomain::Kind(KindId::TYPE),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::RecordMap,
            selector: TypeMemberSelector::named("Map"),
            parameters: vec![("F", type_to_type)],
            result_domain: TypeMemberDomain::Kind(KindId::TYPE),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::TypePackMap,
            selector: TypeMemberSelector::named("Map"),
            parameters: vec![("F", type_to_type)],
            result_domain: TypeMemberDomain::Kind(KindId::TYPE_PACK),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::LabeledTypePackMap,
            selector: TypeMemberSelector::named("Map"),
            parameters: vec![("F", type_to_type)],
            result_domain: TypeMemberDomain::Kind(KindId::LABELED_TYPE_PACK),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::CompleteTypePackPositionals,
            selector: TypeMemberSelector::named("Positionals"),
            parameters: vec![],
            result_domain: TypeMemberDomain::Kind(KindId::TYPE_PACK),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::CompleteTypePackLabeled,
            selector: TypeMemberSelector::named("Labeled"),
            parameters: vec![],
            result_domain: TypeMemberDomain::Kind(KindId::LABELED_TYPE_PACK),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::CompleteTypePackMap,
            selector: TypeMemberSelector::named("Map"),
            parameters: vec![("F", type_to_type)],
            result_domain: TypeMemberDomain::Kind(KindId::COMPLETE_TYPE_PACK),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::RecordRowMap,
            selector: TypeMemberSelector::named("Map"),
            parameters: vec![("F", type_to_type)],
            result_domain: TypeMemberDomain::Kind(KindId::RECORD_ROW),
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::UnorderedShapeLookup,
            selector: TypeMemberSelector::named("Lookup"),
            parameters: vec![("K", field_key_ty)],
            result_domain: field_lookup_ty,
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::UnorderedShapeView,
            selector: TypeMemberSelector::named("View"),
            parameters: vec![],
            result_domain: view_ty,
        },
        IntrinsicMemberFixture {
            operation: IntrinsicTypeOperation::UnorderedShapeTail,
            selector: TypeMemberSelector::named("Tail"),
            parameters: vec![],
            result_domain: tail_ty,
        },
    ];

    for fixture in fixtures {
        install_member(declarations, resolver, fixture);
    }
}

pub(crate) fn setup_structural_type_member_env() -> (TypeStore, DeclarationTypeTable, SimpleTypeResolver, TypeFormationSite) {
    let mut store = TypeStore::new();
    let declarations = bootstrap_universe_declarations(&mut store, &telos_semantic::core_surface::universe_declaration);
    let mut resolver = SimpleTypeResolver::new();
    for name in [
        "Int",
        "String",
        "Bool",
        "List",
        "Map",
        "Option",
        "Tuple",
        "Record",
        "TypePack",
        "LabeledTypePack",
        "CompleteTypePack",
        "RecordFields",
        "UnorderedShape",
        "FieldKey",
        "FieldLookup",
        "UnorderedShapeView",
        "UnorderedTail",
    ] {
        resolver.insert(name, structural_test_decl(name));
    }
    install_intrinsic_source_members(&mut store, &declarations, &mut resolver);
    let site = TypeFormationSite::module(ModuleId::universe_root());
    (store, declarations, resolver, site)
}
